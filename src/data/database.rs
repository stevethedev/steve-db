use crate::data::timestamp::parse_timestamp;
use crate::data::{
    get_timestamp, DataType, DataValue, Field, Identifier, PrimaryKey, QueryField, Record,
};
use crate::serdes::{create_buffer, BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Debug, PartialEq)]
pub struct Database {
    name: String,
    owner: Option<String>,
    created_at: u64,
    updated_at: u64,
}

impl Database {
    pub fn create(name: String, owner: Option<String>) -> Self {
        let created_at = get_timestamp();
        let updated_at = get_timestamp();
        Self {
            name,
            owner,
            created_at,
            updated_at,
        }
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl Database {
    pub fn get_pseudo_table(&self) -> (Vec<QueryField>, Vec<(Option<PrimaryKey>, Record)>) {
        let fields = vec![
            QueryField::new(Identifier::Simple("Field".to_string()), DataType::Char(250)),
            QueryField::new(Identifier::Simple("Value".to_string()), DataType::Char(250)),
        ];

        let records = vec![
            (
                None,
                vec![
                    DataValue::String("Name".to_string()),
                    DataValue::String(self.name().to_string()),
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Created".to_string()),
                    DataValue::String(format!("{:?}", parse_timestamp(self.created_at))),
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Updated".to_string()),
                    DataValue::String(format!("{:?}", parse_timestamp(self.updated_at))),
                ],
            ),
        ];

        (fields, records)
    }
}

impl Serializable for Database {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.owner.serialize_len()
            + self.created_at.serialize_len()
            + self.updated_at.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = create_buffer(self.serialize_len());
        self.serialize_into(&mut buffer)
            .expect("Buffer is exactly the right size");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.name)?
            .put(&self.owner)?
            .put(&self.created_at)?
            .put(&self.updated_at)?
            .cursor())
    }
}

impl Deserializable for Database {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            name: reader.read()?,
            owner: reader.read()?,
            created_at: reader.read()?,
            updated_at: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.owner)?
            .read_into(&mut self.created_at)?
            .read_into(&mut self.updated_at)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization() {
        let database = Database::create("test_db".to_string(), Some("some_guy".to_string()));

        let serialized = database.serialize();
        let deserialized = Database::deserialize(&serialized);

        assert_eq!(deserialized, Ok(database));
    }
}
