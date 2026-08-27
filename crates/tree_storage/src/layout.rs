use std::path::{PathBuf};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoragePaths {
    pub base_dir: PathBuf,
    pub snapshots_dir: PathBuf,
    pub current_tree_file: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageLayout {
    pub paths: StoragePaths,
}

impl StorageLayout {
    pub fn new(base_dir: PathBuf) -> Self {
        let snapshots_dir = base_dir.join("snapshots");
        let current_tree_file = base_dir.join("master_tree.bin");

        Self {
            paths: StoragePaths {
                base_dir,
                snapshots_dir,
                current_tree_file,
            },
        }
    }
}
