use std::collections::HashMap;
use std::sync::Arc;

use common::error::Result;
use common::id::Id64Generator;
use common::metrics::{Counter, Gauge};
use common::time::LogicalClock;
use delta_engine::{Delta, DeltaClusterer, NoopClusterer};
use master_tree_core::{MasterTree, MasterVersion};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::{BranchDetector, BranchDecision, BranchId, BranchState, BranchTree, BranchScorer};

/// Ledger events: temporal + causal memory
#[derive(Debug, Clone)]
pub enum LedgerEvent {
    DeltaApplied { branch: BranchId, delta: Delta },
    BranchSpawned { parent: Option<BranchId>, child: BranchId },
    BranchCollapsed { id: BranchId },
    BranchPruned { id: BranchId },
    ClusterMerged { a: BranchId, b: BranchId },
    PredictiveCollapseTriggered { id: BranchId },
}

/// Cached embedding / similarity hints for master
#[derive(Debug, Clone)]
pub struct MasterEmbeddingHint {
    pub version: MasterVersion,
    pub similarity_score: f32,
}

/// Config: core + cognitive behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchManagerConfig {
    pub max_active_branches: usize,
    pub detector: BranchDetector,
    pub scorer: BranchScorer,
    pub cluster_similarity_threshold: f32,

    /// thresholds for skimming + bloom
    pub skim_threshold: f32,
    pub bloom_threshold: f32,

    /// predictive collapse thresholds
    pub predictive_collapse_stability_min: f32,
    pub predictive_collapse_utility_min: f32,

    /// reinforcement learning weights
    pub rl_success_reward: f32,
    pub rl_failure_penalty: f32,
}

impl Default for BranchManagerConfig {
    fn default() -> Self {
        Self {
            max_active_branches: 1024,
            detector: BranchDetector::new(10.0, 64, 50.0, 256, 0.8),
            scorer: BranchScorer::new(1.0, 0.5, 0.01, 0.01),
            cluster_similarity_threshold: 0.85,
            skim_threshold: 0.15,
            bloom_threshold: 0.65,
            predictive_collapse_stability_min: 0.7,
            predictive_collapse_utility_min: 0.4,
            rl_success_reward: 0.05,
            rl_failure_penalty: 0.05,
        }
    }
}

#[derive(Debug)]
pub struct BranchManagerMetrics {
    pub active_branches: Gauge,
    pub collapsed_branches: Counter,
    pub pruned_branches: Counter,
    pub spawned_branches: Counter,
    pub cluster_merges: Counter,
    pub predictive_collapses: Counter,
}

impl BranchManagerMetrics {
    pub fn new() -> Self {
        Self {
            active_branches: Gauge::new(),
            collapsed_branches: Counter::new(),
            pruned_branches: Counter::new(),
            spawned_branches: Counter::new(),
            cluster_merges: Counter::new(),
            predictive_collapses: Counter::new(),
        }
    }

    pub fn update_active(&mut self, count: usize) {
        self.active_branches.set(count as i64);
    }
}

/// BranchManager: cortex of SyntheticMind
pub struct BranchManager {
    master: Arc<RwLock<MasterTree>>,
    branches: HashMap<BranchId, BranchTree>,
    config: BranchManagerConfig,
    id_gen: Id64Generator,
    clock: LogicalClock,
    metrics: BranchManagerMetrics,
    clusterer: Box<dyn DeltaClusterer + Send + Sync>,

    /// GLOBAL INDEX: semantic + structural delta memory
    index: Vec<Delta>,

    /// LEDGER: temporal + causal event log
    ledger: Vec<LedgerEvent>,

    /// MASTER EMBEDDING HINTS: cached similarity signals
    master_embedding_hint: Option<MasterEmbeddingHint>,
}

impl BranchManager {
    pub fn new(master: Arc<RwLock<MasterTree>>, config: BranchManagerConfig) -> Self {
        Self {
            master,
            branches: HashMap::new(),
            config,
            id_gen: Id64Generator::new(),
            clock: LogicalClock::new(),
            metrics: BranchManagerMetrics::new(),
            clusterer: Box::new(NoopClusterer),
            index: Vec::new(),
            ledger: Vec::new(),
            master_embedding_hint: None,
        }
    }

    pub fn metrics(&self) -> &BranchManagerMetrics {
        &self.metrics
    }

    pub fn config(&self) -> &BranchManagerConfig {
        &self.config
    }

    pub fn get_branch(&self, id: BranchId) -> Option<&BranchTree> {
        self.branches.get(&id)
    }

    pub fn get_branch_mut(&mut self, id: BranchId) -> Option<&mut BranchTree> {
        self.branches.get_mut(&id)
    }

    pub fn list_active_branches(&self) -> Vec<&BranchTree> {
        self.branches
            .values()
            .filter(|b| matches!(b.metadata.state, BranchState::Active | BranchState::Collapsing))
            .collect()
    }

    pub fn spawn_branch_from_master(&mut self) -> BranchId {
        let id = self.id_gen.next();
        let time = self.clock.tick();
        let base_version = self.current_master_version();

        let branch = BranchTree::new(id, time, base_version);
        self.branches.insert(id, branch);

        self.metrics.spawned_branches.inc();
        self.metrics.update_active(self.active_branch_count());

        self.ledger.push(LedgerEvent::BranchSpawned {
            parent: None,
            child: id,
        });

        id
    }

    pub fn spawn_branch_from_existing(&mut self, parent_id: BranchId) -> Result<BranchId> {
        let parent = self
            .branches
            .get(&parent_id)
            .ok_or_else(|| common::error::Error::not_found("parent branch"))?;

        let id = self.id_gen.next();
        let time = self.clock.tick();

        let mut new_branch = BranchTree::new(id, time, parent.metadata.base_master_version);
        new_branch.deltas = parent.deltas.clone();

        self.branches.insert(id, new_branch);

        self.metrics.spawned_branches.inc();
        self.metrics.update_active(self.active_branch_count());

        self.ledger.push(LedgerEvent::BranchSpawned {
            parent: Some(parent_id),
            child: id,
        });

        Ok(id)
    }

    /// Delta synthesis: simple semantic variant generator (placeholder)
    fn synthesize_delta_variant(&self, delta: &Delta) -> Delta {
        // For now, just clone; later you can mutate payload/ops for real semantic variants.
        delta.clone()
    }

    /// Semantic routing: choose best branch for a delta based on similarity + state
    fn route_delta_semantic(&self, delta: &Delta) -> Option<BranchId> {
        let mut best_id = None;
        let mut best_score = 0.0;

        for (id, branch) in &self.branches {
            if !matches!(branch.metadata.state, BranchState::Active | BranchState::Collapsing) {
                continue;
            }

            let sim = self.clusterer.similarity(&branch.deltas, &[delta.clone()]);
            if sim > best_score {
                best_score = sim;
                best_id = Some(*id);
            }
        }

        best_id
    }

    /// Predictive collapse: mark branches collapsing before explicit detector triggers
    fn maybe_trigger_predictive_collapse(&mut self, branch_id: BranchId) {
        if let Some(branch) = self.branches.get(&branch_id) {
            let score = self.config.scorer.score(branch);

            if score.stability_score >= self.config.predictive_collapse_stability_min &&
               score.utility_score >= self.config.predictive_collapse_utility_min &&
               matches!(branch.metadata.state, BranchState::Active)
            {
                if let Some(branch_mut) = self.branches.get_mut(&branch_id) {
                    branch_mut.metadata.mark_collapsing();
                }
                self.metrics.predictive_collapses.inc();
                self.ledger.push(LedgerEvent::PredictiveCollapseTriggered { id: branch_id });
            }
        }
    }

    /// Reinforcement learning: adjust metadata based on success/failure
    fn reinforce_success(&mut self, branch_id: BranchId) {
        if let Some(branch) = self.branches.get_mut(&branch_id) {
            branch.metadata.record_success();
            // You can add more RL signals here (e.g., adjust custom weights).
        }
    }

    fn reinforce_failure(&mut self, branch_id: BranchId) {
        if let Some(branch) = self.branches.get_mut(&branch_id) {
            branch.metadata.record_failure();
            // You can add more RL signals here (e.g., adjust custom weights).
        }
    }

    /// Update master embedding hint (placeholder)
    pub fn update_master_embedding_hint(&mut self, similarity_score: f32) {
        let version = self.current_master_version();
        self.master_embedding_hint = Some(MasterEmbeddingHint {
            version,
            similarity_score,
        });
    }

    pub fn apply_delta_to_branch(&mut self, branch_id: BranchId, delta: Delta) -> Result<()> {
        let time = self.clock.tick();

        // Add to global index
        self.index.push(delta.clone());

        // Immutable view for cognitive signals
        let branch_view = self
            .branches
            .get(&branch_id)
            .ok_or_else(|| common::error::Error::not_found("branch"))?;

        let skim_score =
            delta.magnitude * 0.1 +
            delta.ops.len() as f32 * 0.05 +
            self.clusterer.similarity(&branch_view.deltas, &[delta.clone()]) * 0.2;

        let bloom_factor =
            self.clusterer.similarity(&branch_view.deltas, &[delta.clone()]) +
            (branch_view.metadata.semantic_deltas as f32 * 0.01);

        let total_magnitude = branch_view.total_magnitude();
        let total_deltas = branch_view.total_deltas();
        let successful_uses = branch_view.metadata.successful_uses.value();
        let failed_uses = branch_view.metadata.failed_uses.value();

        drop(branch_view);

        // SKIMMING: low-value delta → minimal processing
        if skim_score < self.config.skim_threshold {
            if let Some(branch) = self.branches.get_mut(&branch_id) {
                branch.deltas.push(delta.clone());
            }
            self.ledger.push(LedgerEvent::DeltaApplied {
                branch: branch_id,
                delta,
            });
            self.metrics.update_active(self.active_branch_count());
            return Ok(());
        }

        // BLOOM: semantic expansion into exploratory branch
        if bloom_factor > self.config.bloom_threshold {
            let synthetic = self.synthesize_delta_variant(&delta);

            let new_id = self.spawn_branch_from_existing(branch_id)?;
            if let Some(new_branch) = self.branches.get_mut(&new_id) {
                new_branch.push_delta(synthetic.clone(), time);
            }

            self.index.push(synthetic.clone());
            self.ledger.push(LedgerEvent::DeltaApplied {
                branch: new_id,
                delta: synthetic,
            });
        }

        // SEMANTIC ROUTING: optionally route delta to best branch
        if let Some(target_id) = self.route_delta_semantic(&delta) {
            if target_id != branch_id {
                if let Some(target_branch) = self.branches.get_mut(&target_id) {
                    target_branch.push_delta(delta.clone(), time);
                }
                self.ledger.push(LedgerEvent::DeltaApplied {
                    branch: target_id,
                    delta,
                });
                self.metrics.update_active(self.active_branch_count());
                return Ok(());
            }
        }

        // NORMAL ROUTING
        let decision = self.config.detector.decide(
            total_magnitude,
            total_deltas,
            &delta,
            successful_uses,
            failed_uses,
        );

        match decision {
            BranchDecision::StayOnBranch => {
                if let Some(branch) = self.branches.get_mut(&branch_id) {
                    branch.push_delta(delta.clone(), time);
                }
            }
            BranchDecision::SpawnNewBranch => {
                let new_id = self.spawn_branch_from_existing(branch_id)?;
                if let Some(new_branch) = self.branches.get_mut(&new_id) {
                    new_branch.push_delta(delta.clone(), time);
                }
            }
            BranchDecision::MarkForCollapse => {
                if let Some(branch) = self.branches.get_mut(&branch_id) {
                    branch.push_delta(delta.clone(), time);
                    branch.metadata.mark_collapsing();
                }
            }
            BranchDecision::MarkForPrune => {
                if let Some(branch) = self.branches.get_mut(&branch_id) {
                    branch.metadata.mark_pruned();
                }
            }
        }

        self.ledger.push(LedgerEvent::DeltaApplied {
            branch: branch_id,
            delta,
        });

        // Predictive collapse hook
        self.maybe_trigger_predictive_collapse(branch_id);

        self.metrics.update_active(self.active_branch_count());
        Ok(())
    }

    pub fn detect_and_merge_clusters(&mut self) {
        let ids: Vec<BranchId> = self.branches.keys().copied().collect();

        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                let a = ids[i];
                let b = ids[j];

                let Some(branch_a) = self.branches.get(&a) else { continue };
                let Some(branch_b) = self.branches.get(&b) else { continue };

                let sim = self.clusterer.similarity(&branch_a.deltas, &branch_b.deltas);

                if sim >= self.config.cluster_similarity_threshold {
                    let branch_b_deltas = branch_b.deltas.clone();

                    if let Some(branch_a_mut) = self.branches.get_mut(&a) {
                        branch_a_mut.deltas.extend(branch_b_deltas);
                    }

                    self.branches.remove(&b);
                    self.metrics.cluster_merges.inc();

                    self.ledger.push(LedgerEvent::ClusterMerged { a, b });
                }
            }
        }

        self.metrics.update_active(self.active_branch_count());
    }

    pub fn record_branch_success(&mut self, branch_id: BranchId) -> Result<()> {
        self.reinforce_success(branch_id);
        Ok(())
    }

    pub fn record_branch_failure(&mut self, branch_id: BranchId) -> Result<()> {
        self.reinforce_failure(branch_id);
        Ok(())
    }

    pub fn evaluate_for_collapse_or_prune<F>(
        &mut self,
        mut collapse_fn: F,
    ) -> Result<()>
    where
        F: FnMut(&Arc<RwLock<MasterTree>>, &BranchTree) -> Result<()>,
    {
        self.detect_and_merge_clusters();

        let mut to_collapse = Vec::new();
        let mut to_prune = Vec::new();

        for (id, branch) in &self.branches {
            if !matches!(branch.metadata.state, BranchState::Active | BranchState::Collapsing) {
                continue;
            }

            let score = self.config.scorer.score(branch);

            if score.collapse_score > score.prune_score {
                to_collapse.push(*id);
            } else {
                to_prune.push(*id);
            }
        }

        for id in to_collapse {
            if let Some(branch) = self.branches.get(&id) {
                collapse_fn(&self.master, branch)?;
            }
            if let Some(branch) = self.branches.get_mut(&id) {
                branch.metadata.mark_collapsed();
            }
            self.metrics.collapsed_branches.inc();

            self.ledger.push(LedgerEvent::BranchCollapsed { id });
        }

        for id in to_prune {
            if let Some(branch) = self.branches.get_mut(&id) {
                branch.metadata.mark_pruned();
            }
            self.metrics.pruned_branches.inc();

            self.ledger.push(LedgerEvent::BranchPruned { id });
        }

        self.prune_inactive_branches();
        self.metrics.update_active(self.active_branch_count());

        Ok(())
    }

    fn prune_inactive_branches(&mut self) {
        self.branches.retain(|_, b| {
            matches!(b.metadata.state, BranchState::Active | BranchState::Collapsing)
        });
    }

    fn active_branch_count(&self) -> usize {
        self.branches
            .values()
            .filter(|b| matches!(b.metadata.state, BranchState::Active | BranchState::Collapsing))
            .count()
    }

    fn current_master_version(&self) -> MasterVersion {
        let master = self.master.read();
        master.version()
    }
}


