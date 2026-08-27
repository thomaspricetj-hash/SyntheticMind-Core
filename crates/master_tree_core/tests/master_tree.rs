use master_tree_core::{MasterTree, NodeId, Payload};

#[test]
fn test_master_tree_basic() {
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.bump_version();

    master.add_node(NodeId(2), Some(NodeId::root()), Payload::symbol("child"));
    master.bump_version();

    assert!(master.nodes.contains_key(&NodeId(2)));
    assert!(master.version().0 >= 2);
}
