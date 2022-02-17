use crate::data::{DataType, Identifier};

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct QueryField {
    identifier: Identifier,
    data_type: DataType,
}

impl QueryField {
    pub const fn new(identifier: Identifier, data_type: DataType) -> Self {
        Self {
            identifier,
            data_type,
        }
    }

    pub const fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    pub fn set_identifier(&mut self, identifier: Identifier) {
        self.identifier = identifier;
    }

    pub const fn data_type(&self) -> DataType {
        self.data_type
    }

    pub fn set_data_type(&mut self, data_type: DataType) {
        self.data_type = data_type;
    }
}
