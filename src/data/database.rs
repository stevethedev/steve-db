use crate::data::timestamp::to_string;
use crate::data::{get_timestamp, DataType, DataValue, Identifier, PrimaryKey, QueryField, Record};
use crate::serdes::{BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Database {
    created_at: u64,
    updated_at: u64,
}

impl Database {
    pub fn create() -> Self {
        let created_at = get_timestamp();
        let updated_at = get_timestamp();
        Self {
            created_at,
            updated_at,
        }
    }
}

impl Database {
    pub fn get_pseudo_table(
        &self,
        name: String,
    ) -> (Vec<QueryField>, Vec<(Option<PrimaryKey>, Record)>) {
        let fields = vec![
            QueryField::new(Identifier::Simple("Field".to_string()), DataType::Char(250)),
            QueryField::new(Identifier::Simple("Value".to_string()), DataType::Char(250)),
        ];

        let records = vec![
            (
                None,
                vec![
                    DataValue::String("Name".to_string()),
                    DataValue::String(name),
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Created".to_string()),
                    DataValue::String(to_string(self.created_at)),
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Updated".to_string()),
                    DataValue::String(to_string(self.updated_at)),
                ],
            ),
        ];

        (fields, records)
    }
}

impl Serializable for Database {
    fn serialize_len(&self) -> usize {
        self.created_at.serialize_len() + self.updated_at.serialize_len()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target)
            .put(&self.created_at)?
            .put(&self.updated_at)?
            .cursor())
    }
}

impl Deserializable for Database {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            created_at: reader.read()?,
            updated_at: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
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
        let database = Database::create();

        let serialized = database.serialize();
        let deserialized = Database::deserialize(&serialized);

        assert_eq!(deserialized, Ok(database));
    }
}
