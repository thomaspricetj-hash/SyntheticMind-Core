pub mod branch;
pub mod detector;
pub mod manager;
pub mod scoring;

pub use branch::{BranchId, BranchState, BranchTree, BranchMetadata};
pub use detector::{BranchDetector, BranchDecision};
pub use manager::{BranchManager, BranchManagerConfig};
pub use scoring::{BranchScore, BranchScorer};
