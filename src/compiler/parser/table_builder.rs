use crate::data::{DataType, Field, Table};

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum BuilderError {
    Fields(String),
    PrimaryKey(String),
}

pub struct Builder {
    fields: Vec<Field>,
    primary_key: Option<Vec<String>>,
}

impl Builder {
    pub const fn start() -> Self {
        Self {
            fields: vec![],
            primary_key: None,
        }
    }

    pub fn with_field(&mut self, name: String, data_type: DataType) -> &mut Self {
        self.fields.push(Field::create(name, data_type));
        self
    }

    pub fn with_primary_key(&mut self, names: Vec<String>) -> Option<&mut Self> {
        if self.primary_key.is_some() {
            return None;
        }
        self.primary_key = Some(names);
        Some(self)
    }

    pub fn build(self) -> Result<Table, BuilderError> {
        let fields = self.fields;

        for (i, i_field) in fields.iter().enumerate() {
            for j_field in fields.iter().skip(i + 1) {
                if i_field.name() == j_field.name() {
                    return Err(BuilderError::Fields(format!(
                        "Field name {} appears multiple times",
                        i_field.name()
                    )));
                }
            }
        }

        let primary_key = match self.primary_key {
            None => vec![],
            Some(pk) => pk
                .iter()
                .map(|key_name| {
                    fields
                        .iter()
                        .enumerate()
                        .find_map(|(index, field)| {
                            if field.name() == key_name {
                                Some(index as u64)
                            } else {
                                None
                            }
                        })
                        .ok_or_else(|| {
                            BuilderError::PrimaryKey(format!(
                                "Undefined field '{}' could not be used as a primary key",
                                key_name
                            ))
                        })
                })
                .collect::<Result<_, BuilderError>>()?,
        };

        Ok(Table::create(fields, primary_key))
    }
}
