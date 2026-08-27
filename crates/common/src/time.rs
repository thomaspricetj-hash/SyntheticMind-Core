use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LogicalTime(pub u64);

#[derive(Debug)]
pub struct LogicalClock {
    counter: AtomicU64,
}

impl LogicalClock {
    pub fn new() -> Self {
        Self {
            counter: AtomicU64::new(0),
        }
    }

    pub fn tick(&self) -> LogicalTime {
        LogicalTime(self.counter.fetch_add(1, Ordering::Relaxed))
    }

    pub fn now(&self) -> LogicalTime {
        LogicalTime(self.counter.load(Ordering::Relaxed))
    }
}
