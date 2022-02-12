#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Error {
    InvalidToken(String),
    Incomplete,
    // Unterminated,
    Validation(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Incomplete => write!(f, "Incomplete query"),
            Self::Validation(msg) => write!(f, "Validation Error: {}", msg),
            Self::InvalidToken(msg) => write!(f, "Invalid Token: {}", msg),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
