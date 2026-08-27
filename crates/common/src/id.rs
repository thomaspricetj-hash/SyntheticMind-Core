use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct Id64(pub u64);

#[derive(Debug)]
pub struct Id64Generator {
    counter: AtomicU64,
}

impl Id64Generator {
    pub fn new() -> Self {
        Self {
            counter: AtomicU64::new(1),
        }
    }

    pub fn next(&self) -> Id64 {
        Id64(self.counter.fetch_add(1, Ordering::Relaxed))
    }
}
