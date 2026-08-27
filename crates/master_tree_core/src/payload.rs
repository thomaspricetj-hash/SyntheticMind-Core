use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Payload {
    KvSlice {
        start: usize,
        len: usize,
    },
    Latent(Vec<f32>),
    Symbol(String),
    Custom(u64),
}

impl Payload {
    pub fn empty_latent(dim: usize) -> Self {
        Payload::Latent(vec![0.0; dim])
    }

    pub fn symbol<S: Into<String>>(s: S) -> Self {
        Payload::Symbol(s.into())
    }
}
