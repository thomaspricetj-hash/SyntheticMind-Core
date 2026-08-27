use serde::{Serialize, Deserialize};
use master_tree_core::{MasterTree, NodeId};
use common::time::{LogicalClock, LogicalTime};
use common::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyReport {
    pub time: LogicalTime,
    pub node: NodeId,
    pub description: String,
    pub severity: f32,
}

#[derive(Debug)]
pub struct AnomalyDetector {
    pub clock: LogicalClock,
    pub payload_change_threshold: f32,
    pub structural_change_threshold: usize,
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self {
            clock: LogicalClock::new(),
            payload_change_threshold: 5.0,
            structural_change_threshold: 3,
        }
    }
}

impl AnomalyDetector {
    pub fn detect_payload_anomaly(
        &self,
        old_payload: &master_tree_core::Payload,
        new_payload: &master_tree_core::Payload,
        node: NodeId,
    ) -> Option<AnomalyReport> {
        let severity = match (old_payload, new_payload) {
            (master_tree_core::Payload::Latent(a), master_tree_core::Payload::Latent(b)) => {
                let diff: f32 = a.iter().zip(b.iter()).map(|(x, y)| (x - y).abs()).sum();
                diff
            }
            _ => 0.0,
        };

        if severity >= self.payload_change_threshold {
            return Some(AnomalyReport {
                time: self.clock.tick(),
                node,
                description: "payload anomaly detected".into(),
                severity,
            });
        }

        None
    }

    pub fn detect_structural_anomaly(
        &self,
        old_children: &[NodeId],
        new_children: &[NodeId],
        node: NodeId,
    ) -> Option<AnomalyReport> {
        let diff = old_children.len().abs_diff(new_children.len());
        if diff >= self.structural_change_threshold {
            return Some(AnomalyReport {
                time: self.clock.tick(),
                node,
                description: "structural anomaly detected".into(),
                severity: diff as f32,
            });
        }
        None
    }
}
