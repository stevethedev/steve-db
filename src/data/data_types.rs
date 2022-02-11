use crate::serdes::{BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Copy, Clone, Debug)]
pub enum DataType {
    Null,
    Integer,
    Char(u64),
}

impl std::fmt::Display for DataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataType::Null => write!(f, "NULL"),
            DataType::Integer => write!(f, "INTEGER"),
            DataType::Char(x) => write!(f, "CHAR({})", x),
        }
    }
}

impl PartialEq for DataType {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Null, _)
                | (_, Self::Null)
                | (Self::Integer, Self::Integer)
                | (Self::Char(_), Self::Char(_))
        )
    }
}

#[derive(Clone, Debug, PartialOrd)]
pub enum DataValue {
    Null,
    Integer(i64),
    String(String),
}

impl DataValue {
    pub const fn is_null(&self) -> bool {
        !matches!(self, Self::String(_) | Self::Integer(_))
    }
}

impl PartialEq for DataValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Integer(x), Self::Integer(y)) => x == y,
            (Self::String(x), Self::String(y)) => x == y,
            _ => false,
        }
    }
}

impl std::fmt::Display for DataValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataValue::Null => write!(f, "NULL"),
            DataValue::Integer(int) => write!(f, "{}", int),
            DataValue::String(str) => write!(f, "\"{}\"", str),
        }
    }
}

/// This is useful for getting a data-value.
impl From<DataValue> for DataType {
    fn from(value: DataValue) -> Self {
        match value {
            DataValue::Null => Self::Null,
            DataValue::Integer(_) => Self::Integer,
            DataValue::String(s) => Self::Char(s.len() as u64),
        }
    }
}

impl DataType {
    pub fn deserialize_value(&self, buffer: &[u8]) -> Result<DataValue, Error> {
        match self {
            DataType::Null => Ok(DataValue::Null),
            DataType::Integer => match BufReader::using(buffer).read::<Option<i64>>() {
                Ok(Some(value)) => Ok(DataValue::Integer(value)),
                Ok(None) => Ok(DataValue::Null),
                Err(err) => Err(err),
            },
            DataType::Char(_) => match BufReader::using(buffer).read() {
                Ok(Some(value)) => Ok(DataValue::String(value)),
                Ok(None) => Ok(DataValue::Null),
                Err(err) => Err(err),
            },
        }
    }

    pub fn serialize_value(&self, data_value: &DataValue) -> Result<Vec<u8>, Error> {
        Ok(match (self, data_value) {
            (DataType::Integer, DataValue::Integer(value)) => {
                let mut buffer = vec![0; Some(*value).serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            (DataType::Integer, DataValue::Null) => {
                let mut buffer = vec![0; None::<i64>.serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            (DataType::Char(_), DataValue::String(value)) => {
                // Zero-out a fixed-width slice and copy in the new values.
                // This uses "None" instead of "Some" to avoid over-sizing this array.
                let mut buffer = vec![0; Some(value.as_str()).serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            (DataType::Char(_), DataValue::Null) => {
                let mut buffer = vec![0; None::<String>.serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            (DataType::Null, _) => {
                let mut buffer = vec![0; None::<u8>.serialize_len()];
                self.serialize_value_into(&mut buffer, data_value)?;
                buffer
            }
            _ => return Err(Error::Conversion),
        })
    }

    /// Serializes values into the buffer.
    pub fn serialize_value_into(
        &self,
        buffer: &mut [u8],
        data_value: &DataValue,
    ) -> Result<(), Error> {
        match (self, data_value) {
            (DataType::Integer, DataValue::Integer(value)) => {
                BufBuilder::using(buffer).put(&Some(*value))?;
            }
            (DataType::Integer, DataValue::Null) => {
                BufBuilder::using(buffer).put(&None::<i64>)?;
            }
            (DataType::Char(width), DataValue::String(value)) => {
                // Prevent an overflow.
                if value.len() > *width as usize {
                    return Err(Error::InvalidData);
                }

                BufBuilder::using(buffer).put(&Some(value.as_str()))?;
            }
            (DataType::Char(_), DataValue::Null) => {
                BufBuilder::using(buffer).put(&None::<Vec<u8>>)?;
            }
            (_, DataValue::Null) => {
                BufBuilder::using(buffer).put(&false)?;
            }
            _ => return Err(Error::Conversion),
        }

        Ok(())
    }
}

type SerializedDataType = (u8, u64);

impl DataType {
    const fn get_data_type(&self) -> SerializedDataType {
        match self {
            DataType::Null => (0, 0),
            DataType::Integer => (1, std::mem::size_of::<i64>() as u64),
            DataType::Char(width) => (2, *width),
        }
    }

    pub fn convert(&self, from: DataValue) -> DataValue {
        match (self, &from) {
            (_, DataValue::Null) | (DataType::Null, _) => DataValue::Null,
            (DataType::Integer, DataValue::Integer(_))
            | (DataType::Char(_), DataValue::String(_)) => from,
            (DataType::Char(_), DataValue::Integer(int)) => DataValue::String(format!("{}", int)),
            (DataType::Integer, DataValue::String(str)) => str
                .parse()
                .map(DataValue::Integer)
                .unwrap_or(DataValue::Null),
        }
    }
}

impl Serializable for DataType {
    fn serialize_len(&self) -> usize {
        std::mem::size_of::<u8>() + std::mem::size_of::<u64>()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self.serialize_len()];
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
        const SIZE_64: u64 = std::mem::size_of::<i64>() as u64;

        let mut reader = BufReader::using(buffer);
        let (code, size): SerializedDataType = (reader.read()?, reader.read()?);

        match (code, size) {
            (1, SIZE_64) => Ok(Self::Integer),
            (2, s) => Ok(Self::Char(s)),
            _ => Err(Error::InvalidData),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_serdes() {
        let data_type = DataType::Char(50);
        let source = DataValue::String(String::from("foo"));

        let serialized = data_type
            .serialize_value(&source)
            .expect("Serialization failed");
        let deserialized = data_type
            .deserialize_value(&serialized)
            .expect("Deserialization failed");

        assert_eq!(deserialized, source);
    }

    #[test]
    fn test_null_string_serdes() {
        let data_type = DataType::Char(50);
        let source = DataValue::Null;

        let serialized = data_type
            .serialize_value(&source)
            .expect("Serialization failed");
        let deserialized = data_type
            .deserialize_value(&serialized)
            .expect("Deserialization failed");

        assert_eq!(deserialized, source);
    }

    #[test]
    fn test_integer_serdes() {
        let data_type = DataType::Integer;
        let source = DataValue::Integer(25);

        let serialized = data_type
            .serialize_value(&source)
            .expect("Serialization failed");
        let deserialized = data_type
            .deserialize_value(&serialized)
            .expect("Deserialization failed");

        assert_eq!(deserialized, source);
    }

    #[test]
    fn test_null_integer_serdes() {
        let data_type = DataType::Integer;
        let source = DataValue::Null;

        let serialized = data_type
            .serialize_value(&source)
            .expect("Serialization failed");
        let deserialized = data_type
            .deserialize_value(&serialized)
            .expect("Deserialization failed");

        assert_eq!(deserialized, source);
    }

    #[test]
    fn test_null_serdes() {
        let data_type = DataType::Null;
        let source = DataValue::Null;

        let serialized = data_type
            .serialize_value(&source)
            .expect("Serialization failed");
        let deserialized = data_type
            .deserialize_value(&serialized)
            .expect("Deserialization failed");

        assert_eq!(deserialized, source);
    }
}
