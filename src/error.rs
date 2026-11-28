use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClipwakeError {
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, ClipwakeError>;
