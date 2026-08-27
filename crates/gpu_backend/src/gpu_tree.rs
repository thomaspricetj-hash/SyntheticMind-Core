use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Arc;

use common::error::Result;
use master_tree_core::{MasterTree, NodeId, Node};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::hbm_layout::{HbmLayout, HbmLayoutConfig, GpuNodeHandle};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuTreeConfig {
    pub hbm_layout: HbmLayoutConfig,
}

impl Default for GpuTreeConfig {
    fn default() -> Self {
        Self {
            hbm_layout: HbmLayoutConfig::default(),
        }
    }
}

#[derive(Debug)]
pub struct GpuTree {
    pub master: Arc<RwLock<MasterTree>>,
    pub layout: HbmLayout,
    pub device_ptr: *mut c_void,
    pub capacity_nodes: usize,
}

impl GpuTree {
    pub fn new(master: Arc<RwLock<MasterTree>>, config: GpuTreeConfig) -> Result<Self> {
        let layout = HbmLayout::new(config.hbm_layout.clone());
        let capacity_nodes = config.hbm_layout.max_nodes;

        // In real code, allocate GPU memory here (cudaMalloc / hipMalloc / etc.)
        let device_ptr: *mut c_void = null_mut();

        Ok(Self {
            master,
            layout,
            device_ptr,
            capacity_nodes,
        })
    }

    pub fn sync_from_master(&mut self) -> Result<()> {
        let master = self.master.read();
        let nodes: Vec<(NodeId, &Node)> =
            master.nodes.iter().map(|(id, node)| (*id, node)).collect();

        self.layout.build_from_master(&nodes);

        // Real implementation: pack node payloads into GPU buffers and memcpy to device_ptr.
        Ok(())
    }

    pub fn get_handle(&self, node_id: NodeId) -> Option<GpuNodeHandle> {
        self.layout.get_handle(node_id)
    }

    pub fn get_node_id(&self, handle: GpuNodeHandle) -> Option<NodeId> {
        self.layout.get_node_id(handle)
    }
}
