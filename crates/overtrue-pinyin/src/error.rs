use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("delimiter must be one of: '_', '-', '', '.'")]
    InvalidDelimiter,
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn validate_permalink_delimiter(delimiter: &str) -> Result<()> {
    if matches!(delimiter, "_" | "-" | "." | "") {
        Ok(())
    } else {
        Err(Error::InvalidDelimiter)
    }
}
