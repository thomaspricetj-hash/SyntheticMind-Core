use delta_engine::Delta;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum BranchDecision {
    StayOnBranch,
    SpawnNewBranch,
    MarkForCollapse,
    MarkForPrune,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchDetector {
    pub magnitude_threshold: f32,
    pub length_threshold: usize,
    pub collapse_magnitude_threshold: f32,
    pub collapse_length_threshold: usize,
    pub prune_failure_ratio_threshold: f32,
}

impl BranchDetector {
    pub fn new(
        magnitude_threshold: f32,
        length_threshold: usize,
        collapse_magnitude_threshold: f32,
        collapse_length_threshold: usize,
        prune_failure_ratio_threshold: f32,
    ) -> Self {
        Self {
            magnitude_threshold,
            length_threshold,
            collapse_magnitude_threshold,
            collapse_length_threshold,
            prune_failure_ratio_threshold,
        }
    }

    pub fn decide(
        &self,
        current_total_magnitude: f32,
        current_length: usize,
        new_delta: &Delta,
        success_count: u64,
        failure_count: u64,
    ) -> BranchDecision {
        let total_mag = current_total_magnitude + new_delta.magnitude;
        let total_len = current_length + 1;

        let failure_ratio = if success_count + failure_count == 0 {
            0.0
        } else {
            failure_count as f32 / (success_count + failure_count) as f32
        };

        if failure_ratio >= self.prune_failure_ratio_threshold {
            return BranchDecision::MarkForPrune;
        }

        if total_mag >= self.collapse_magnitude_threshold || total_len >= self.collapse_length_threshold {
            return BranchDecision::MarkForCollapse;
        }

        if total_mag >= self.magnitude_threshold || total_len >= self.length_threshold {
            BranchDecision::SpawnNewBranch
        } else {
            BranchDecision::StayOnBranch
        }
    }
}
