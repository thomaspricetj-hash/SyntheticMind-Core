use std::sync::Arc;

use common::error::{Error, Result};
use master_tree_core::{Payload, MasterTree, NodeId};   // PATCH: NodeId added
use parking_lot::RwLock;
use serde::{Serialize, Deserialize};

use crate::config::AdapterConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KvWebbConfig {
    pub enabled: bool,
    pub default_slice_len: usize,
}

impl Default for KvWebbConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            default_slice_len: 64,
        }
    }
}

#[derive(Debug)]
pub struct KvWebbBridge {
    pub config: KvWebbConfig,
    pub adapter_config: AdapterConfig,
    pub master: Arc<RwLock<MasterTree>>,
}

impl KvWebbBridge {
    pub fn new(
        config: KvWebbConfig,
        adapter_config: AdapterConfig,
        master: Arc<RwLock<MasterTree>>,
    ) -> Self {
        Self {
            config,
            adapter_config,
            master,
        }
    }

    pub fn build_kv_payload(&self, start: usize) -> Payload {
        Payload::KvSlice {
            start,
            len: self.config.default_slice_len,
        }
    }

    pub fn attach_kv_slice(&self, node_id: NodeId, start: usize) -> Result<()> {
        if !self.config.enabled {
            return Err(Error::invalid_state("KV-Webb disabled"));
        }

        let payload = self.build_kv_payload(start);

        let mut master = self.master.write();

        if let Some(node) = master.nodes.get_mut(&node_id) {
            node.payload = payload;
            master.bump_version();
            Ok(())
        } else {
            Err(Error::not_found("node"))
        }
    }
}


