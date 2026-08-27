use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Arc;

use common::error::Result;
use delta_engine::{Delta, DeltaOp};
use master_tree_core::{MasterTree, NodeId};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::gpu_tree::GpuTree;
use crate::hbm_layout::GpuNodeHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuDeltaConfig {
    pub batch_size: usize,
}

impl Default for GpuDeltaConfig {
    fn default() -> Self {
        Self { batch_size: 1024 }
    }
}

#[derive(Debug)]
pub struct GpuDeltaApplier {
    pub master: Arc<RwLock<MasterTree>>,
    pub gpu_tree: Arc<RwLock<GpuTree>>,
    pub config: GpuDeltaConfig,
    pub kernel_apply_delta_ptr: *mut c_void,
}

impl GpuDeltaApplier {
    pub fn new(
        master: Arc<RwLock<MasterTree>>,
        gpu_tree: Arc<RwLock<GpuTree>>,
        config: GpuDeltaConfig,
    ) -> Result<Self> {
        // Real implementation: load compiled GPU kernel symbol here.
        let kernel_apply_delta_ptr: *mut c_void = null_mut();

        Ok(Self {
            master,
            gpu_tree,
            config,
            kernel_apply_delta_ptr,
        })
    }

    pub fn apply_batch(&self, deltas: &[Delta]) -> Result<()> {
        if deltas.is_empty() {
            return Ok(());
        }

        // For now, we just apply to CPU master and rely on sync_from_master().
        // Real implementation would:
        //  - translate NodeId -> GpuNodeHandle
        //  - build GPU-friendly delta buffers
        //  - launch kernel on device_ptr

        let mut master = self.master.write();
        for delta in deltas {
            self.apply_delta_cpu(&mut master, delta)?;
        }
        master.bump_version();

        Ok(())
    }

    fn apply_delta_cpu(&self, master: &mut MasterTree, delta: &Delta) -> Result<()> {
        for op in &delta.ops {
            match op {
                DeltaOp::UpdatePayload { node, new_payload } => {
                    if let Some(n) = master.nodes.get_mut(node) {
                        n.payload = new_payload.clone();
                    } else {
                        return Err(common::error::Error::not_found("node"));
                    }
                }
                DeltaOp::AddChild { parent, child } => {
                    let id = child.id;
                    master.nodes.insert(id, child.clone());
                    if let Some(p) = master.nodes.get_mut(parent) {
                        p.children.push(id);
                    } else {
                        return Err(common::error::Error::not_found("parent"));
                    }
                }
                DeltaOp::RemoveNode { node } => {
                    master.nodes.remove(node);
                }
                DeltaOp::RedirectEdge { from, old_target, new_target } => {
                    if let Some(n) = master.nodes.get_mut(from) {
                        for c in &mut n.children {
                            if *c == *old_target {
                                *c = *new_target;
                            }
                        }
                    } else {
                        return Err(common::error::Error::not_found("from"));
                    }
                }
            }
        }
        Ok(())
    }

    fn _node_to_handle(&self, node_id: NodeId) -> Option<GpuNodeHandle> {
        let gpu_tree = self.gpu_tree.read();
        gpu_tree.get_handle(node_id)
    }
}
