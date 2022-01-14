use crate::engine::serdes::{
    create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable,
};

/// Describes field metadata for the application.
#[derive(Debug, Default, PartialEq)]
pub struct Metadata {
    name: String,
    is_primary_key: bool,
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
}

impl Serializable for Metadata {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len() + self.is_primary_key.serialize_len()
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
            .cursor())
    }
}

impl Deserializable for Metadata {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            is_primary_key: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.is_primary_key)?;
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
        };

        let serialized = md.serialize();
        let deserialized = Metadata::deserialize(&serialized);

        assert_eq!(deserialized, Ok(md));
    }
}
