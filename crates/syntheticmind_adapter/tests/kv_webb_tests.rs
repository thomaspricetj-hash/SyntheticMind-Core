use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use syntheticmind_adapter::{KvWebbBridge, KvWebbConfig, AdapterConfig};

#[test]
fn test_kv_webb_attach() {
    // Build master tree
    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let master = Arc::new(parking_lot::RwLock::new(tree));

    // KV-Webb config + adapter config
    let config = KvWebbConfig::default();
    let adapter = AdapterConfig::default();

    // Bridge now requires master.clone()
    let bridge = KvWebbBridge::new(config.clone(), adapter.clone(), master.clone());

    // Updated API: only (node_id, start)
    bridge.attach_kv_slice(NodeId(2), 100).unwrap();

    // Extract payload safely (drop read-lock before match)
    let payload = master
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload {
        Payload::KvSlice { start, len } => {
            assert_eq!(start, 100);
            assert_eq!(len, config.default_slice_len);
        }
        _ => panic!("wrong payload type"),
    }
}
