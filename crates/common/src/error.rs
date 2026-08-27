use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, ThisError, Serialize, Deserialize)]
pub enum Error {
    #[error("not found: {0}")]
    NotFound(String),

    #[error("invalid state: {0}")]
    InvalidState(String),

    #[error("io error: {0}")]
    Io(String),

    #[error("other error: {0}")]
    Other(String),
}

impl Error {
    pub fn not_found(entity: &str) -> Self {
        Error::NotFound(entity.to_string())
    }

    pub fn invalid_state(msg: &str) -> Self {
        Error::InvalidState(msg.to_string())
    }

    pub fn io(msg: &str) -> Self {
        Error::Io(msg.to_string())
    }

    pub fn other(msg: &str) -> Self {
        Error::Other(msg.to_string())
    }
}
