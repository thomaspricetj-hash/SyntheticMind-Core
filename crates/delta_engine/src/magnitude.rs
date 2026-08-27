use serde::{Deserialize, Serialize};

use crate::Delta;
use crate::ops::DeltaOp;
use master_tree_core::Payload;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaMagnitudeEstimator {
    pub base_cost_update: f32,
    pub base_cost_add_child: f32,
    pub base_cost_remove_node: f32,
    pub base_cost_redirect_edge: f32,
    pub payload_latent_weight: f32,
    pub payload_symbol_weight: f32,
}

impl Default for DeltaMagnitudeEstimator {
    fn default() -> Self {
        Self {
            base_cost_update: 1.0,
            base_cost_add_child: 2.0,
            base_cost_remove_node: 1.5,
            base_cost_redirect_edge: 1.0,
            payload_latent_weight: 0.1,
            payload_symbol_weight: 0.05,
        }
    }
}

impl DeltaMagnitudeEstimator {
    pub fn estimate(&self, delta: &Delta) -> f32 {
        delta
            .ops
            .iter()
            .map(|op| self.estimate_op(op))
            .sum()
    }

    fn estimate_op(&self, op: &DeltaOp) -> f32 {
        match op {
            DeltaOp::UpdatePayload { new_payload, .. } => {
                self.base_cost_update + self.payload_cost(new_payload)
            }
            DeltaOp::AddChild { child, .. } => {
                self.base_cost_add_child + self.payload_cost(&child.payload)
            }
            DeltaOp::RemoveNode { .. } => self.base_cost_remove_node,
            DeltaOp::RedirectEdge { .. } => self.base_cost_redirect_edge,
        }
    }

    fn payload_cost(&self, payload: &Payload) -> f32 {
        match payload {
            Payload::Latent(vec) => {
                let norm: f32 = vec.iter().map(|v| v.abs()).sum();
                norm * self.payload_latent_weight
            }
            Payload::Symbol(s) => s.len() as f32 * self.payload_symbol_weight,
            Payload::KvSlice { .. } => 0.5,
            Payload::Custom(_) => 1.0,
        }
    }
}
