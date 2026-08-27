use master_tree_core::{NodeId, Node};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GpuNodeHandle {
    pub index: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HbmLayoutConfig {
    pub max_nodes: usize,
    pub alignment_bytes: usize,
}

impl Default for HbmLayoutConfig {
    fn default() -> Self {
        Self {
            max_nodes: 1_000_000,
            alignment_bytes: 128,
        }
    }
}

#[derive(Debug)]
pub struct HbmLayout {
    pub config: HbmLayoutConfig,
    pub id_to_handle: Vec<Option<GpuNodeHandle>>,
    pub handle_to_id: Vec<Option<NodeId>>,
}

impl HbmLayout {
    pub fn new(config: HbmLayoutConfig) -> Self {
        Self {
            id_to_handle: vec![None; config.max_nodes],
            handle_to_id: vec![None; config.max_nodes],
            config,
        }
    }

    pub fn map_node(&mut self, node_id: NodeId, handle: GpuNodeHandle) {
        let idx = handle.index as usize;
        if idx < self.config.max_nodes {
            self.handle_to_id[idx] = Some(node_id);
        }
    }

    pub fn get_handle(&self, node_id: NodeId) -> Option<GpuNodeHandle> {
        self.id_to_handle
            .iter()
            .enumerate()
            .find_map(|(idx, opt)| {
                if let Some(h) = opt {
                    if self.handle_to_id[idx] == Some(node_id) {
                        return Some(*h);
                    }
                }
                None
            })
    }

    pub fn get_node_id(&self, handle: GpuNodeHandle) -> Option<NodeId> {
        let idx = handle.index as usize;
        if idx < self.config.max_nodes {
            self.handle_to_id[idx]
        } else {
            None
        }
    }

    pub fn build_from_master(&mut self, nodes: &[(NodeId, &Node)]) {
        let mut next_index: u32 = 0;
        for (id, _node) in nodes {
            if next_index as usize >= self.config.max_nodes {
                break;
            }
            let handle = GpuNodeHandle { index: next_index };
            self.map_node(*id, handle);
            next_index += 1;
        }
    }
}
