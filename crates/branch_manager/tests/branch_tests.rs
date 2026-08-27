use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use branch_manager::{BranchManager, BranchManagerConfig};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

#[test]
fn test_branch_spawn_and_delta() {
    let clock = LogicalClock::new();

    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let tree = Arc::new(parking_lot::RwLock::new(tree));
    let mut manager = BranchManager::new(tree.clone(), BranchManagerConfig::default());

    let branch_id = manager.spawn_branch_from_master();

    let delta = Delta {
        id: 1,
        ops: vec![DeltaOp::UpdatePayload {
            node: NodeId(2),
            new_payload: Payload::symbol("branch_update"),
        }],
        magnitude: 5.0,
        timestamp: clock.tick(),
    };

    manager.apply_delta_to_branch(branch_id, delta).unwrap();

    let branch = manager.get_branch(branch_id).unwrap();
    assert_eq!(branch.total_deltas(), 1);
    assert!(branch.total_magnitude() > 0.0);
}
