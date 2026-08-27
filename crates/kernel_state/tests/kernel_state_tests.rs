use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use kernel_state::{
    KernelStateGraph, KernelStateGraphConfig,
    KernelDeltaBridge, KernelDeltaConfig,
};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

#[test]
fn test_kernel_delta_bridge() {
    let clock = LogicalClock::new();

    // Kernel graph
    let mut graph = KernelStateGraph::new(KernelStateGraphConfig::default());
    graph.add_node(NodeId(2), "proc".into(), Payload::symbol("p")).unwrap();

    // Master tree
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("p"));

    let graph = Arc::new(parking_lot::RwLock::new(graph));
    let master = Arc::new(parking_lot::RwLock::new(master));

    let bridge = KernelDeltaBridge::new(
        graph.clone(),
        master.clone(),
        KernelDeltaConfig::default(),
    );

    let delta = Delta {
        id: 1,
        ops: vec![DeltaOp::UpdatePayload {
            node: NodeId(2),
            new_payload: Payload::symbol("updated"),
        }],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    bridge.apply_delta(&delta).unwrap();

    // Extract payload first to drop read-lock before matching
    let payload = master
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload {
        Payload::Symbol(ref s) => assert_eq!(s, "updated"),
        _ => panic!("Kernel delta did not update payload to 'updated'"),
    }
}
