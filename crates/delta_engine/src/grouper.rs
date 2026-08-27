use crate::{Delta, DeltaGroup, DeltaGrouper, DeltaOp};

/// Semantic/structural grouper based on ops and payload patterns.
pub struct SemanticGrouper;

impl SemanticGrouper {
    pub fn new() -> Self {
        Self
    }

    fn is_structural(op: &DeltaOp) -> bool {
        matches!(
            op,
            DeltaOp::AddChild { .. }
                | DeltaOp::RemoveNode { .. }
                | DeltaOp::RedirectEdge { .. }
        )
    }

    fn is_payload(op: &DeltaOp) -> bool {
        matches!(op, DeltaOp::UpdatePayload { .. })
    }

    fn structural_ratio(delta: &Delta) -> f32 {
        if delta.ops.is_empty() {
            return 0.0;
        }

        let structural = delta
            .ops
            .iter()
            .filter(|op| Self::is_structural(op))
            .count() as f32;

        structural / delta.ops.len() as f32
    }

    fn payload_ratio(delta: &Delta) -> f32 {
        if delta.ops.is_empty() {
            return 0.0;
        }

        let payload = delta
            .ops
            .iter()
            .filter(|op| Self::is_payload(op))
            .count() as f32;

        payload / delta.ops.len() as f32
    }
}

impl DeltaGrouper for SemanticGrouper {
    fn group(&self, delta: &Delta) -> DeltaGroup {
        let structural = Self::structural_ratio(delta);
        let payload = Self::payload_ratio(delta);

        // Mostly payload → semantic
        if payload > 0.7 && structural < 0.3 {
            DeltaGroup::Semantic
        }
        // Mostly structural → structural
        else if structural > 0.7 {
            DeltaGroup::Structural
        }
        // Mixed but small → KV slice
        else if delta.ops.len() <= 8 {
            DeltaGroup::KvSlice
        }
        // Large mixed → latent
        else if delta.ops.len() > 8 {
            DeltaGroup::Latent
        } else {
            DeltaGroup::Custom
        }
    }
}
