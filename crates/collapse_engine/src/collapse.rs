use std::sync::Arc;

use common::error::Result;
use common::metrics::{Counter, Gauge};
use common::time::LogicalClock;
use branch_manager::{BranchId, BranchManager, BranchState};
use delta_engine::{Delta, DeltaOp};
use master_tree_core::MasterTree;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::strategy::CollapseStrategy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollapseEngineConfig {
    pub max_collapses_per_cycle: usize,
}

impl Default for CollapseEngineConfig {
    fn default() -> Self {
        Self {
            max_collapses_per_cycle: 32,
        }
    }
}

#[derive(Debug)]
pub struct CollapseEngineMetrics {
    pub total_collapses: Counter,
    pub total_failed_collapses: Counter,
    pub last_cycle_collapses: Gauge,
}

impl CollapseEngineMetrics {
    pub fn new() -> Self {
        Self {
            total_collapses: Counter::new(),
            total_failed_collapses: Counter::new(),
            last_cycle_collapses: Gauge::new(),
        }
    }
}

/// NOTE: BranchManager is not Debug, so we do NOT derive Debug here.
pub struct CollapseEngine<S: CollapseStrategy> {
    master: Arc<RwLock<MasterTree>>,
    branches: Arc<RwLock<BranchManager>>,
    strategy: S,
    config: CollapseEngineConfig,
    metrics: CollapseEngineMetrics,
    clock: LogicalClock,
}

impl<S: CollapseStrategy> CollapseEngine<S> {
    pub fn new(
        master: Arc<RwLock<MasterTree>>,
        branches: Arc<RwLock<BranchManager>>,
        strategy: S,
        config: CollapseEngineConfig,
    ) -> Self {
        Self {
            master,
            branches,
            strategy,
            config,
            metrics: CollapseEngineMetrics::new(),
            clock: LogicalClock::new(),
        }
    }

    pub fn metrics(&self) -> &CollapseEngineMetrics {
        &self.metrics
    }

    pub fn config(&self) -> &CollapseEngineConfig {
        &self.config
    }

    pub fn run_cycle(&mut self) -> Result<()> {
        let time = self.clock.tick();
        let mut collapse_count = 0usize;

        let mut to_collapse: Vec<BranchId> = Vec::new();

        // -----------------------------
        // IMMUTABLE READ: pick branches
        // -----------------------------
        {
            let branches = self.branches.read();

            for (id, branch) in branches
                .list_active_branches()
                .into_iter()
                .map(|b| (b.metadata.id, b))
            {
                // Only collapse branches explicitly marked Collapsing
                if branch.metadata.state == BranchState::Collapsing {
                    if self.strategy.should_collapse(branch, time) {
                        to_collapse.push(id);

                        if to_collapse.len() >= self.config.max_collapses_per_cycle {
                            break;
                        }
                    }
                }
            }
        }

        // -----------------------------
        // MUTABLE COLLAPSE EXECUTION
        // -----------------------------
        for branch_id in to_collapse {
            let result = self.collapse_branch(branch_id);

            match result {
                Ok(_) => {
                    collapse_count += 1;
                    self.metrics.total_collapses.inc();
                }
                Err(_) => {
                    self.metrics.total_failed_collapses.inc();
                }
            }
        }

        self.metrics.last_cycle_collapses.set(collapse_count as i64);
        Ok(())
    }

    fn collapse_branch(&mut self, branch_id: BranchId) -> Result<()> {
        // ---------------------------------------
        // IMMUTABLE READ: snapshot deltas
        // ---------------------------------------
        let branch_snapshot = {
            let branches = self.branches.read();
            let branch = branches
                .get_branch(branch_id)
                .ok_or_else(|| common::error::Error::not_found("branch"))?;

            branch.deltas.clone()
        };

        // ---------------------------------------
        // APPLY DELTAS TO MASTER
        // ---------------------------------------
        {
            let mut master = self.master.write();

            for delta in &branch_snapshot {
                self.apply_delta_to_master(&mut master, delta)?;
            }

            master.bump_version();
        }

        // ---------------------------------------
        // MUTABLE WRITE: mark collapsed + re-eval
        // ---------------------------------------
        {
            let mut branches = self.branches.write();

            if let Some(branch) = branches.get_branch_mut(branch_id) {
                branch.metadata.mark_collapsed();
            }

            // Re-run collapse/prune logic after collapse
            branches.evaluate_for_collapse_or_prune(|_m, _b| Ok(()))?;
        }

        Ok(())
    }

    fn apply_delta_to_master(&self, master: &mut MasterTree, delta: &Delta) -> Result<()> {
        for op in &delta.ops {
            match op {
                DeltaOp::UpdatePayload { node, new_payload } => {
                    if let Some(n) = master.nodes.get_mut(node) {
                        n.payload = new_payload.clone();
                    } else {
                        return Err(common::error::Error::not_found("node"));
                    }
                }

                DeltaOp::AddChild { parent, child } => {
                    let id = child.id;
                    master.nodes.insert(id, child.clone());

                    if let Some(p) = master.nodes.get_mut(parent) {
                        p.children.push(id);
                    } else {
                        return Err(common::error::Error::not_found("parent"));
                    }
                }

                DeltaOp::RemoveNode { node } => {
                    master.nodes.remove(node);
                }

                DeltaOp::RedirectEdge { from, old_target, new_target } => {
                    if let Some(n) = master.nodes.get_mut(from) {
                        for c in &mut n.children {
                            if *c == *old_target {
                                *c = *new_target;
                            }
                        }
                    } else {
                        return Err(common::error::Error::not_found("from"));
                    }
                }
            }
        }

        Ok(())
    }
}

