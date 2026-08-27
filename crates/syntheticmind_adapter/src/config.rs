use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterConfig {
    pub latent_dim: usize,
    pub semantic_threshold: f32,
    pub kv_webb_enabled: bool,
}

impl Default for AdapterConfig {
    fn default() -> Self {
        Self {
            latent_dim: 4,
            semantic_threshold: 0.1,
            kv_webb_enabled: true,
        }
    }
}
