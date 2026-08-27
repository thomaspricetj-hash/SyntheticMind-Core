use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct MasterVersion(pub u64);

impl MasterVersion {
    pub fn initial() -> Self {
        MasterVersion(0)
    }

    pub fn next(self) -> Self {
        MasterVersion(self.0 + 1)
    }
}
