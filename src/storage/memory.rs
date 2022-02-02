use super::{Result, TableManager};
use crate::crypto::{check_password, password_hash};
use crate::data::{Permission, PrimaryKey, Role};
use crate::index::{Index, SerialIndex};
use crate::serdes::{Deserializable, Serializable};
use crate::storage::types::{
    DatabaseManager, PermissionManager, RecordManager, RoleManager, StorageManager,
};
use crate::storage::Error;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct MemoryManager {
    storage: HashMap<String, Vec<u8>>,
}

impl Default for MemoryManager {
    fn default() -> Self {
        let mut storage = HashMap::default();

        const DEFAULT_USER: &str = "dbuser";
        const DEFAULT_PASS: &str = "dbpass";

        let mut role_mgr = SerialIndex::<u128, Vec<u8>>::default();
        role_mgr.set(
            0,
            Role::create_superuser(DEFAULT_USER.to_string(), password_hash(DEFAULT_PASS))
                .serialize(),
        );

        let mut bytes = vec![];

        bytes.append(&mut 1u128.serialize());
        bytes.append(&mut role_mgr.serialize());

        storage.insert("<root>/role".to_string(), bytes);

        Self { storage }
    }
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

impl PermissionManager for MemoryManager {
    type PermissionIndex = SerialIndex<u128, Permission>;

    /// Retrieve the permission struct that governs CRUD operations on roles.
    fn get_role_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.open_pseudo_file("<root>/r_perm".to_string())?;
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_role_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let filename = "<root>/r_perm".to_string();
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    /// Retrieve the permission struct that governs CRUD operations on databases.
    fn get_global_db_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file("<root>/d_perm".to_string())
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_db_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let filename = "<root>/d_perm".to_string();
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    fn get_db_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file(format!("<root>/{}/d_perm", database_id))
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = format!("<root>/{}/d_perm", database_id);
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    /// Retrieve the permission struct that governs CRUD operations on all tables.
    fn get_global_table_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file("<root>/t_perm".to_string())
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_table_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = "<root>/t_perm".to_string();
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    /// Retrieve the permission struct that governs CRUD operations on tables within the given database.
    fn get_db_table_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file(format!("<root>/{}/t_perm", database_id))
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = format!("<root>/{}/t_perm", database_id);
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    /// Retrieve the permission struct that governs CRUD operations on all records.
    fn get_global_record_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file("<root>/x_perm".to_string())
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_record_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = "<root>/x_perm".to_string();
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    /// Retrieve the permission struct that governs CRUD operations on records within the given database.
    fn get_db_record_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .open_pseudo_file(format!("<root>/{}/x_perm", database_id))
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = format!("<root>/{}/x_perm", database_id);
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    fn get_db_table_record_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        let file = self
            .open_pseudo_file(format!("<root>/{}/{}/x_perm", database_id, table_id))
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_table_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = format!("<root>/{}/{}/x_perm", database_id, table_id);
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }

    fn get_local_table_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        let file = self
            .open_pseudo_file(format!("<root>/{}/{}/t_perm", database_id, table_id))
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_local_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = format!("<root>/{}/{}/t_perm", database_id, table_id);
        let file = self.open_pseudo_file(filename.clone()).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index.set(role_id, permission);
        self.write_pseudo_file(&filename, index.serialize())
    }
}

impl RoleManager for MemoryManager {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex = SerialIndex<u128, Vec<u8>>;

    fn generate_role_rid(&mut self) -> u128 {
        let mut role_file = self.open_pseudo_file(String::from("<root>/role")).unwrap();

        let cid = u128::deserialize(&role_file).unwrap();
        (cid + 1).serialize_into(&mut role_file).ok();

        cid
    }

    fn get_role(&self, name: &str) -> Option<(u128, Role)> {
        self.get_role_mgr()
            .find_map(|(key, bytes)| match Role::deserialize(bytes) {
                Ok(r) if r.name() == name => Some((*key, r)),
                _ => None,
            })
    }

    fn get_role_mgr(&self) -> Self::RoleIndex {
        let role_file = self.open_pseudo_file(String::from("<root>/role")).unwrap();

        SerialIndex::deserialize(&role_file[0u128.serialize_len()..]).unwrap()
    }

    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()> {
        let file = self.open_pseudo_file(String::from("<root>/role")).unwrap();
        let mut new_file = file[0..0u128.serialize_len()].to_vec();
        new_file.append(&mut role_mgr.serialize());
        self.write_pseudo_file("<root>/role", new_file)?;
        Ok(())
    }

    fn check_role_password(&self, username: &str, password: &str) -> Result<bool> {
        let role_mgr = self.get_role_mgr();

        let found = role_mgr.find_map(|(_, bytes)| match Role::deserialize(bytes) {
            Ok(r) if r.name() == username => Some(r),
            _ => None,
        });

        Ok(match found {
            Some(role) => check_password(password, role.password()),
            _ => return Ok(false),
        })
    }

    fn change_role_password(&mut self, username: &str, password: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();
        let pass_hash = crate::crypto::password_hash(password);

        let (idx, role) = match self.get_role(username) {
            Some(x) => x,
            None => return Ok(()),
        };

        let mut role = role;
        role.set_password(pass_hash);
        role_mgr.set(idx, role.serialize());

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn change_role_name(&mut self, current_name: &str, name: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();

        if self.get_role(name).is_some() {
            return Err(Error::Index);
        }

        let (idx, role) = match self.get_role(current_name) {
            Some(x) => x,
            None => return Ok(()),
        };

        let mut role = role;
        role.set_name(name.to_string());
        role_mgr.set(idx, role.serialize());

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn create_role(&mut self, role: Role) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();

        if self.get_role(role.name()).is_some() {
            return Err(Error::Index);
        }

        role_mgr.set(self.generate_role_rid(), role.serialize());
        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn list_roles(&self) -> Result<Vec<String>> {
        let role_mgr = self.get_role_mgr();
        let result = role_mgr.filter_map(|(_, bytes)| match Role::deserialize(bytes) {
            Ok(r) => Some(r.name().to_string()),
            _ => None,
        });
        Ok(result)
    }

    fn drop_role(&mut self, username: &str) -> Result<()> {
        if let Some((idx, _)) = self.get_role(username) {
            let mut role_mgr = self.get_role_mgr();
            role_mgr.delete(&idx);
            self.save_role_mgr(role_mgr)?;
        }

        Ok(())
    }

    fn set_superuser(&mut self, role: &str, is_superuser: bool) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();

        let (idx, role) = match self.get_role(role) {
            Some(x) => x,
            None => return Ok(()),
        };

        let mut role = role;
        role.set_is_superuser(is_superuser);
        role_mgr.set(idx, role.serialize());

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }
}

impl DatabaseManager for MemoryManager {
    type DbIndex = SerialIndex<String, u128>;

    /// Since these are unlikely to be generated rapid-fire, just use the system-time.
    fn generate_database_id(&mut self) -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time could not be generated")
            .as_millis()
    }

    fn get_database_id(&self, database: &str) -> Option<u128> {
        self.get_db_mgr().get(&database.to_string())
    }

    fn get_db_mgr(&self) -> Self::DbIndex {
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
        db_mgr.set(database.to_string(), self.generate_database_id());
        self.save_db_mgr(db_mgr)?;
        self.write_pseudo_file(&format!("<root>/{}/meta", database), buffer)?;
        Ok(())
    }

    fn check_db_access(&mut self, database: &str, role: &str) -> Result<bool> {
        let db_id = match self.get_database_id(database) {
            Some(x) => x,
            None => return Ok(false),
        };

        let (role_id, role) = self.get_role(role).ok_or(Error::Index)?;
        Ok(
            role.is_superuser() || self.get_global_db_permissions(role_id)?.read() || {
                let lperms = self.get_db_permissions(role_id, db_id)?;
                lperms.read()
            },
        )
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
    type TableIndex = SerialIndex<String, u128>;

    /// Since these are unlikely to be generated rapid-fire, just use the system-time.
    fn generate_table_id(&mut self) -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time could not be generated")
            .as_millis()
    }

    fn get_table_id(&self, database: &str, table: &str) -> Option<u128> {
        self.get_table_mgr(database).ok()?.get(&table.to_string())
    }

    fn get_table_mgr(&self, database: &str) -> Result<Self::TableIndex> {
        let database_id = self.get_database_id(database).ok_or(Error::Index)?;
        let table_file = self
            .open_pseudo_file(format!("<root>/{}/index", database_id))
            .unwrap_or_default();
        Ok(Self::TableIndex::deserialize(&table_file).unwrap_or_default())
    }

    fn save_table_mgr(&mut self, database: &str, table_mgr: Self::TableIndex) -> Result<()> {
        let database_id = self.get_database_id(database).ok_or(Error::Index)?;
        self.write_pseudo_file(
            &format!("<root>/{}/index", database_id),
            table_mgr.serialize(),
        )?;
        Ok(())
    }

    fn write_table_md(&mut self, database: &str, table: &str, buffer: Vec<u8>) -> Result<()> {
        let mut table_mgr = self.get_table_mgr(database)?;
        if !table_mgr.has(&table.to_string()) {
            table_mgr.set(table.to_string(), self.generate_table_id());
            self.save_table_mgr(database, table_mgr)?;
        }
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        let table_id = self
            .get_table_id(database, table)
            .unwrap_or_else(|| self.generate_table_id());
        self.write_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id), buffer)?;
        Ok(())
    }

    fn read_table_md(&mut self, database: &str, table: &str) -> Result<Vec<u8>> {
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        println!("DATABASE ID {}", db_id);
        println!(
            "A {}, {}, {:?}",
            database,
            table,
            self.get_table_id(database, table)
        );
        let table_id = self.get_table_id(database, table).ok_or(Error::Read)?;
        println!("TABLE ID {}", table_id);
        self.open_pseudo_file(format!("<root>/{}/{}/meta", db_id, table_id))
    }

    fn list_table_names(&mut self, database: &str) -> Result<Vec<String>> {
        let database = self.get_database_id(database).ok_or(Error::Read)?;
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
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        let table_id = self.get_table_id(database, table).ok_or(Error::Read)?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/index", db_id, table_id))?;
        self.delete_pseudo_file(&format!("<root>/{}/{}/data", db_id, table_id))?;
        self.delete_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id))?;

        Ok(())
    }

    fn move_table(&mut self, database: &str, table: &str, to: &str) -> Result<()> {
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        let table_id = self.get_table_id(database, table).ok_or(Error::Read)?;

        if self
            .storage
            .contains_key(&format!("<root>/{}/{}/meta", db_id, to))
        {
            return Err(Error::Write);
        }

        if let Some(metadata) = self
            .storage
            .remove(&format!("<root>/{}/{}/meta", db_id, table_id))
        {
            self.storage
                .insert(format!("<root>/{}/{}/meta", db_id, to), metadata);
        }

        if let Some(index) = self
            .storage
            .remove(&format!("<root>/{}/{}/index", db_id, table_id))
        {
            self.storage
                .insert(format!("<root>/{}/{}/index", db_id, to), index);
        }

        if let Some(data) = self
            .storage
            .remove(&format!("<root>/{}/{}/data", db_id, table_id))
        {
            self.storage
                .insert(format!("<root>/{}/{}/data", db_id, to), data);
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
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        let table_id = self.get_table_id(database, table).ok_or(Error::Read)?;

        let file = self.open_pseudo_file(format!("<root>/{}/{}/data", db_id, table_id))?;

        match file.get(read_location..read_location + read_len) {
            Some(value) => Ok(Some(value.to_vec())),
            None => Err(Error::Read),
        }
    }
}

impl RecordManager for MemoryManager {
    type IndexManager = SerialIndex<IndexKey, (usize, usize)>;

    fn get_index_mgr(&mut self, database: &str, table: &str) -> Self::IndexManager {
        let db_id = match self.get_database_id(database) {
            Some(x) => x,
            None => return Self::IndexManager::default(),
        };
        let table_id = match self.get_table_id(database, table) {
            Some(x) => x,
            None => return Self::IndexManager::default(),
        };

        let index_file = self
            .open_pseudo_file(format!("<root>/{}/{}/index", db_id, table_id))
            .unwrap_or_default();
        SerialIndex::deserialize(&index_file).unwrap_or_else(|_| Self::IndexManager::default())
    }

    fn save_index_mgr(
        &mut self,
        database: &str,
        table: &str,
        index_mgr: Self::IndexManager,
    ) -> Result<()> {
        let db_id = self.get_database_id(database).ok_or(Error::Read)?;
        let table_id = self.get_table_id(database, table).ok_or(Error::Read)?;

        self.write_pseudo_file(
            &format!("<root>/{}/{}/index", db_id, table_id),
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
        let filename = format!(
            "<root>/{}/{}/data",
            self.get_database_id(database).ok_or(Error::Read)?,
            self.get_table_id(database, table).ok_or(Error::Read)?
        );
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
        let filename = format!(
            "<root>/{}/{}/data",
            self.get_database_id(database).ok_or(Error::Read)?,
            self.get_table_id(database, table).ok_or(Error::Read)?
        );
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
    use crate::data::{DataType, Database, Field as FieldMetadata, Table as TableMetadata};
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
        mgr.write_database_md(
            "testing",
            Database::create("tester".to_string(), None).serialize(),
        )
        .expect("Write testing database metadata");
        mgr.write_table_md("testing", table_md.name(), table_md.serialize())
            .expect("Write table metadata");

        assert_eq!(
            mgr.read_table_md("testing", "table_a")
                .expect("Read table metadata"),
            table_md.serialize()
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
        let mut mgr = MemoryManager::default();
        mgr.write_database_md(
            "testing",
            Database::create("testing".to_string(), None).serialize(),
        )
        .expect("Create testing database");
        let (stop, request) = start_workers(mgr);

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

    #[test]
    fn test_global_db_permissions() {
        let mut storage = MemoryManager::default();
        assert_eq!(
            storage.get_global_db_permissions(1),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_db_permissions(1, perms)
            .expect("Set global db permissions");

        assert_eq!(storage.get_global_db_permissions(1), Ok(perms));
    }

    #[test]
    fn test_global_table_permissions() {
        let mut storage = MemoryManager::default();
        assert_eq!(
            storage.get_global_db_permissions(1),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_table_permissions(1, perms)
            .expect("Set global table permissions");

        assert_eq!(storage.get_global_table_permissions(1), Ok(perms));
    }

    #[test]
    fn test_db_permissions() {
        let mut storage = MemoryManager::default();
        storage
            .write_database_md(
                "testing",
                Database::create("testing".to_string(), None).serialize(),
            )
            .expect("Create database");
        let db_id = storage.get_database_id("testing").expect("Database ID");
        assert_eq!(
            storage.get_db_permissions(1, db_id),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_db_permissions(1, perms)
            .expect("Set global db permissions");

        assert_eq!(storage.get_global_db_permissions(1), Ok(perms));
    }
}
