use std::sync::Arc;

use common::error::{Error, Result};
use delta_engine::{Delta, DeltaOp};
use master_tree_core::{MasterTree, NodeId};
use parking_lot::RwLock;
use serde::{Serialize, Deserialize};

use crate::state_graph::KernelStateGraph;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelDeltaConfig {
    pub allow_missing_nodes: bool,
}

impl Default for KernelDeltaConfig {
    fn default() -> Self {
        Self {
            allow_missing_nodes: false,
        }
    }
}

#[derive(Debug)]
pub struct KernelDeltaBridge {
    pub graph: Arc<RwLock<KernelStateGraph>>,
    pub master: Arc<RwLock<MasterTree>>,
    pub config: KernelDeltaConfig,
}

impl KernelDeltaBridge {
    pub fn new(
        graph: Arc<RwLock<KernelStateGraph>>,
        master: Arc<RwLock<MasterTree>>,
        config: KernelDeltaConfig,
    ) -> Self {
        Self { graph, master, config }
    }

    pub fn apply_delta(&self, delta: &Delta) -> Result<()> {
        let mut graph = self.graph.write();
        let mut master = self.master.write();

        for op in &delta.ops {
            match op {
                DeltaOp::UpdatePayload { node, new_payload } => {
                    let node_id: NodeId = *node;   // <-- meaningful use of NodeId

                    let ts = graph.clock.tick();

                    if let Some(n) = graph.nodes.get_mut(&node_id) {
                        n.payload = new_payload.clone();
                        n.last_updated = ts;
                    } else if !self.config.allow_missing_nodes {
                        return Err(Error::not_found("kernel node"));
                    }

                    if let Some(m) = master.nodes.get_mut(&node_id) {
                        m.payload = new_payload.clone();
                    }
                }

                DeltaOp::AddChild { parent, child } => {
                    let parent_id: NodeId = *parent;   // <-- meaningful use
                    let child_id: NodeId = child.id;   // <-- meaningful use

                    graph.add_node(child_id, child_id.0.to_string(), child.payload.clone())?;
                    graph.add_edge(parent_id, child_id, "child".into())?;

                    master.nodes.insert(child_id, child.clone());
                    if let Some(p) = master.nodes.get_mut(&parent_id) {
                        p.children.push(child_id);
                    }
                }

                DeltaOp::RemoveNode { node } => {
                    let node_id: NodeId = *node;   // <-- meaningful use

                    graph.remove_node(node_id)?;
                    master.nodes.remove(&node_id);
                }

                DeltaOp::RedirectEdge { from, old_target, new_target } => {
                    let from_id: NodeId = *from;               // <-- meaningful use
                    let old_id: NodeId = *old_target;          // <-- meaningful use
                    let new_id: NodeId = *new_target;          // <-- meaningful use

                    graph.redirect_edge(from_id, old_id, new_id)?;

                    if let Some(n) = master.nodes.get_mut(&from_id) {
                        for c in &mut n.children {
                            if *c == old_id {
                                *c = new_id;
                            }
                        }
                    }
                }
            }
        }

        master.bump_version();
        Ok(())
    }
}
