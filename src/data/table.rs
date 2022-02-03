use crate::data::Field;
use crate::data::{get_timestamp, DataType, DataValue, PrimaryKey, Record};
use crate::serdes::{self, BufBuilder, BufReader, Error};

/// Table metadata tells the application how to interact with the table it is associated with.
#[derive(Debug, PartialEq)]
pub struct Table {
    name: String,
    created_at: u64,
    updated_at: u64,
    /// References the index of the field in the `fields` vector.
    primary_key: Vec<u64>,
    fields: Vec<Field>,
}

impl Table {
    pub fn create(name: String, fields: Vec<Field>, primary_key: Vec<u64>) -> Self {
        let now = get_timestamp();
        Self {
            name,
            created_at: now,
            updated_at: now,
            primary_key,
            fields,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn fields(&self) -> &[Field] {
        self.fields.as_slice()
    }

    pub fn fields_mut(&mut self) -> &mut Vec<Field> {
        &mut self.fields
    }

    pub fn primary_key(&self) -> &[u64] {
        self.primary_key.as_slice()
    }

    pub fn primary_key_mut(&mut self) -> &mut Vec<u64> {
        &mut self.primary_key
    }

    pub fn is_primary_key_column(&self, colname: &str) -> bool {
        let fields = self.fields();
        self.primary_key.iter().any(
            |index| matches!(fields.get((*index) as usize), Some(field) if field.name() == colname),
        )
    }

    pub fn primary_key_columns(&self) -> Vec<&Field> {
        self.fields()
            .iter()
            .filter(|field| self.is_primary_key_column(field.name()))
            .collect()
    }
}

impl Table {
    pub fn get_pseudo_table(&self) -> (Vec<Field>, Vec<(Option<PrimaryKey>, Record)>) {
        let fields = vec![
            Field::create("Type".to_string(), DataType::Char(250)),
            Field::create("Field".to_string(), DataType::Char(250)),
            Field::create("Value".to_string(), DataType::Char(250)),
        ];

        let mut records = vec![
            (
                None,
                vec![
                    DataValue::String("Metadata".to_string()),
                    DataValue::String("Created".to_string()),
                    DataValue::Null,
                ],
            ),
            (
                None,
                vec![
                    DataValue::String("Metadata".to_string()),
                    DataValue::String("Updated".to_string()),
                    DataValue::Null,
                ],
            ),
        ];

        let mut pkey_vec = self
            .primary_key_columns()
            .iter()
            .map(|field| {
                (
                    None,
                    vec![
                        DataValue::String("Metadata".to_string()),
                        DataValue::String("Primary Key".to_string()),
                        DataValue::String(field.name().to_string()),
                    ],
                )
            })
            .collect();

        records.append(&mut pkey_vec);

        let mut field_records = self
            .fields()
            .iter()
            .map(|field| {
                (
                    None,
                    vec![
                        DataValue::String("Field".to_string()),
                        DataValue::String(field.name().to_string()),
                        DataValue::String(format!("{}", field.data_type())),
                    ],
                )
            })
            .collect();

        records.append(&mut field_records);

        (fields, records)
    }
}

impl serdes::Serializable for Table {
    fn serialize_len(&self) -> usize {
        self.name.serialize_len()
            + self.created_at.serialize_len()
            + self.updated_at.serialize_len()
            + self.primary_key.serialize_len()
            + self.fields.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = serdes::create_buffer(self.serialize_len());
        (0..buffer.len()).for_each(|i| buffer[i] = i as u8);
        self.serialize_into(&mut buffer).unwrap();
        buffer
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
            .put(&self.primary_key)?
            .put(&self.fields)?;

        Ok(builder.cursor())
    }
}

impl serdes::Deserializable for Table {
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        let mut reader = BufReader::using(buffer);

        Ok(Self {
            name: reader.read()?,
            created_at: reader.read()?,
            updated_at: reader.read()?,
            primary_key: reader.read()?,
            fields: reader.read()?,
        })
    }

    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer)
            .read_into(&mut self.name)?
            .read_into(&mut self.created_at)?
            .read_into(&mut self.updated_at)?
            .read_into(&mut self.primary_key)?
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
        let md = Table {
            name: String::from("Test table name"),
            created_at: 0xDEADBEEF,
            updated_at: 0xDEADBEEF00000000,
            primary_key: vec![0],
            fields: vec![
                Field::create(String::from("fieldname"), DataType::Integer),
                Field::create(String::from("blahblah"), DataType::Char(300)),
            ],
        };

        let serialized = md.serialize();
        let deserialized = Table::deserialize(&serialized);

        assert_eq!(deserialized, Ok(md));
    }
}
