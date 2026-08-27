use crate::{Delta, DeltaGroup, DeltaClusterer};

/// Real clusterer using cosine similarity + group weighting + magnitude weighting.
pub struct SemanticClusterer {
    pub magnitude_weight: f32,
    pub group_weight: f32,
    pub structural_weight: f32,
}

impl SemanticClusterer {
    pub fn new() -> Self {
        Self {
            magnitude_weight: 0.5,
            group_weight: 0.3,
            structural_weight: 0.2,
        }
    }

    fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if mag_a == 0.0 || mag_b == 0.0 {
            return 0.0;
        }

        dot / (mag_a * mag_b)
    }

    fn magnitude_vector(deltas: &[Delta]) -> Vec<f32> {
        deltas.iter().map(|d| d.magnitude).collect()
    }

    /// FIXED: infer group from ops instead of reading delta.group
    fn infer_group(delta: &Delta) -> DeltaGroup {
        // You can refine this later
        if delta.ops.is_empty() {
            DeltaGroup::Custom
        } else if delta.ops.len() == 1 {
            DeltaGroup::Semantic
        } else if delta.ops.len() <= 4 {
            DeltaGroup::Structural
        } else if delta.ops.len() <= 16 {
            DeltaGroup::KvSlice
        } else {
            DeltaGroup::Latent
        }
    }

    fn group_distribution(deltas: &[Delta]) -> [f32; 5] {
        let mut counts = [0.0; 5];

        for d in deltas {
            match Self::infer_group(d) {
                DeltaGroup::Semantic => counts[0] += 1.0,
                DeltaGroup::Structural => counts[1] += 1.0,
                DeltaGroup::KvSlice => counts[2] += 1.0,
                DeltaGroup::Latent => counts[3] += 1.0,
                DeltaGroup::Custom => counts[4] += 1.0,
            }
        }

        let total: f32 = counts.iter().sum();
        if total == 0.0 {
            return counts;
        }

        for c in &mut counts {
            *c /= total;
        }

        counts
    }

    fn structural_similarity(a: &[Delta], b: &[Delta]) -> f32 {
        let mut matches = 0.0;
        let mut total = 0.0;

        for da in a {
            for db in b {
                total += 1.0;

                if da.ops.len() == db.ops.len() {
                    matches += 1.0;
                }
            }
        }

        if total == 0.0 {
            return 0.0;
        }

        matches / total
    }
}

impl DeltaClusterer for SemanticClusterer {
    fn similarity(&self, a: &[Delta], b: &[Delta]) -> f32 {
        let mag_a = Self::magnitude_vector(a);
        let mag_b = Self::magnitude_vector(b);
        let mag_sim = Self::cosine_similarity(&mag_a, &mag_b);

        let group_a = Self::group_distribution(a);
        let group_b = Self::group_distribution(b);
        let group_sim = Self::cosine_similarity(&group_a.to_vec(), &group_b.to_vec());

        let struct_sim = Self::structural_similarity(a, b);

        self.magnitude_weight * mag_sim
            + self.group_weight * group_sim
            + self.structural_weight * struct_sim
    }
}

