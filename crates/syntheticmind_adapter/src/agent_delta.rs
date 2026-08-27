use std::sync::Arc;

use common::error::{Error, Result};
use common::time::{LogicalClock, LogicalTime};
use delta_engine::{Delta, DeltaOp, DeltaMagnitudeEstimator};
use master_tree_core::{NodeId, Payload};
use serde::{Serialize, Deserialize};

use crate::semantic_router::SemanticRouter;
use crate::config::AdapterConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDeltaContext {
    pub agent_id: u64,
    pub timestamp: LogicalTime,
    pub semantic_score: f32,
}

#[derive(Debug)]
pub struct AgentDeltaBuilder {
    pub config: AdapterConfig,
    pub semantic_router: Arc<SemanticRouter>,
    pub magnitude: DeltaMagnitudeEstimator,
    pub clock: LogicalClock,
}

impl AgentDeltaBuilder {
    pub fn new(config: AdapterConfig, semantic_router: Arc<SemanticRouter>) -> Self {
        Self {
            config,
            semantic_router,
            magnitude: DeltaMagnitudeEstimator::default(),
            clock: LogicalClock::new(),
        }
    }

    pub fn build_update_payload(
        &self,
        node: NodeId,
        new_latent: Vec<f32>,
        agent_id: u64,
    ) -> Result<Delta> {
        if new_latent.len() != self.config.latent_dim {
            return Err(Error::invalid_state("latent dimension mismatch"));
        }

        let payload = Payload::Latent(new_latent);

        let op = DeltaOp::UpdatePayload {
            node,
            new_payload: payload,
        };

        let mut delta = Delta::empty(agent_id, self.clock.tick());
        delta.add_op(op);
        delta.magnitude = self.magnitude.estimate(&delta);

        Ok(delta)
    }

    pub fn build_add_child(
        &self,
        parent: NodeId,
        child_id: NodeId,
        child_payload: Payload,
        agent_id: u64,
    ) -> Result<Delta> {
        let child_node = master_tree_core::Node::new(child_id, Some(parent), child_payload);

        let op = DeltaOp::AddChild {
            parent,
            child: child_node,
        };

        let mut delta = Delta::empty(agent_id, self.clock.tick());
        delta.add_op(op);
        delta.magnitude = self.magnitude.estimate(&delta);

        Ok(delta)
    }

    pub fn build_redirect(
        &self,
        from: NodeId,
        old_target: NodeId,
        new_target: NodeId,
        agent_id: u64,
    ) -> Result<Delta> {
        let op = DeltaOp::RedirectEdge {
            from,
            old_target,
            new_target,
        };

        let mut delta = Delta::empty(agent_id, self.clock.tick());
        delta.add_op(op);
        delta.magnitude = self.magnitude.estimate(&delta);

        Ok(delta)
    }

    pub fn build_remove(
        &self,
        node: NodeId,
        agent_id: u64,
    ) -> Result<Delta> {
        let op = DeltaOp::RemoveNode { node };

        let mut delta = Delta::empty(agent_id, self.clock.tick());
        delta.add_op(op);
        delta.magnitude = self.magnitude.estimate(&delta);

        Ok(delta)
    }
}
