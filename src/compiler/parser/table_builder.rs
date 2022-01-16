use crate::data::{DataType, Field, Table};

#[derive(Debug, PartialEq)]
pub enum BuilderError {
    Name,
    Fields,
    PrimaryKey,
}

pub struct Builder {
    name: String,
    fields: Vec<Field>,
    primary_key: Vec<String>,
}

impl Builder {
    pub fn start(name: String) -> Self {
        Self {
            name,
            fields: vec![],
            primary_key: vec![],
        }
    }

    pub fn named(&mut self, name: String) -> &mut Self {
        self.name = name;
        self
    }

    pub fn with_field(&mut self, name: String, data_type: DataType) -> &mut Self {
        self.fields.push(Field::create(name, data_type));
        self
    }

    pub fn with_primary_key(&mut self, names: Vec<String>) -> &mut Self {
        self.primary_key = names;
        self
    }

    pub fn build(self) -> Result<Table, BuilderError> {
        let name = self.name;
        let fields = self.fields;

        let primary_key = self
            .primary_key
            .iter()
            .map(|key_name| {
                fields.iter().enumerate().find_map(|(index, field)| {
                    if field.name() == key_name {
                        Some(index as u64)
                    } else {
                        None
                    }
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(BuilderError::PrimaryKey)?;

        Ok(Table::create(name, fields, primary_key))
    }
}
