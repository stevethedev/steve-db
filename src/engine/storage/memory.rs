use super::{Result, TableManager};
use std::collections::HashMap;

#[derive(Default)]
pub struct MemoryTableManager {
    storage: HashMap<String, Vec<u8>>,
}

impl TableManager for MemoryTableManager {
    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>> {
        self.storage
            .get(table)
            .ok_or(super::Error::ReadError)
            .map(|x| x.to_vec())
    }

    fn write_table_md(&mut self, table: &str, buffer: Vec<u8>) -> Result<()> {
        *self.storage.entry(table.to_string()).or_insert(vec![]) = buffer;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataType;
    use crate::engine::field::Metadata as FieldMetadata;
    use crate::engine::storage::Error;
    use crate::engine::table::Metadata as TableMetadata;
    use crate::serdes::Serializable;

    #[test]
    fn test_storage_read_error() {
        let mut mgr = MemoryTableManager::default();
        assert_eq!(mgr.read_table_md("table_a"), Err(Error::ReadError));
    }

    #[test]
    fn test_write_operations() {
        let table_md = TableMetadata::create(
            String::from("table_a"),
            vec![
                FieldMetadata::create(String::from("field_a"), DataType::Integer),
                FieldMetadata::create(String::from("field_b"), DataType::Integer),
            ],
        );
        let mut mgr = MemoryTableManager::default();
        let result = mgr.write_table_md(table_md.name(), table_md.serialize());

        assert_eq!(result, Ok(()));
        assert_eq!(mgr.read_table_md("table_a"), Ok(table_md.serialize()));
    }
}
