use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use branch_manager::{BranchManager, BranchManagerConfig};
use collapse_engine::{CollapseEngine, CollapseEngineConfig, DefaultCollapseStrategy};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

fn main() {
    let clock = LogicalClock::new();

    // Master tree
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));

    let master = Arc::new(parking_lot::RwLock::new(master));

    // Branch manager
    let manager = Arc::new(parking_lot::RwLock::new(
        BranchManager::new(master.clone(), BranchManagerConfig::default())
    ));

    // Collapse engine
    let strategy = DefaultCollapseStrategy::new(0, 1.0, 0);
    let mut collapse_engine = CollapseEngine::new(
        master.clone(),
        manager.clone(),
        strategy,
        CollapseEngineConfig::default(),
    );

    // Spawn branch
    let branch_id = manager.write().spawn_branch_from_master();

    // Build delta
    let delta = Delta {
        id: 1,
        ops: vec![
            DeltaOp::UpdatePayload {
                node: NodeId(2),
                new_payload: Payload::symbol("collapsed_value"),
            }
        ],
        magnitude: 1.0,
        timestamp: clock.tick(),
    };

    // Apply delta
    manager.write().apply_delta_to_branch(branch_id, delta).unwrap();

    // Mark branch for collapse
    manager.write().get_branch_mut(branch_id).unwrap().metadata.mark_collapsing();

    // Run collapse cycle
    collapse_engine.run_cycle().unwrap();

    // Print master result
    let master_read = master.read();
    let updated = master_read.get_node(NodeId(2)).unwrap();
    println!("Master payload after collapse: {:?}", updated.payload);
}
