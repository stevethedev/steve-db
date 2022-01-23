#[derive(Debug, PartialEq)]
pub enum Error {
    InvalidToken(String),
    Incomplete,
    // Unterminated,
    Validation(String),
}

pub type Result<T> = std::result::Result<T, Error>;
