use crate::data::DataType;
use crate::serdes::{create_buffer, Serializable};

pub enum Field {
    Integer(Vec<u8>),
    Char(Vec<u8>),
}

impl From<DataType> for Field {
    fn from(value: DataType) -> Self {
        match value {
            DataType::Integer => Self::Integer(0i64.serialize()),
            DataType::Char(size) => Self::Char(create_buffer(size as usize)),
        }
    }
}
