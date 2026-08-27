use std::sync::Arc;
use std::path::PathBuf;

use master_tree_core::{MasterTree, Payload};
use tree_storage::{SnapshotManager, SnapshotConfig, StorageLayout};

fn main() {
    let mut master = MasterTree::new(Payload::symbol("root"));
    master.bump_version();

    let layout = StorageLayout::new(PathBuf::from("tree_data"));
    let mut manager = SnapshotManager::new(layout, SnapshotConfig { max_snapshots: 3 });

    // Create snapshots
    for i in 0..5 {
        master.bump_version();
        let snap = manager.snapshot(&master).unwrap();
        println!("Created snapshot: {:?}", snap.path);
    }

    // Load last snapshot
    let last = manager.snapshots.last().unwrap();
    let loaded = manager.load_snapshot(last).unwrap();

    println!("Loaded snapshot version: {:?}", loaded.version());
}
