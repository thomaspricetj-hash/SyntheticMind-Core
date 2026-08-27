use std::sync::Arc;
use std::path::PathBuf;

use master_tree_core::{MasterTree, Payload};
use tree_storage::{TreeSerializer, TreeSerializerConfig, MmapTreeView, MmapConfig};

fn main() {
    let master = MasterTree::new(Payload::symbol("root"));

    let serializer = TreeSerializer::new(TreeSerializerConfig::default());
    let path = PathBuf::from("master_tree.bin");

    serializer.save_to_file(&master, &path).unwrap();

    let mmap = MmapTreeView::open(&path, MmapConfig::default()).unwrap();
    let loaded = mmap.as_master_tree().unwrap();

    println!("Loaded version: {:?}", loaded.version());
}
