use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use crate::payload::Payload;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeId(pub u64);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub payload: Payload,
}

impl Node {
    pub fn new(id: NodeId, parent: Option<NodeId>, payload: Payload) -> Self {
        Self {
            id,
            parent,
            children: Vec::new(),
            payload,
        }
    }

    pub fn add_child(&mut self, child: NodeId) {
        self.children.push(child);
    }

    pub fn remove_child(&mut self, child: NodeId) {
        self.children.retain(|c| *c != child);
    }
}

impl NodeId {
    pub fn root() -> Self {
        NodeId(1)
    }
}
