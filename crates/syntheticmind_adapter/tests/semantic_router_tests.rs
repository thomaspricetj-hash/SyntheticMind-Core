use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use syntheticmind_adapter::{SemanticRouter, AdapterConfig};

#[test]
fn test_semantic_routing() {
    let mut tree = MasterTree::new(Payload::empty_latent(4));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::Latent(vec![1.0, 0.0, 0.0, 0.0]));

    let tree = Arc::new(parking_lot::RwLock::new(tree));

    let config = AdapterConfig {
        latent_dim: 4,
        semantic_threshold: 0.1,
        kv_webb_enabled: true,
    };

    let router = SemanticRouter::new(tree.clone(), config);

    let decision = router.route_latent(&[1.0, 0.0, 0.0, 0.0]).unwrap();
    assert_eq!(decision.target_node, NodeId(2));
}
