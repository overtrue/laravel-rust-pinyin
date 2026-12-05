use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("delimiter must be one of: '_', '-', '', '.'")]
    InvalidDelimiter,
}

pub type Result<T> = std::result::Result<T, Error>;
