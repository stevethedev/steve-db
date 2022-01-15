use crate::data::get_timestamp;
use crate::engine::field::Metadata as FieldMetadata;
use crate::serdes::{self, BufBuilder, BufReader, Error};

/// Table metadata tells the application how to interact with the table it is associated with.
#[derive(Debug, PartialEq)]
pub struct Metadata {
    name: String,
    created_at: u64,
    updated_at: u64,
    fields: Vec<FieldMetadata>,
}

impl Metadata {
    pub fn create(name: String, fields: Vec<FieldMetadata>) -> Self {
        let now = get_timestamp();
        Self {
            name,
            created_at: now,
            updated_at: now,
            fields,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl serdes::Serializable for Metadata {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.created_at.serialize_len()
            + self.updated_at.serialize_len()
            + self.fields.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = serdes::create_buffer(self.serialize_len());
        (0..buffer.len()).for_each(|i| buffer[i] = i as u8);
        self.serialize_into(&mut buffer).unwrap();
        return buffer;
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, serdes::Error> {
        let buffer_len = self.serialize_len();

        if target.len() != buffer_len {
            return Err(serdes::Error::OutOfBounds);
        }

        let mut builder = BufBuilder::using(target);
        builder
            .put(&self.name)?
            .put(&self.created_at)?
            .put(&self.updated_at)?
            .put(&self.fields)?;

        Ok(builder.cursor())
    }
}

impl serdes::Deserializable for Metadata {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);

        Ok(Self {
            name: reader.read()?,
            created_at: reader.read()?,
            updated_at: reader.read()?,
            fields: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.created_at)?
            .read_into(&mut self.updated_at)?
            .read_into(&mut self.fields)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataType;
    use crate::serdes::{Deserializable, Serializable};

    #[test]
    fn test_serdes() {
        let mut field_a = FieldMetadata::create(String::from("fieldname"), DataType::Integer);
        field_a.set_is_primary_key(true);

        let field_b = FieldMetadata::create(String::from("blahblah"), DataType::Char(300));

        let md = Metadata {
            name: String::from("Test table name"),
            created_at: 0xDEADBEEF,
            updated_at: 0xDEADBEEF00000000,
            fields: vec![field_a, field_b],
        };

        let serialized = md.serialize();
        let deserialized = Metadata::deserialize(&serialized);

        assert_eq!(deserialized, Ok(md));
    }
}
