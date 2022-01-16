use super::{Result, TableManager};
use crate::storage::types::{DatabaseManager, StorageManager};
use std::borrow::BorrowMut;
use std::collections::HashMap;
use std::rc::Rc;
use std::slice::Iter;
use std::sync::{Arc, RwLock};

#[derive(Default)]
pub struct MemoryManager {
    storage: HashMap<String, Vec<u8>>,
}

impl StorageManager for MemoryManager {}

impl DatabaseManager for MemoryManager {
    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()> {
        *self
            .storage
            .entry(format!("db::{}", database))
            .or_insert(vec![]) = buffer;
        Ok(())
    }

    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>> {
        self.storage
            .get(&format!("db::{}", database))
            .ok_or(super::Error::ReadError)
            .map(|x| x.to_vec())
    }

    fn list_database_names(&mut self) -> Result<Vec<String>> {
        Ok(self
            .storage
            .iter()
            .filter_map(|(name, _)| {
                if name.starts_with("db::") {
                    Some(name.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>())
    }
}

impl TableManager for MemoryManager {
    fn write_table_md(&mut self, table: &str, buffer: Vec<u8>) -> Result<()> {
        *self
            .storage
            .entry(format!("table::{}", table))
            .or_insert(vec![]) = buffer;
        Ok(())
    }

    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>> {
        self.storage
            .get(&format!("table::{}", table))
            .ok_or(super::Error::ReadError)
            .map(|x| x.to_vec())
    }

    fn list_table_names(&mut self) -> Result<Vec<String>> {
        Ok(self
            .storage
            .iter()
            .filter_map(|(name, _)| {
                if name.starts_with("table::") {
                    Some(name.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, Field as FieldMetadata, Table as TableMetadata};
    use crate::serdes::Serializable;
    use crate::storage::Error;

    #[test]
    fn test_storage_read_error() {
        let mut mgr = MemoryManager::default();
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
            vec![],
        );
        let mut mgr = MemoryManager::default();
        let result = mgr.write_table_md(table_md.name(), table_md.serialize());

        assert_eq!(result, Ok(()));
        assert_eq!(mgr.read_table_md("table_a"), Ok(table_md.serialize()));
    }
}
