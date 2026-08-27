use std::fs::{File, create_dir_all};
use std::io::{BufReader, BufWriter};

use bincode::{DefaultOptions, Options};
use common::error::{Error, Result};
use master_tree_core::MasterTree;
use serde::{Serialize, Deserialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeSerializerConfig {
    pub compression: bool,
}

impl Default for TreeSerializerConfig {
    fn default() -> Self {
        Self { compression: false }
    }
}

#[derive(Debug)]
pub struct TreeSerializer {
    pub config: TreeSerializerConfig,
}

impl TreeSerializer {
    pub fn new(config: TreeSerializerConfig) -> Self {
        Self { config }
    }

    fn options(&self) -> impl Options {
        DefaultOptions::new()
            .with_fixint_encoding()
            .allow_trailing_bytes()
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, tree: &MasterTree, path: P) -> Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            create_dir_all(parent).map_err(|e| Error::io(&e.to_string()))?;
        }

        let file = File::create(path).map_err(|e| Error::io(&e.to_string()))?;
        let writer = BufWriter::new(file);

        self.options()
            .serialize_into(writer, tree)
            .map_err(|e| Error::io(&e.to_string()))
    }

    pub fn load_from_file<P: AsRef<Path>>(&self, path: P) -> Result<MasterTree> {
        let file = File::open(path).map_err(|e| Error::io(&e.to_string()))?;
        let reader = BufReader::new(file);

        self.options()
            .deserialize_from(reader)
            .map_err(|e| Error::io(&e.to_string()))
    }
}
