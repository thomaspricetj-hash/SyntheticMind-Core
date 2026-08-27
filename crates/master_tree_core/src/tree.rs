use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::node::{Node, NodeId};
use crate::payload::Payload;
use crate::version::MasterVersion;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterTree {
    pub nodes: HashMap<NodeId, Node>,
    pub root: NodeId,
    pub version: MasterVersion,
}

impl MasterTree {
    pub fn new(root_payload: Payload) -> Self {
        let root_id = NodeId::root();
        let root_node = Node::new(root_id, None, root_payload);

        let mut nodes = HashMap::new();
        nodes.insert(root_id, root_node);

        Self {
            nodes,
            root: root_id,
            version: MasterVersion::initial(),
        }
    }

    pub fn version(&self) -> MasterVersion {
        self.version
    }

    pub fn bump_version(&mut self) {
        self.version = self.version.next();
    }

    pub fn add_node(&mut self, id: NodeId, parent: Option<NodeId>, payload: Payload) {
        let node = Node::new(id, parent, payload);

        if let Some(p) = parent {
            if let Some(parent_node) = self.nodes.get_mut(&p) {
                parent_node.add_child(id);
            }
        }

        self.nodes.insert(id, node);
        self.bump_version();
    }

    pub fn remove_node(&mut self, id: NodeId) {
        if let Some(node) = self.nodes.remove(&id) {
            if let Some(parent_id) = node.parent {
                if let Some(parent_node) = self.nodes.get_mut(&parent_id) {
                    parent_node.remove_child(id);
                }
            }

            for child in node.children {
                if let Some(child_node) = self.nodes.get_mut(&child) {
                    child_node.parent = None;
                }
            }
        }

        self.bump_version();
    }

    pub fn redirect_edge(&mut self, from: NodeId, old_target: NodeId, new_target: NodeId) {
        if let Some(node) = self.nodes.get_mut(&from) {
            for c in &mut node.children {
                if *c == old_target {
                    *c = new_target;
                }
            }
        }

        self.bump_version();
    }

    /// BFS traversal from any node
    pub fn traverse_bfs(&self, start: NodeId) -> Vec<NodeId> {
        let mut order = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(start);

        while let Some(id) = queue.pop_front() {
            if let Some(node) = self.nodes.get(&id) {
                order.push(id);
                for child in &node.children {
                    queue.push_back(*child);
                }
            }
        }

        order
    }
}


