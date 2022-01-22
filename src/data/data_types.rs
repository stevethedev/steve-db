use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DataType {
    Integer,
    Char(u64),
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum DataValue {
    Integer(i64),
    String(String),
}

impl Into<DataValue> for DataType {
    fn into(self) -> DataValue {
        match self {
            Self::Integer => DataValue::Integer(0),
            Self::Char(len) => DataValue::String(String::with_capacity(len as usize)),
        }
    }
}

/// This is useful for getting a data-value.
impl Into<DataType> for DataValue {
    fn into(self) -> DataType {
        match self {
            Self::Integer(_) => DataType::Integer,
            Self::String(s) => DataType::Char(s.len() as u64),
        }
    }
}

impl DataType {
    pub fn deserialize_value(&self, buffer: &[u8]) -> Result<Option<DataValue>, Error> {
        match self {
            DataType::Integer => Ok(Some(DataValue::Integer(i64::deserialize(buffer)?))),
            DataType::Char(width) => {
                let slice = buffer.get(0..(*width as usize)).ok_or(Error::InvalidData)?;
                // Truncate the zeroes at the end of the string, since they're _almost certainly_ non-deliberate.
                let end = slice
                    .iter()
                    .enumerate()
                    .rfind(|(id, &c)| c != 0u8)
                    .map(|(id, _)| id)
                    .ok_or(Error::ConversionError)?;
                let bytes = slice[0..=end].to_vec();
                Ok(String::from_utf8(bytes).ok().map(|d| DataValue::String(d)))
            }
        }
    }

    pub fn serialize_value(&self, data_value: &DataValue) -> Result<Vec<u8>, Error> {
        Ok(match (self, data_value) {
            (DataType::Integer, DataValue::Integer(value)) => {
                let mut buffer = vec![0; value.serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            (DataType::Char(width), DataValue::String(_)) => {
                // Zero-out a fixed-width slice and copy in the new values.
                let mut buffer = vec![0; *width as usize];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            _ => return Err(Error::ConversionError),
        })
    }

    pub fn serialize_value_into(
        &self,
        buffer: &mut [u8],
        data_value: &DataValue,
    ) -> Result<(), Error> {
        match (self, data_value) {
            (DataType::Integer, DataValue::Integer(value)) => {
                value.serialize_into(buffer)?;
            }
            (DataType::Char(width), DataValue::String(value)) => {
                // Prevent an overflow.
                if value.len() > *width as usize {
                    return Err(Error::InvalidData);
                }
                // Zero-out a fixed-width slice and copy in the new values.
                let mut target = vec![0; *width as usize];
                value
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .for_each(|(index, byte)| target[index] = *byte);
                // Then copy the formatted string over.
                buffer
                    .get_mut(0..(*width as usize))
                    .ok_or(Error::OutOfBounds)?
                    .copy_from_slice(&target);
            }
            _ => return Err(Error::ConversionError),
        }

        Ok(())
    }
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
