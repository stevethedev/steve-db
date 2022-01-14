use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DataType {
    Integer,
    Char(u64),
}

type SerializedDataType = (u8, u64);

impl DataType {
    fn get_data_type(&self) -> SerializedDataType {
        match self {
            DataType::Integer => (1, std::mem::size_of::<i64>() as u64),
            DataType::Char(width) => (2, *width),
        }
    }
}

impl Serializable for DataType {
    fn serialize_len(&self) -> usize {
        std::mem::size_of::<u8>() + std::mem::size_of::<u64>()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer).unwrap();
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        let (code, size) = self.get_data_type();
        Ok(BufBuilder::using(target).put(&code)?.put(&size)?.cursor())
    }
}

impl Deserializable for DataType {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        let (code, size): SerializedDataType = (reader.read()?, reader.read()?);

        const SIZE_64: u64 = std::mem::size_of::<i64>() as u64;

        match (code, size) {
            (1, SIZE_64) => Ok(Self::Integer),
            (2, s) => Ok(Self::Char(s)),
            _ => Err(Error::InvalidData),
        }
    }
}
