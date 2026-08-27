use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use gpu_backend::{GpuTree, GpuTreeConfig, GpuDeltaApplier, GpuDeltaConfig};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

#[test]
fn test_gpu_backend_cpu_fallback() {
    let clock = LogicalClock::new();

    // Build master tree
    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let tree = Arc::new(parking_lot::RwLock::new(tree));

    // GPU tree (CPU fallback path)
    let gpu_tree = Arc::new(parking_lot::RwLock::new(
        GpuTree::new(tree.clone(), GpuTreeConfig::default()).unwrap()
    ));

    let applier = GpuDeltaApplier::new(
        tree.clone(),
        gpu_tree.clone(),
        GpuDeltaConfig::default(),
    ).unwrap();

    let delta = Delta {
        id: 1,
        ops: vec![DeltaOp::UpdatePayload {
            node: NodeId(2),
            new_payload: Payload::symbol("gpu_update"),
        }],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    applier.apply_batch(&[delta]).unwrap();

    // ---------------------------------------------------------
    // FIX: extract payload first to drop read-lock before match
    // ---------------------------------------------------------
    let payload = tree
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload {
        Payload::Symbol(ref s) => assert_eq!(s, "gpu_update"),
        _ => panic!("GPU delta did not update payload"),
    }
}
