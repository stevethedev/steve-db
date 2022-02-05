#[derive(PartialEq, Debug)]
pub enum Error {
    OutOfBounds,
    InvalidData,
    Conversion,
}

impl ToString for Error {
    fn to_string(&self) -> String {
        String::from(match self {
            Self::OutOfBounds => "Buffer index was out-of-bounds",
            Self::InvalidData => "Buffer contained invalid data",
            Self::Conversion => "A data-conversion error occurred",
        })
    }
}
