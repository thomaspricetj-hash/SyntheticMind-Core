use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use delta_engine::{DeltaRouter, DeltaRouterConfig, DeltaOp, Delta};
use common::time::LogicalClock;

fn main() {
    let clock = LogicalClock::new();

    // Build master tree
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let master = Arc::new(parking_lot::RwLock::new(master));

    // Build delta
    let delta = Delta {
        id: 1,
        ops: vec![
            DeltaOp::UpdatePayload {
                node: NodeId(2),
                new_payload: Payload::symbol("updated_child"),
            }
        ],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    // Apply delta
    let router = DeltaRouter::new(master.clone(), DeltaRouterConfig::default());
    router.apply_delta(&delta).unwrap();

    // Print result
    let master_read = master.read();
    let updated = master_read.get_node(NodeId(2)).unwrap();
    println!("Updated payload: {:?}", updated.payload);
}
