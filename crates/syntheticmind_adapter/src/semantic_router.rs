use std::sync::Arc;

use common::time::{LogicalClock, LogicalTime};
use master_tree_core::{MasterTree, NodeId, Payload};
use parking_lot::RwLock;
use serde::{Serialize, Deserialize};

use crate::config::AdapterConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticRouteDecision {
    pub target_node: NodeId,
    pub score: f32,
    pub timestamp: LogicalTime,
}

#[derive(Debug)]
pub struct SemanticRouter {
    pub master: Arc<RwLock<MasterTree>>,
    pub config: AdapterConfig,
    pub clock: LogicalClock,
}

impl SemanticRouter {
    pub fn new(master: Arc<RwLock<MasterTree>>, config: AdapterConfig) -> Self {
        Self {
            master,
            config,
            clock: LogicalClock::new(),
        }
    }

    pub fn route_latent(&self, latent: &[f32]) -> Option<SemanticRouteDecision> {
        let master = self.master.read();

        let mut best_score = 0.0;
        let mut best_node = None;

        for (id, node) in master.nodes.iter() {
            if let Payload::Latent(existing) = &node.payload {
                let score = self.cosine_similarity(latent, existing);
                if score > best_score {
                    best_score = score;
                    best_node = Some(*id);
                }
            }
        }

        if best_score >= self.config.semantic_threshold {
            Some(SemanticRouteDecision {
                target_node: best_node.unwrap(),
                score: best_score,
                timestamp: self.clock.tick(),
            })
        } else {
            None
        }
    }

    fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        let mut dot = 0.0;
        let mut na = 0.0;
        let mut nb = 0.0;

        for (x, y) in a.iter().zip(b.iter()) {
            dot += x * y;
            na += x * x;
            nb += y * y;
        }

        if na == 0.0 || nb == 0.0 {
            return 0.0;
        }

        dot / (na.sqrt() * nb.sqrt())
    }
}
