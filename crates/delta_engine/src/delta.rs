use common::time::LogicalTime;
use serde::{Deserialize, Serialize};

use crate::ops::DeltaOp;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delta {
    pub id: u64,
    pub ops: Vec<DeltaOp>,
    pub magnitude: f32,
    pub timestamp: LogicalTime,
}

impl Delta {
    pub fn new(id: u64, ops: Vec<DeltaOp>, magnitude: f32, timestamp: LogicalTime) -> Self {
        Self {
            id,
            ops,
            magnitude,
            timestamp,
        }
    }

    pub fn empty(id: u64, timestamp: LogicalTime) -> Self {
        Self {
            id,
            ops: Vec::new(),
            magnitude: 0.0,
            timestamp,
        }
    }

    pub fn add_op(&mut self, op: DeltaOp) {
        self.ops.push(op);
    }
}
