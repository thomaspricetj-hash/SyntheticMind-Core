use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use branch_manager::{BranchManager, BranchManagerConfig};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

fn main() {
    let clock = LogicalClock::new();

    // Master tree
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let master = Arc::new(parking_lot::RwLock::new(master));

    // Branch manager
    let mut manager = BranchManager::new(master.clone(), BranchManagerConfig::default());

    // Spawn initial branch
    let branch_id = manager.spawn_branch_from_master();

    // Build delta
    let delta = Delta {
        id: 1,
        ops: vec![
            DeltaOp::UpdatePayload {
                node: NodeId(2),
                new_payload: Payload::symbol("branch_update"),
            }
        ],
        magnitude: 5.0,
        timestamp: clock.tick(),
    };

    // Apply delta to branch
    manager.apply_delta_to_branch(branch_id, delta).unwrap();

    // Print branch info
    let branch = manager.get_branch(branch_id).unwrap();
    println!("Branch magnitude: {}", branch.total_magnitude());
    println!("Branch deltas: {}", branch.total_deltas());
}
