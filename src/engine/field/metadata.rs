use crate::data::DataType;
use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

/// Describes field metadata for the application.
#[derive(Debug, PartialEq)]
pub struct Metadata {
    name: String,
    is_primary_key: bool,
    data_type: DataType,
}

impl Metadata {
    pub fn create(name: String, data_type: DataType) -> Self {
        Self {
            name,
            data_type,
            is_primary_key: false,
        }
    }
}

impl Metadata {
    pub fn name(&self) -> &str {
        self.name.as_ref()
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn is_primary_key(&self) -> bool {
        self.is_primary_key
    }

    pub fn set_is_primary_key(&mut self, is_primary_key: bool) {
        self.is_primary_key = is_primary_key;
    }

    pub fn data_type(&self) -> DataType {
        self.data_type
    }

    pub fn set_data_type(&mut self, data_type: DataType) {
        self.data_type = data_type
    }
}

impl Serializable for Metadata {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.is_primary_key.serialize_len()
            + self.data_type.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer).unwrap();
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.name)?
            .put(&self.is_primary_key)?
            .put(&self.data_type)?
            .cursor())
    }
}

impl Deserializable for Metadata {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            is_primary_key: reader.read()?,
            data_type: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.is_primary_key)?
            .read_into(&mut self.data_type)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serdes() {
        let md = Metadata {
            name: String::from("Test field name"),
            is_primary_key: true,
            data_type: DataType::Integer,
        };

        let serialized = md.serialize();
        let deserialized = Metadata::deserialize(&serialized);

        assert_eq!(deserialized, Ok(md));
    }
}
