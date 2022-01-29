use super::{Result, TableManager};
use crate::data::PrimaryKey;
use crate::index::{Index, SerialIndex};
use crate::serdes::{Deserializable, Serializable};
use crate::storage::types::{DatabaseManager, RecordManager, StorageManager};
use crate::storage::Error;
use std::collections::HashMap;

#[derive(Default)]
pub struct MemoryManager {
    storage: HashMap<String, Vec<u8>>,
}

impl MemoryManager {
    fn open_pseudo_file(&self, filename: String) -> Result<Vec<u8>> {
        self.storage
            .get(&filename)
            .ok_or(Error::Read)
            .map(|data| data.to_vec())
    }

    fn open_pseudo_file_mut(&mut self, filename: String) -> &mut Vec<u8> {
        self.storage.entry(filename).or_insert_with(Vec::new)
    }

    fn delete_pseudo_file(&mut self, filename: &str) -> Result<()> {
        self.storage.remove(filename);
        Ok(())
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

    // TODO: Databases should contain their tables.
    fn drop_database(&mut self, database: &str) -> Result<()> {
        unimplemented!()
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

    fn drop_table(&mut self, table: &str) -> Result<()> {
        self.delete_pseudo_file(&format!("index::{}", table))?;
        self.delete_pseudo_file(&format!("data::{}", table))?;
        self.delete_pseudo_file(&format!("table::{}", table))?;

        Ok(())
    }

    fn move_table(&mut self, table: &str, to: &str) -> Result<()> {
        if self.storage.contains_key(&format!("table::{}", to)) {
            return Err(Error::Write);
        }

        if let Some(metadata) = self.storage.remove(&format!("table::{}", table)) {
            self.storage.insert(format!("table::{}", to), metadata);
        }

        if let Some(index) = self.storage.remove(&format!("index::{}", table)) {
            self.storage.insert(format!("index::{}", to), index);
        }

        if let Some(data) = self.storage.remove(&format!("data::{}", table)) {
            self.storage.insert(format!("data::{}", to), data);
        }

        Ok(())
    }
}

type IndexKey = Vec<u8>;

impl MemoryManager {
    fn read_record_bytes(
        &self,
        table: &str,
        read_location: usize,
        read_len: usize,
    ) -> Result<Option<Vec<u8>>> {
        let file = self.open_pseudo_file(format!("data::{}", table))?;

        match file.get(read_location..read_location + read_len) {
            Some(value) => Ok(Some(value.to_vec())),
            None => Err(Error::Read),
        }
    }
}

impl RecordManager for MemoryManager {
    type IndexManager = SerialIndex<IndexKey, (usize, usize)>;

    fn get_index_mgr(&mut self, table: &str) -> Self::IndexManager {
        let index_file = self.open_pseudo_file_mut(format!("index::{}", table));
        SerialIndex::deserialize(index_file).unwrap_or_else(|_| Self::IndexManager::default())
    }

    fn save_index_mgr(&mut self, table: &str, index_mgr: Self::IndexManager) -> Result<()> {
        *self.open_pseudo_file_mut(format!("index::{}", table)) = index_mgr.serialize();
        Ok(())
    }

    fn rekey(&mut self, table: &str, reset: Vec<(PrimaryKey, PrimaryKey)>) -> Result<()> {
        let old_index_mgr = self.get_index_mgr(table);
        let mut new_index_mgr = Self::IndexManager::default();

        for (old_pkey, new_pkey) in reset {
            let value = old_index_mgr.get(&old_pkey).ok_or(Error::Index)?;
            if new_index_mgr.has(&new_pkey) {
                return Err(Error::Index);
            }
            new_index_mgr.set(new_pkey, value).ok_or(Error::Index)?;
        }

        self.save_index_mgr(table, new_index_mgr)
    }

    fn add_record(&mut self, table: &str, pkey: Option<Vec<u8>>, buffer: Vec<u8>) -> Result<()> {
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let file = self.open_pseudo_file_mut(format!("data::{}", table));
        let mut buffer = buffer;

        if file.is_empty() {
            file.append(&mut 0u128.serialize());
        }

        // The number of records in the file
        let counter = u128::deserialize(file).unwrap_or(0);
        u128::serialize_into(&(counter + 1), file).map_err(|_| Error::Write)?;

        let pkey = pkey.unwrap_or_else(|| counter.serialize());

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(table);
        if index_mgr.has(&pkey) {
            return Err(Error::Index);
        }
        index_mgr.set(pkey, (insert_location, insert_size));
        self.save_index_mgr(table, index_mgr)?;

        Ok(())
    }

    fn read_first_record(&mut self, table: &str) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(table).get_first() {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_next_record(
        &mut self,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(table).get_next(key) {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_record(&mut self, table: &str, key: &PrimaryKey) -> Result<Option<Vec<u8>>> {
        let index_mgr = self.get_index_mgr(table);

        let (read_location, read_len) = match index_mgr.get(key) {
            None => return Err(Error::Read),
            Some(s) => s,
        };

        self.read_record_bytes(table, read_location, read_len)
    }

    fn delete_record(&mut self, table: &str, key: &IndexKey) -> Result<()> {
        let mut index_mgr = self.get_index_mgr(table);
        index_mgr.delete(key);
        self.save_index_mgr(table, index_mgr)?;
        Ok(())
    }

    fn update_record(
        &mut self,
        table: &str,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let new_key = new_key.unwrap_or_else(|| old_key.clone());
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let file = self.open_pseudo_file_mut(format!("data::{}", table));
        let mut buffer = buffer;

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(table);
        if old_key != new_key && index_mgr.has(&new_key) {
            return Err(Error::Index);
        }

        index_mgr.rekey(&old_key, new_key.clone());
        index_mgr.set(new_key, (insert_location, insert_size));

        self.save_index_mgr(table, index_mgr)?;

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
        assert_eq!(mgr.read_table_md("table_a"), Err(Error::Read));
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
        let response = request
            .send(StorageRequest::ReadTableMetadata {
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received a response");

        stop().expect("Should have stopped");

        assert_eq!(response, Err(Error::Read));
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

        let writing_response = request
            .send(StorageRequest::WriteTableMetadata {
                table: "table_a".to_string(),
                buffer: table_md.serialize(),
            })
            .recv()
            .expect("Should have received a response");

        let reading_response = request
            .send(StorageRequest::ReadTableMetadata {
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received the second response");

        let deserialize_response = request
            .send(StorageRequest::ReadTableMetadata {
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received the third response")
            .and_then(|x| match x {
                StorageResponse::Bytes(bytes) => Ok(TableMetadata::deserialize(&bytes)),
                _ => Err(Error::Read),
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
