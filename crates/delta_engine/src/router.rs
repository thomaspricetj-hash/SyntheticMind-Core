use std::sync::Arc;

use common::error::Result;
use master_tree_core::{MasterTree, NodeId};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::{Delta, ops::DeltaOp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaRouterConfig {
    pub allow_missing_nodes: bool,
}

impl Default for DeltaRouterConfig {
    fn default() -> Self {
        Self {
            allow_missing_nodes: false,
        }
    }
}

#[derive(Debug)]
pub struct DeltaRouter {
    master: Arc<RwLock<MasterTree>>,
    config: DeltaRouterConfig,
}

impl DeltaRouter {
    pub fn new(master: Arc<RwLock<MasterTree>>, config: DeltaRouterConfig) -> Self {
        Self { master, config }
    }

    pub fn apply_delta(&self, delta: &Delta) -> Result<()> {
        let mut tree = self.master.write();
        for op in &delta.ops {
            self.apply_op(&mut tree, op)?;
        }
        tree.bump_version();
        Ok(())
    }

    fn apply_op(&self, tree: &mut MasterTree, op: &DeltaOp) -> Result<()> {
        match op {
            DeltaOp::UpdatePayload { node, new_payload } => {
                if let Some(n) = tree.nodes.get_mut(node) {
                    n.payload = new_payload.clone();
                    Ok(())
                } else if self.config.allow_missing_nodes {
                    Ok(())
                } else {
                    Err(common::error::Error::not_found("node"))
                }
            }
            DeltaOp::AddChild { parent, child } => {
                let id = child.id;
                tree.nodes.insert(id, child.clone());
                if let Some(p) = tree.nodes.get_mut(parent) {
                    p.children.push(id);
                    Ok(())
                } else if self.config.allow_missing_nodes {
                    Ok(())
                } else {
                    Err(common::error::Error::not_found("parent"))
                }
            }
            DeltaOp::RemoveNode { node } => {
                tree.nodes.remove(node);
                Ok(())
            }
            DeltaOp::RedirectEdge { from, old_target, new_target } => {
                if let Some(n) = tree.nodes.get_mut(from) {
                    for c in &mut n.children {
                        if *c == *old_target {
                            *c = *new_target;
                        }
                    }
                    Ok(())
                } else if self.config.allow_missing_nodes {
                    Ok(())
                } else {
                    Err(common::error::Error::not_found("from"))
                }
            }
        }
    }

    pub fn node_exists(&self, id: NodeId) -> bool {
        let tree = self.master.read();
        tree.nodes.contains_key(&id)
    }
}
