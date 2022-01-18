use super::{Result, TableManager};
use crate::storage::types::{DatabaseManager, RecordManager, StorageManager};
use crate::storage::Error;
use std::borrow::BorrowMut;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::slice::Iter;
use std::sync::{Arc, RwLock};

#[derive(Default)]
pub struct MemoryManager {
    storage: HashMap<String, Vec<u8>>,
}

impl MemoryManager {
    fn open_pseudo_file(&self, filename: String) -> Result<Vec<u8>> {
        self.storage
            .get(&filename)
            .ok_or(Error::ReadError)
            .map(|data| data.to_vec())
    }

    fn open_pseudo_file_mut(&mut self, filename: String) -> &mut Vec<u8> {
        self.storage.entry(filename).or_insert(vec![])
    }
}

impl StorageManager for MemoryManager {}

impl DatabaseManager for MemoryManager {
    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()> {
        *self.open_pseudo_file_mut(format!("db::{}", database)) = buffer;
        Ok(())
    }

    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>> {
        self.open_pseudo_file(format!("db::{}", database))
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
        *self.open_pseudo_file_mut(format!("table::{}", table)) = buffer;
        Ok(())
    }

    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>> {
        self.open_pseudo_file(format!("table::{}", table))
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

impl RecordManager for MemoryManager {
    fn add_record(&mut self, table: &str, buffer: Vec<u8>) -> Result<()> {
        let file = self.open_pseudo_file_mut(format!("data::{}", table));
        let mut buffer = buffer;
        file.append(&mut buffer);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, Field as FieldMetadata, Table as TableMetadata};
    use crate::serdes::{Deserializable, Serializable};
    use crate::storage::worker::{start_workers, StorageRequest, StorageResponse};
    use crate::storage::Error;

    #[test]
    fn test_read_table_md_error() {
        let mut mgr = MemoryManager::default();
        assert_eq!(mgr.read_table_md("table_a"), Err(Error::ReadError));
    }

    #[test]
    fn test_write_table_md_operations() {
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
        assert_eq!(
            TableMetadata::deserialize(&mgr.read_table_md("table_a").unwrap()),
            Ok(table_md)
        );
    }

    #[test]
    fn worker_read_table_md_error() {
        let (stop, request) = start_workers(MemoryManager::default());
        let response = request(StorageRequest::ReadTableMetadata {
            table: "table_a".to_string(),
        })
        .recv()
        .expect("Should have received a response");

        stop().expect("Should have stopped");

        assert_eq!(response, Err(Error::ReadError));
    }

    #[test]
    fn test_worker_write_table_md_operations() {
        let (stop, request) = start_workers(MemoryManager::default());

        let table_md = TableMetadata::create(
            String::from("table_a"),
            vec![
                FieldMetadata::create(String::from("field_a"), DataType::Integer),
                FieldMetadata::create(String::from("field_b"), DataType::Integer),
            ],
            vec![],
        );

        let writing_response = request(StorageRequest::WriteTableMetadata {
            table: "table_a".to_string(),
            buffer: table_md.serialize(),
        })
        .recv()
        .expect("Should have received a response");

        let reading_response = request(StorageRequest::ReadTableMetadata {
            table: "table_a".to_string(),
        })
        .recv()
        .expect("Should have received the second response");

        let deserialize_response = request(StorageRequest::ReadTableMetadata {
            table: "table_a".to_string(),
        })
        .recv()
        .expect("Should have received the third response")
        .and_then(|x| match x {
            StorageResponse::Bytes(bytes) => Ok(TableMetadata::deserialize(&bytes)),
            _ => Err(Error::ReadError),
        });

        stop().expect("Should have stopped");

        assert_eq!(writing_response, Ok(StorageResponse::Empty));
        assert_eq!(
            reading_response,
            Ok(StorageResponse::Bytes(table_md.serialize()))
        );
        assert_eq!(deserialize_response, Ok(Ok(table_md)));
    }
}
