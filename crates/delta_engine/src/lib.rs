//! Delta Engine Core
//!
//! This module now includes extension points for:
//! - Chunking (semantic compression of deltas)
//! - Grouping (categorization of delta types)
//! - Clustering (similarity detection for collapse routing)
//!
//! These hooks do not change existing behavior — they enable
//! higher‑level engines (BranchManager, CollapseEngine) to use
//! richer delta metadata without modifying core delta ops.

pub mod delta;
pub mod ops;
pub mod magnitude;
pub mod router;

// NEW: real modules
pub mod clusterer;
pub mod grouper;
pub mod chunker;

// === Core Exports ===
pub use delta::Delta;
pub use ops::DeltaOp;
pub use magnitude::DeltaMagnitudeEstimator;
pub use router::DeltaRouter;

// Export real engines
pub use clusterer::SemanticClusterer;
pub use grouper::SemanticGrouper;
pub use chunker::SemanticChunker;

// === New: Chunking / Grouping / Clustering Extension Points ===

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeltaGroup {
    Semantic,
    Structural,
    KvSlice,
    Latent,
    Custom,
}

#[derive(Debug, Clone)]
pub struct DeltaChunk {
    pub deltas: Vec<Delta>,
    pub group: DeltaGroup,
    pub magnitude: f32,
}

pub trait DeltaChunker {
    fn chunk(&self, deltas: &[Delta]) -> Vec<DeltaChunk>;
}

pub trait DeltaGrouper {
    fn group(&self, delta: &Delta) -> DeltaGroup;
}

pub trait DeltaClusterer {
    fn similarity(&self, a: &[Delta], b: &[Delta]) -> f32;
}

// Default no‑ops

pub struct NoopChunker;
impl DeltaChunker for NoopChunker {
    fn chunk(&self, deltas: &[Delta]) -> Vec<DeltaChunk> {
        deltas
            .iter()
            .map(|d| DeltaChunk {
                deltas: vec![d.clone()],
                group: DeltaGroup::Custom,
                magnitude: d.magnitude,
            })
            .collect()
    }
}

pub struct NoopGrouper;
impl DeltaGrouper for NoopGrouper {
    fn group(&self, _delta: &Delta) -> DeltaGroup {
        DeltaGroup::Custom
    }
}

pub struct NoopClusterer;
impl DeltaClusterer for NoopClusterer {
    fn similarity(&self, _a: &[Delta], _b: &[Delta]) -> f32 {
        0.0
    }
}

