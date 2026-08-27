use std::sync::Arc;

use master_tree_core::{MasterTree, NodeId, Payload};
use syntheticmind_adapter::{
    AdapterConfig, SemanticRouter, AgentDeltaBuilder,
    KvWebbBridge, KvWebbConfig,
};
use branch_manager::{BranchManager, BranchManagerConfig};
use collapse_engine::{CollapseEngine, CollapseEngineConfig, DefaultCollapseStrategy};
use delta_engine::{Delta, DeltaOp};
use common::time::LogicalClock;

#[test]
fn full_integration_test() {
    let clock = LogicalClock::new();

    // ---------------------------------------------------------
    // 1. Build MasterTree
    // ---------------------------------------------------------
    let mut master = MasterTree::new(Payload::empty_latent(4));
    master.add_node(
        NodeId(2),
        Some(NodeId::root()),
        Payload::Latent(vec![1.0, 0.0, 0.0, 0.0]),
    );
    master.add_node(
        NodeId(3),
        Some(NodeId::root()),
        Payload::symbol("kv_target"),
    );

    let master = Arc::new(parking_lot::RwLock::new(master));

    // ---------------------------------------------------------
    // 2. Semantic routing
    // ---------------------------------------------------------
    let adapter_cfg = AdapterConfig {
        latent_dim: 4,
        semantic_threshold: 0.1,
        kv_webb_enabled: true,
    };

    let router = Arc::new(SemanticRouter::new(master.clone(), adapter_cfg.clone()));
    let decision = router.route_latent(&[1.0, 0.0, 0.0, 0.0]).unwrap();
    assert_eq!(decision.target_node, NodeId(2));

    // ---------------------------------------------------------
    // 3. Agent delta generation
    // ---------------------------------------------------------
    let delta_builder = AgentDeltaBuilder::new(adapter_cfg.clone(), router.clone());
    let delta = delta_builder
        .build_update_payload(NodeId(2), vec![0.5, 0.5, 0.0, 0.0], 99)
        .unwrap();

    // ---------------------------------------------------------
    // 4. Branch manager + apply delta
    // ---------------------------------------------------------
    let manager = Arc::new(parking_lot::RwLock::new(
        BranchManager::new(master.clone(), BranchManagerConfig::default()),
    ));

    let branch_id = manager.write().spawn_branch_from_master();
    manager
        .write()
        .apply_delta_to_branch(branch_id, delta)
        .unwrap();

    assert_eq!(
        manager.read().get_branch(branch_id).unwrap().total_deltas(),
        1
    );

    // ---------------------------------------------------------
    // 5. Collapse engine
    // ---------------------------------------------------------
    manager
        .write()
        .get_branch_mut(branch_id)
        .unwrap()
        .metadata
        .mark_collapsing();

    let strategy = DefaultCollapseStrategy::new(0, 1.0, 0);
    let mut collapse_engine = CollapseEngine::new(
        master.clone(),
        manager.clone(),
        strategy,
        CollapseEngineConfig::default(),
    );

    collapse_engine.run_cycle().unwrap();

    let payload_after_collapse = master
        .read()
        .nodes
        .get(&NodeId(2))
        .unwrap()
        .payload
        .clone();

    match payload_after_collapse {
        Payload::Latent(ref v) => {
            assert_eq!(v, &vec![0.5, 0.5, 0.0, 0.0]);
        }
        _ => panic!("Expected latent payload after collapse"),
    }

    // ---------------------------------------------------------
    // 6. KV-Webb bridge
    // ---------------------------------------------------------
    let kv_bridge = KvWebbBridge::new(
        KvWebbConfig::default(),
        adapter_cfg.clone(),
        master.clone(),
    );

    kv_bridge.attach_kv_slice(NodeId(3), 200).unwrap();

    let kv_payload = master
        .read()
        .nodes
        .get(&NodeId(3))
        .unwrap()
        .payload
        .clone();

    match kv_payload {
        Payload::KvSlice { start, len } => {
            assert_eq!(start, 200);
            assert_eq!(len, KvWebbConfig::default().default_slice_len);
        }
        _ => panic!("KV-Webb payload missing"),
    }

    // ---------------------------------------------------------
    // 7. Final consistency check (adapter-side)
    // ---------------------------------------------------------
    assert!(master.read().nodes.contains_key(&NodeId(2)));
    assert!(master.read().nodes.contains_key(&NodeId(3)));
}

