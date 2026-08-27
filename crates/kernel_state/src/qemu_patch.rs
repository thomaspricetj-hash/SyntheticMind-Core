use serde::{Serialize, Deserialize};
use common::error::{Error, Result};
use common::time::{LogicalClock, LogicalTime};
use master_tree_core::{MasterTree};
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QemuPatchConfig {
    pub max_runtime_ms: u64,
    pub snapshot_before_patch: bool,
    pub snapshot_after_patch: bool,
}

impl Default for QemuPatchConfig {
    fn default() -> Self {
        Self {
            max_runtime_ms: 200,
            snapshot_before_patch: true,
            snapshot_after_patch: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchResult {
    pub success: bool,
    pub runtime_ms: u64,
    pub error_message: Option<String>,
    pub snapshot_before: Option<MasterTree>,
    pub snapshot_after: Option<MasterTree>,
}

#[derive(Debug)]
pub struct QemuPatchEngine {
    pub master: Arc<RwLock<MasterTree>>,
    pub config: QemuPatchConfig,
    pub clock: LogicalClock,
}

impl QemuPatchEngine {
    pub fn new(master: Arc<RwLock<MasterTree>>, config: QemuPatchConfig) -> Self {
        Self {
            master,
            config,
            clock: LogicalClock::new(),
        }
    }

    pub fn apply_patch<F>(&self, patch_fn: F) -> Result<PatchResult>
    where
        F: FnOnce(&mut MasterTree) -> Result<()>,
    {
        let mut snapshot_before = None;
        let mut snapshot_after = None;

        if self.config.snapshot_before_patch {
            snapshot_before = Some(self.master.read().clone());
        }

        let start = self.clock.tick();

        {
            let mut master = self.master.write();
            patch_fn(&mut master)?;
        }

        let end = self.clock.tick();
        let runtime_ms = end.0.saturating_sub(start.0);

        if runtime_ms > self.config.max_runtime_ms {
            return Ok(PatchResult {
                success: false,
                runtime_ms,
                error_message: Some("patch exceeded max runtime".into()),
                snapshot_before,
                snapshot_after: None,
            });
        }

        if self.config.snapshot_after_patch {
            snapshot_after = Some(self.master.read().clone());
        }

        Ok(PatchResult {
            success: true,
            runtime_ms,
            error_message: None,
            snapshot_before,
            snapshot_after,
        })
    }
}
