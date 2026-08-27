use std::path::PathBuf;

use master_tree_core::{MasterTree, Payload};
use tree_storage::{TreeSerializer, TreeSerializerConfig, MmapTreeView, MmapConfig};

#[test]
fn test_mmap_view() {
    let tree = MasterTree::new(Payload::symbol("root"));
    let serializer = TreeSerializer::new(TreeSerializerConfig::default());

    let path = PathBuf::from("mmap_test.bin");
    serializer.save_to_file(&tree, &path).unwrap();

    let mmap = MmapTreeView::open(&path, MmapConfig::default()).unwrap();
    let loaded = mmap.as_master_tree().unwrap();

    assert_eq!(loaded.version(), tree.version());
}
