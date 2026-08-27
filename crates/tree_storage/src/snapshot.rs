use std::fs::{create_dir_all};
use std::path::{PathBuf};

use common::error::{Error, Result};
use common::time::LogicalClock;
use master_tree_core::MasterTree;
use serde::{Serialize, Deserialize};

use crate::serialize::{TreeSerializer, TreeSerializerConfig};
use crate::layout::StorageLayout;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeSnapshot {
    pub path: PathBuf,
    pub version: master_tree_core::MasterVersion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotConfig {
    pub max_snapshots: usize,
}

impl Default for SnapshotConfig {
    fn default() -> Self {
        Self { max_snapshots: 128 }
    }
}

#[derive(Debug)]
pub struct SnapshotManager {
    pub layout: StorageLayout,
    pub serializer: TreeSerializer,
    pub config: SnapshotConfig,
    pub clock: LogicalClock,
    pub snapshots: Vec<TreeSnapshot>,
}

impl SnapshotManager {
    pub fn new(layout: StorageLayout, config: SnapshotConfig) -> Self {
        Self {
            layout,
            serializer: TreeSerializer::new(TreeSerializerConfig::default()),
            config,
            clock: LogicalClock::new(),
            snapshots: Vec::new(),
        }
    }

    pub fn snapshot(&mut self, tree: &MasterTree) -> Result<TreeSnapshot> {
        create_dir_all(&self.layout.paths.snapshots_dir)
            .map_err(|e| Error::io(&e.to_string()))?;

        let ts = self.clock.tick().0;
        let filename = format!("snapshot_v{}_t{}.bin", tree.version().0, ts);
        let path = self.layout.paths.snapshots_dir.join(filename);

        self.serializer.save_to_file(tree, &path)?;

        let snap = TreeSnapshot {
            path: path.clone(),
            version: tree.version(),
        };

        self.snapshots.push(snap.clone());
        self.prune_if_needed();

        Ok(snap)
    }

    pub fn load_snapshot(&self, snapshot: &TreeSnapshot) -> Result<MasterTree> {
        self.serializer.load_from_file(&snapshot.path)
    }

    fn prune_if_needed(&mut self) {
        if self.snapshots.len() > self.config.max_snapshots {
            let excess = self.snapshots.len() - self.config.max_snapshots;
            self.snapshots.drain(0..excess);
        }
    }
}
