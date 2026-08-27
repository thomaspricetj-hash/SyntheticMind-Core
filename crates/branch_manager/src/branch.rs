use common::time::LogicalTime;
use common::id::Id64;
use common::metrics::Counter;
use delta_engine::{Delta, DeltaGroup, DeltaGrouper, NoopGrouper};
use master_tree_core::MasterVersion;
use serde::{Serialize, Deserialize};

pub type BranchId = Id64;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BranchState {
    Active,
    Collapsing,
    Collapsed,
    Pruned,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BranchMetadata {
    pub id: BranchId,
    pub created_at: LogicalTime,
    pub last_updated_at: LogicalTime,
    pub base_master_version: MasterVersion,
    pub state: BranchState,

    pub total_magnitude: f32,
    pub total_deltas: usize,

    pub semantic_deltas: usize,
    pub structural_deltas: usize,
    pub kv_deltas: usize,
    pub latent_deltas: usize,
    pub custom_deltas: usize,

    pub successful_uses: Counter,
    pub failed_uses: Counter,
}

impl BranchMetadata {
    pub fn new(id: BranchId, time: LogicalTime, base_master_version: MasterVersion) -> Self {
        Self {
            id,
            created_at: time,
            last_updated_at: time,
            base_master_version,
            state: BranchState::Active,

            total_magnitude: 0.0,
            total_deltas: 0,

            semantic_deltas: 0,
            structural_deltas: 0,
            kv_deltas: 0,
            latent_deltas: 0,
            custom_deltas: 0,

            successful_uses: Counter::new(),
            failed_uses: Counter::new(),
        }
    }

    pub fn record_delta(&mut self, delta: &Delta, group: DeltaGroup, time: LogicalTime) {
        self.last_updated_at = time;
        self.total_magnitude += delta.magnitude;
        self.total_deltas += 1;

        match group {
            DeltaGroup::Semantic => self.semantic_deltas += 1,
            DeltaGroup::Structural => self.structural_deltas += 1,
            DeltaGroup::KvSlice => self.kv_deltas += 1,
            DeltaGroup::Latent => self.latent_deltas += 1,
            DeltaGroup::Custom => self.custom_deltas += 1,
        }
    }

    pub fn record_success(&mut self) {
        self.successful_uses.inc();
    }

    pub fn record_failure(&mut self) {
        self.failed_uses.inc();
    }

    pub fn mark_collapsing(&mut self) {
        self.state = BranchState::Collapsing;
    }

    pub fn mark_collapsed(&mut self) {
        self.state = BranchState::Collapsed;
    }

    pub fn mark_pruned(&mut self) {
        self.state = BranchState::Pruned;
    }

    pub fn is_active(&self) -> bool {
        self.state == BranchState::Active
    }

    pub fn success_count(&self) -> u64 {
        self.successful_uses.value()
    }

    pub fn failure_count(&self) -> u64 {
        self.failed_uses.value()
    }

    pub fn success_rate(&self) -> f32 {
        let s = self.success_count();
        let f = self.failure_count();
        let total = s + f;
        if total == 0 {
            0.0
        } else {
            s as f32 / total as f32
        }
    }
}

/// BranchTree holds runtime-only engines; no serde attributes needed.
pub struct BranchTree {
    pub metadata: BranchMetadata,
    pub deltas: Vec<Delta>,
    pub grouper: Box<dyn DeltaGrouper + Send + Sync>,
}

impl std::fmt::Debug for BranchTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BranchTree")
            .field("metadata", &self.metadata)
            .field("deltas_len", &self.deltas.len())
            .finish()
    }
}

impl BranchTree {
    pub fn new(id: BranchId, time: LogicalTime, base_master_version: MasterVersion) -> Self {
        Self {
            metadata: BranchMetadata::new(id, time, base_master_version),
            deltas: Vec::new(),
            grouper: Box::new(NoopGrouper),
        }
    }

    pub fn push_delta(&mut self, delta: Delta, time: LogicalTime) {
        let group = self.grouper.group(&delta);
        self.metadata.record_delta(&delta, group, time);
        self.deltas.push(delta);
    }

    pub fn total_magnitude(&self) -> f32 {
        self.metadata.total_magnitude
    }

    pub fn total_deltas(&self) -> usize {
        self.metadata.total_deltas
    }

    pub fn is_active(&self) -> bool {
        self.metadata.is_active()
    }

    pub fn success_rate(&self) -> f32 {
        self.metadata.success_rate()
    }
}

