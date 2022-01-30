use super::{Result, TableManager};
use crate::data::PrimaryKey;
use crate::index::{Index, SerialIndex};
use crate::serdes::{Deserializable, Serializable};
use crate::storage::types::{DatabaseManager, RecordManager, RoleManager, StorageManager};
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

    fn write_pseudo_file(&mut self, filename: &str, value: Vec<u8>) -> Result<()> {
        self.storage.remove(filename);
        self.storage.insert(filename.to_string(), value);
        Ok(())
    }

    fn delete_pseudo_file(&mut self, filename: &str) -> Result<()> {
        self.storage.remove(filename);
        Ok(())
    }
}

impl StorageManager for MemoryManager {}

impl RoleManager for MemoryManager {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex = SerialIndex<String, Vec<u8>>;

    fn get_role_mgr(&self) -> Self::RoleIndex {
        let role_file = self
            .open_pseudo_file(String::from("<root>/role"))
            .unwrap_or_default();
        SerialIndex::deserialize(&role_file).unwrap_or_else(|_| {
            let default_user = "dbuser";
            let default_pass = "dbpass";

            let mut role_mgr = Self::RoleIndex::default();

            role_mgr.set(
                default_user.to_string(),
                crate::crypto::password_hash(default_pass),
            );

            role_mgr
        })
    }
    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()> {
        self.write_pseudo_file("<root>/role", role_mgr.serialize())?;
        Ok(())
    }

    fn check_role_password(&self, username: &str, password: &str) -> Result<bool> {
        let role_mgr = self.get_role_mgr();
        Ok(crate::crypto::check_password(
            password,
            &role_mgr.get(&username.to_string()).unwrap_or_default(),
        ))
    }

    fn create_role(&mut self, username: &str, password: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();
        let pass_hash = crate::crypto::password_hash(password);
        let username = username.to_string();

        if !role_mgr.has(&username) {
            role_mgr.set(username, pass_hash);
        }

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn change_role_name(&mut self, username: &str, name: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();
        let username = username.to_string();
        if role_mgr.has(&username) {
            role_mgr.rekey(&username, name.to_string());
        }
        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn change_role_password(&mut self, username: &str, password: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();
        let pass_hash = crate::crypto::password_hash(password);
        let username = username.to_string();

        if role_mgr.has(&username) {
            role_mgr.set(username, pass_hash);
        }

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn list_roles(&self) -> Result<Vec<String>> {
        let role_mgr = self.get_role_mgr();
        let mut result = vec![];

        let (first, _) = match role_mgr.get_first() {
            Some(x) => x,
            None => return Ok(result),
        };

        result.push(first);

        while let Some((role, _)) = role_mgr.get_next(result.last().unwrap()) {
            result.push(role);
        }

        Ok(result)
    }

    fn drop_role(&mut self, username: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();
        role_mgr.delete(&username.to_string());
        self.save_role_mgr(role_mgr)?;
        Ok(())
    }
}

impl DatabaseManager for MemoryManager {
    type DbIndex = SerialIndex<String, u64>;

    fn get_db_mgr(&mut self) -> Self::DbIndex {
        let db_file = self
            .open_pseudo_file(String::from("<root>/index"))
            .unwrap_or_default();
        SerialIndex::deserialize(&db_file).unwrap_or_else(|_| {
            let mut db_mgr = Self::DbIndex::default();
            db_mgr.set("default".to_string(), 0);
            db_mgr
        })
    }

    fn save_db_mgr(&mut self, db_mgr: Self::DbIndex) -> Result<()> {
        self.write_pseudo_file("<root>/index", db_mgr.serialize())?;
        Ok(())
    }

    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()> {
        let mut db_mgr = self.get_db_mgr();
        if db_mgr.has(&database.to_string()) {
            return Err(Error::Index);
        }
        // TODO: Increment this value based on how many values are in the structure.
        db_mgr.set(database.to_string(), 0);
        self.save_db_mgr(db_mgr)?;
        self.write_pseudo_file(&format!("<root>/{}/meta", database), buffer)?;
        Ok(())
    }

    fn check_db_access(&mut self, database: &str, role: &str) -> Result<bool> {
        let db_mgr = self.get_db_mgr();

        if !db_mgr.has(&database.to_string()) {
            return Ok(false);
        }

        // TODO: Check database access.
        Ok(true)
    }

    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>> {
        self.open_pseudo_file(format!("<root>/{}/meta", database))
    }

    fn list_database_names(&mut self) -> Result<Vec<String>> {
        let db_mgr = self.get_db_mgr();

        let mut names = vec![];
        let (key, _) = db_mgr.get_first().unwrap();
        names.push(key);

        while let Some((key, _)) = db_mgr.get_next(names.last().unwrap()) {
            names.push(key);
        }

        Ok(names)
    }

    // TODO: Databases should contain their tables.
    fn drop_database(&mut self, database: &str) -> Result<()> {
        let mut db_mgr = self.get_db_mgr();
        db_mgr.delete(&database.to_string());
        self.save_db_mgr(db_mgr)?;

        self.storage
            .retain(|key, _| !key.starts_with(&format!("<root>/{}", database)));

        Ok(())
    }
}

impl TableManager for MemoryManager {
    fn write_table_md(&mut self, database: &str, table: &str, buffer: Vec<u8>) -> Result<()> {
        self.write_pseudo_file(&format!("<root>/{}/{}/meta", database, table), buffer)?;
        Ok(())
    }

    fn read_table_md(&mut self, database: &str, table: &str) -> Result<Vec<u8>> {
        self.open_pseudo_file(format!("<root>/{}/{}/meta", database, table))
    }

    fn list_table_names(&mut self, database: &str) -> Result<Vec<String>> {
        Ok(self
            .storage
            .iter()
            .filter_map(|(name, _)| {
                if name.starts_with(&format!("<root>/{}/", database))
                    && name.ends_with("/meta")
                    && name != &format!("<root>/{}/meta", database)
                {
                    Some(name.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>())
    }

    fn drop_table(&mut self, database: &str, table: &str) -> Result<()> {
        self.delete_pseudo_file(&format!("<root>/{}/{}/index", database, table))?;
        self.delete_pseudo_file(&format!("<root>/{}/{}/data", database, table))?;
        self.delete_pseudo_file(&format!("<root>/{}/{}/meta", database, table))?;

        Ok(())
    }

    fn move_table(&mut self, database: &str, table: &str, to: &str) -> Result<()> {
        if self
            .storage
            .contains_key(&format!("<root>/{}/{}/meta", database, to))
        {
            return Err(Error::Write);
        }

        if let Some(metadata) = self
            .storage
            .remove(&format!("<root>/{}/{}/meta", database, table))
        {
            self.storage
                .insert(format!("<root>/{}/{}/meta", database, to), metadata);
        }

        if let Some(index) = self
            .storage
            .remove(&format!("<root>/{}/{}/index", database, table))
        {
            self.storage
                .insert(format!("<root>/{}/{}/index", database, to), index);
        }

        if let Some(data) = self
            .storage
            .remove(&format!("<root>/{}/{}/data", database, table))
        {
            self.storage
                .insert(format!("<root>/{}/{}/data", database, to), data);
        }

        Ok(())
    }
}

type IndexKey = Vec<u8>;

impl MemoryManager {
    fn read_record_bytes(
        &self,
        database: &str,
        table: &str,
        read_location: usize,
        read_len: usize,
    ) -> Result<Option<Vec<u8>>> {
        let file = self.open_pseudo_file(format!("<root>/{}/{}/data", database, table))?;

        match file.get(read_location..read_location + read_len) {
            Some(value) => Ok(Some(value.to_vec())),
            None => Err(Error::Read),
        }
    }
}

impl RecordManager for MemoryManager {
    type IndexManager = SerialIndex<IndexKey, (usize, usize)>;

    fn get_index_mgr(&mut self, database: &str, table: &str) -> Self::IndexManager {
        let index_file = self
            .open_pseudo_file(format!("<root>/{}/{}/index", database, table))
            .unwrap_or_default();
        SerialIndex::deserialize(&index_file).unwrap_or_else(|_| Self::IndexManager::default())
    }

    fn save_index_mgr(
        &mut self,
        database: &str,
        table: &str,
        index_mgr: Self::IndexManager,
    ) -> Result<()> {
        self.write_pseudo_file(
            &format!("<root>/{}/{}/index", database, table),
            index_mgr.serialize(),
        )?;
        Ok(())
    }

    fn rekey(
        &mut self,
        database: &str,
        table: &str,
        reset: Vec<(PrimaryKey, PrimaryKey)>,
    ) -> Result<()> {
        let old_index_mgr = self.get_index_mgr(database, table);
        let mut new_index_mgr = Self::IndexManager::default();

        for (old_pkey, new_pkey) in reset {
            let value = old_index_mgr.get(&old_pkey).ok_or(Error::Index)?;
            if new_index_mgr.has(&new_pkey) {
                return Err(Error::Index);
            }
            new_index_mgr.set(new_pkey, value).ok_or(Error::Index)?;
        }

        self.save_index_mgr(database, table, new_index_mgr)
    }

    fn add_record(
        &mut self,
        database: &str,
        table: &str,
        pkey: Option<Vec<u8>>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let filename = format!("<root>/{}/{}/data", database, table);
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let mut file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut buffer = buffer;

        if file.is_empty() {
            file.append(&mut 0u128.serialize());
        }

        // The number of records in the file
        let counter = u128::deserialize(&file).unwrap_or(0);
        u128::serialize_into(&(counter + 1), &mut file).map_err(|_| Error::Write)?;

        let pkey = pkey.unwrap_or_else(|| counter.serialize());

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);
        self.write_pseudo_file(&filename, file)?;

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(database, table);
        if index_mgr.has(&pkey) {
            return Err(Error::Index);
        }
        index_mgr.set(pkey, (insert_location, insert_size));
        self.save_index_mgr(database, table, index_mgr)?;

        Ok(())
    }

    fn read_first_record(
        &mut self,
        database: &str,
        table: &str,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(database, table).get_first() {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(database, table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_next_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(database, table).get_next(key) {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(database, table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<Vec<u8>>> {
        let index_mgr = self.get_index_mgr(database, table);

        let (read_location, read_len) = match index_mgr.get(key) {
            None => return Err(Error::Read),
            Some(s) => s,
        };

        self.read_record_bytes(database, table, read_location, read_len)
    }

    fn delete_record(&mut self, database: &str, table: &str, key: &IndexKey) -> Result<()> {
        let mut index_mgr = self.get_index_mgr(database, table);
        index_mgr.delete(key);
        self.save_index_mgr(database, table, index_mgr)?;
        Ok(())
    }

    fn update_record(
        &mut self,
        database: &str,
        table: &str,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let filename = format!("<root>/{}/{}/data", database, table);
        let new_key = new_key.unwrap_or_else(|| old_key.clone());
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let mut file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut buffer = buffer;

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);

        self.write_pseudo_file(&filename, file)?;

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(database, table);
        if old_key != new_key && index_mgr.has(&new_key) {
            return Err(Error::Index);
        }

        index_mgr.rekey(&old_key, new_key.clone());
        index_mgr.set(new_key, (insert_location, insert_size));

        self.save_index_mgr(database, table, index_mgr)?;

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
        assert_eq!(mgr.read_table_md("testing", "table_a"), Err(Error::Read));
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
        let result = mgr.write_table_md("testing", table_md.name(), table_md.serialize());

        assert_eq!(result, Ok(()));
        assert_eq!(
            mgr.read_table_md("testing", "table_a"),
            Ok(table_md.serialize())
        );
        assert_eq!(
            TableMetadata::deserialize(&mgr.read_table_md("testing", "table_a").unwrap()),
            Ok(table_md)
        );
    }

    #[test]
    fn worker_read_table_md_error() {
        let (stop, request) = start_workers(MemoryManager::default());
        let response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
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
                database: "testing".to_string(),
                table: "table_a".to_string(),
                buffer: table_md.serialize(),
            })
            .recv()
            .expect("Should have received a response");

        let reading_response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received the second response");

        let deserialize_response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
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
