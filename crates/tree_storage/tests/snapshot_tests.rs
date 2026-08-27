use std::path::PathBuf;

use master_tree_core::{MasterTree, Payload};
use tree_storage::{SnapshotManager, SnapshotConfig, StorageLayout};

#[test]
fn test_snapshot_save_load() {
    let mut tree = MasterTree::new(Payload::symbol("root"));
    tree.bump_version();

    let layout = StorageLayout::new(PathBuf::from("test_snapshots"));
    let mut manager = SnapshotManager::new(layout, SnapshotConfig { max_snapshots: 3 });

    let snap = manager.snapshot(&tree).unwrap();
    let loaded = manager.load_snapshot(&snap).unwrap();

    assert_eq!(loaded.version(), tree.version());
}
