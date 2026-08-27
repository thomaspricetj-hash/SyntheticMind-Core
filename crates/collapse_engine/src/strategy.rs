use common::time::LogicalTime;
use serde::{Deserialize, Serialize};

use branch_manager::BranchTree;

pub trait CollapseStrategy: Send + Sync + 'static {
    fn should_collapse(&self, branch: &BranchTree, now: LogicalTime) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultCollapseStrategy {
    pub min_successes: u64,
    pub max_fail_ratio: f32,
    pub min_age_ticks: u64,
}

impl DefaultCollapseStrategy {
    pub fn new(min_successes: u64, max_fail_ratio: f32, min_age_ticks: u64) -> Self {
        Self {
            min_successes,
            max_fail_ratio,
            min_age_ticks,
        }
    }
}

impl CollapseStrategy for DefaultCollapseStrategy {
    fn should_collapse(&self, branch: &BranchTree, now: LogicalTime) -> bool {
        let meta = &branch.metadata;

        let total_uses = meta.successful_uses.value() + meta.failed_uses.value();
        if total_uses < self.min_successes {
            return false;
        }

        let fail_ratio = if total_uses == 0 {
            0.0
        } else {
            meta.failed_uses.value() as f32 / total_uses as f32
        };

        if fail_ratio > self.max_fail_ratio {
            return false;
        }

        let age = now.0.saturating_sub(meta.created_at.0);
        if age < self.min_age_ticks {
            return false;
        }

        true
    }
}
