#[derive(PartialEq, Debug)]
pub enum Error {
    OutOfBounds,
    InvalidData,
    ConversionError,
}
