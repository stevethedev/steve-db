use crate::data::{DataType, Identifier};
use std::process::id;

#[derive(Clone, PartialEq, Debug)]
pub struct QueryField {
    identifier: Identifier,
    data_type: DataType,
    alias: Option<String>,
}

impl QueryField {
    pub fn new(identifier: Identifier, data_type: DataType) -> Self {
        Self {
            identifier,
            data_type,
            alias: None,
        }
    }

    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    pub fn set_identifier(&mut self, identifier: Identifier) {
        self.identifier = identifier;
    }

    pub fn data_type(&self) -> DataType {
        self.data_type
    }

    pub fn alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }

    pub fn set_alias(&mut self, alias: Option<String>) {
        self.set_alias(alias);
    }
}
