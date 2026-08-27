use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use branch_manager::{BranchManager, BranchManagerConfig};
use collapse_engine::{CollapseEngine, CollapseEngineConfig, DefaultCollapseStrategy};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

#[test]
fn test_branch_collapse_into_master() {
    let clock = LogicalClock::new();

    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let tree = Arc::new(parking_lot::RwLock::new(tree));
    let manager = Arc::new(parking_lot::RwLock::new(
        BranchManager::new(tree.clone(), BranchManagerConfig::default())
    ));

    let strategy = DefaultCollapseStrategy::new(0, 1.0, 0);
    let mut collapse_engine = CollapseEngine::new(
        tree.clone(),
        manager.clone(),
        strategy,
        CollapseEngineConfig::default(),
    );

    let branch_id = manager.write().spawn_branch_from_master();

    let delta = Delta {
        id: 1,
        ops: vec![DeltaOp::UpdatePayload {
            node: NodeId(2),
            new_payload: Payload::symbol("collapsed_value"),
        }],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    manager.write().apply_delta_to_branch(branch_id, delta).unwrap();
    manager.write().get_branch_mut(branch_id).unwrap().metadata.mark_collapsing();

    collapse_engine.run_cycle().unwrap();

    // ---------------------------------------------------------
    // FIX: extract payload BEFORE matching to drop the read-lock
    // ---------------------------------------------------------
    let payload = tree
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload {
        Payload::Symbol(ref s) => assert_eq!(s, "collapsed_value"),
        _ => panic!("Expected collapsed_value payload"),
    }
}
