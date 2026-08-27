use crate::{Delta, DeltaChunk, DeltaChunker, DeltaGroup};
use crate::DeltaGrouper;

/// Chunker that groups deltas by semantic group and time‑locality.
pub struct SemanticChunker<G: DeltaGrouper + Send + Sync> {
    pub grouper: G,
    pub max_chunk_size: usize,
}

impl<G: DeltaGrouper + Send + Sync> SemanticChunker<G> {
    pub fn new(grouper: G) -> Self {
        Self {
            grouper,
            max_chunk_size: 16,
        }
    }
}

impl<G: DeltaGrouper + Send + Sync> DeltaChunker for SemanticChunker<G> {
    fn chunk(&self, deltas: &[Delta]) -> Vec<DeltaChunk> {
        if deltas.is_empty() {
            return Vec::new();
        }

        let mut chunks = Vec::new();
        let mut current: Vec<Delta> = Vec::new();
        let mut current_group: Option<DeltaGroup> = None;
        let mut current_mag: f32 = 0.0;

        for d in deltas {
            let g = self.grouper.group(d);

            match current_group {
                None => {
                    current_group = Some(g);
                    current_mag = d.magnitude;
                    current.push(d.clone());
                }
                Some(cg) => {
                    let same_group = cg == g;
                    let under_limit = current.len() < self.max_chunk_size;

                    if same_group && under_limit {
                        current_mag += d.magnitude;
                        current.push(d.clone());
                    } else {
                        chunks.push(DeltaChunk {
                            deltas: current,
                            group: cg,
                            magnitude: current_mag,
                        });

                        current = vec![d.clone()];
                        current_group = Some(g);
                        current_mag = d.magnitude;
                    }
                }
            }
        }

        if let Some(g) = current_group {
            chunks.push(DeltaChunk {
                deltas: current,
                group: g,
                magnitude: current_mag,
            });
        }

        chunks
    }
}
