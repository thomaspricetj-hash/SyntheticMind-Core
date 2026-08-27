use std::collections::{HashMap, HashSet};
use serde::{Serialize, Deserialize};
use master_tree_core::{NodeId, Payload};
use common::error::{Error, Result};
use common::time::{LogicalClock, LogicalTime};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelNode {
    pub id: NodeId,
    pub name: String,
    pub payload: Payload,
    pub last_updated: LogicalTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelEdge {
    pub from: NodeId,
    pub to: NodeId,
    pub relation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelStateGraphConfig {
    pub max_nodes: usize,
    pub max_edges: usize,
}

impl Default for KernelStateGraphConfig {
    fn default() -> Self {
        Self {
            max_nodes: 100_000,
            max_edges: 500_000,
        }
    }
}

#[derive(Debug)]
pub struct KernelStateGraph {
    pub nodes: HashMap<NodeId, KernelNode>,
    pub edges: HashSet<(NodeId, NodeId)>,
    pub relations: HashMap<(NodeId, NodeId), String>,
    pub config: KernelStateGraphConfig,
    pub clock: LogicalClock,
}

impl KernelStateGraph {
    pub fn new(config: KernelStateGraphConfig) -> Self {
        Self {
            nodes: HashMap::new(),
            edges: HashSet::new(),
            relations: HashMap::new(),
            config,
            clock: LogicalClock::new(),
        }
    }

    pub fn add_node(&mut self, id: NodeId, name: String, payload: Payload) -> Result<()> {
        if self.nodes.len() >= self.config.max_nodes {
            return Err(Error::invalid_state("max kernel nodes reached"));
        }

        let time = self.clock.tick();
        let node = KernelNode {
            id,
            name,
            payload,
            last_updated: time,
        };

        self.nodes.insert(id, node);
        Ok(())
    }

    pub fn update_node_payload(&mut self, id: NodeId, payload: Payload) -> Result<()> {
        let time = self.clock.tick();
        let node = self.nodes.get_mut(&id).ok_or_else(|| Error::not_found("kernel node"))?;
        node.payload = payload;
        node.last_updated = time;
        Ok(())
    }

    pub fn add_edge(&mut self, from: NodeId, to: NodeId, relation: String) -> Result<()> {
        if self.edges.len() >= self.config.max_edges {
            return Err(Error::invalid_state("max kernel edges reached"));
        }

        if !self.nodes.contains_key(&from) || !self.nodes.contains_key(&to) {
            return Err(Error::not_found("kernel edge endpoints"));
        }

        self.edges.insert((from, to));
        self.relations.insert((from, to), relation);
        Ok(())
    }

    pub fn remove_node(&mut self, id: NodeId) -> Result<()> {
        self.nodes.remove(&id);
        self.edges.retain(|(f, t)| *f != id && *t != id);
        self.relations.retain(|(f, t), _| *f != id && *t != id);
        Ok(())
    }

    pub fn redirect_edge(&mut self, from: NodeId, old: NodeId, new: NodeId) -> Result<()> {
        if !self.nodes.contains_key(&from) || !self.nodes.contains_key(&new) {
            return Err(Error::not_found("kernel redirect endpoints"));
        }

        if self.edges.remove(&(from, old)) {
            let relation = self.relations.remove(&(from, old)).unwrap_or_default();
            self.edges.insert((from, new));
            self.relations.insert((from, new), relation);
        }

        Ok(())
    }
}
