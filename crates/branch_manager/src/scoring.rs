use serde::{Deserialize, Serialize};

use crate::BranchTree;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BranchScore {
    pub stability_score: f32,
    pub utility_score: f32,
    pub collapse_score: f32,
    pub prune_score: f32,
}

impl BranchScore {
    pub fn zero() -> Self {
        Self {
            stability_score: 0.0,
            utility_score: 0.0,
            collapse_score: 0.0,
            prune_score: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchScorer {
    pub stability_weight: f32,
    pub utility_weight: f32,
    pub magnitude_penalty_weight: f32,
    pub length_penalty_weight: f32,
}

impl BranchScorer {
    pub fn new(
        stability_weight: f32,
        utility_weight: f32,
        magnitude_penalty_weight: f32,
        length_penalty_weight: f32,
    ) -> Self {
        Self {
            stability_weight,
            utility_weight,
            magnitude_penalty_weight,
            length_penalty_weight,
        }
    }

    pub fn score(&self, branch: &BranchTree) -> BranchScore {
        let meta = &branch.metadata;

        // --- Stability score (success rate) ---
        let total_uses = meta.successful_uses.value() + meta.failed_uses.value();
        let stability_score = if total_uses == 0 {
            0.0
        } else {
            meta.successful_uses.value() as f32 / total_uses as f32
        };

        // --- Utility score (semantic + structural contribution) ---
        let total_deltas = meta.total_deltas as f32;

        let semantic_ratio = if total_deltas == 0.0 {
            0.0
        } else {
            meta.semantic_deltas as f32 / total_deltas
        };

        let structural_ratio = if total_deltas == 0.0 {
            0.0
        } else {
            meta.structural_deltas as f32 / total_deltas
        };

        // Base utility = semantic + structural contribution
        let mut utility_score =
            semantic_ratio * 0.6 +   // semantic work is more valuable
            structural_ratio * 0.4;  // structural edits matter but less

        // --- Skimming penalty: branches with lots of skimmed deltas have lower utility ---
        let skim_penalty = meta.custom_deltas as f32 * 0.01;
        utility_score -= skim_penalty;

        // --- Bloom bonus: semantic expansions increase utility ---
        let bloom_bonus = meta.semantic_deltas as f32 * 0.005;
        utility_score += bloom_bonus;

        // --- Penalties ---
        let magnitude_penalty = branch.total_magnitude() * self.magnitude_penalty_weight;
        let length_penalty = branch.total_deltas() as f32 * self.length_penalty_weight;

        // --- Collapse score ---
        let collapse_score =
            self.stability_weight * stability_score +
            self.utility_weight * utility_score -
            magnitude_penalty -
            length_penalty;

        // --- Prune score ---
        let prune_score =
            (1.0 - stability_score) * self.stability_weight +
            magnitude_penalty +
            length_penalty +
            skim_penalty; // skim-heavy branches prune earlier

        BranchScore {
            stability_score,
            utility_score,
            collapse_score,
            prune_score,
        }
    }
}

