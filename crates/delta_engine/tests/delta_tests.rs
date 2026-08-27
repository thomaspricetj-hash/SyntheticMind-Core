use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use delta_engine::{Delta, DeltaOp, DeltaRouter};
use common::time::LogicalClock;

#[test]
fn test_apply_update_payload_delta() {
    let clock = LogicalClock::new();

    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let tree = Arc::new(parking_lot::RwLock::new(tree));

    let delta = Delta {
        id: 1,
        ops: vec![DeltaOp::UpdatePayload {
            node: NodeId(2),
            new_payload: Payload::symbol("updated"),
        }],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    // FIX: DeltaRouterConfig is not exported → use Default::default()
    let router = DeltaRouter::new(tree.clone(), Default::default());
    router.apply_delta(&delta).unwrap();

    // Extract payload first to drop read-lock before match
    let payload = tree
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload {
        Payload::Symbol(ref s) => assert_eq!(s, "updated"),
        _ => panic!("Payload was not updated correctly"),
    }
}
