use crate::data::{DataType, Identifier};

#[derive(Clone, PartialEq, Debug)]
pub struct QueryField {
    identifier: Identifier,
    data_type: DataType,
}

impl QueryField {
    pub fn new(identifier: Identifier, data_type: DataType) -> Self {
        Self {
            identifier,
            data_type,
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
}
