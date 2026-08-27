use std::fs::File;
use std::path::Path;

use common::error::{Error, Result};
use memmap2::Mmap;
use serde::{Deserialize, Serialize};

use master_tree_core::MasterTree;
use bincode::{DefaultOptions, Options};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MmapConfig {
    pub read_only: bool,
}

impl Default for MmapConfig {
    fn default() -> Self {
        Self { read_only: true }
    }
}

#[derive(Debug)]
pub struct MmapTreeView {
    pub mmap: Mmap,
}

impl MmapTreeView {
    pub fn open<P: AsRef<Path>>(path: P, _config: MmapConfig) -> Result<Self> {
        let file = File::open(path).map_err(|e| Error::io(&e.to_string()))?;
        let mmap = unsafe { Mmap::map(&file).map_err(|e| Error::io(&e.to_string()))? };
        Ok(Self { mmap })
    }

    pub fn as_master_tree(&self) -> Result<MasterTree> {
        let options = DefaultOptions::new()
            .with_fixint_encoding()
            .allow_trailing_bytes();

        options
            .deserialize(&self.mmap[..])
            .map_err(|e| Error::io(&e.to_string()))
    }
}
