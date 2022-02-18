#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Error {
    OutOfBounds,
    InvalidData,
    Conversion,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutOfBounds => write!(f, "Buffer index was out-of-bounds"),
            Self::InvalidData => write!(f, "Buffer contained invalid data"),
            Self::Conversion => write!(f, "A data-conversion error occurred"),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
