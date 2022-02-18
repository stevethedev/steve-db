use crate::crypto::check_password;
use crate::data::{Permission, PrimaryKey, Role};
use crate::index::Index;
use crate::serdes::{Deserializable, Serializable};

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Error {
    Index(String),
    Write(String),
    Read(String),
    Delete(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Index(msg) => write!(f, "Indexing Error: {}", msg),
            Self::Write(msg) => write!(f, "Write Error: {}", msg),
            Self::Read(msg) => write!(f, "Read Error: {}", msg),
            Self::Delete(msg) => write!(f, "Delete Error: {}", msg),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// The `StorageManager` trait ensures that the storage providers have been implemented.
pub trait Manager:
    TableManager + DatabaseManager + RecordManager + RoleManager + PermissionManager + StagingManager
{
}

pub trait PermissionManager {
    type PermissionIndex: Index<u128, Permission>;

    /// Retrieve the permission struct that governs CRUD operations on roles.
    fn get_role_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_role_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()>;
    fn get_role_permission_list(&self) -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on databases.
    fn get_global_db_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_db_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()>;
    fn get_global_db_permission_list(&self) -> Result<Vec<(String, Permission)>>;

    fn get_db_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_db_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on all tables.
    fn get_global_table_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_table_permissions(&mut self, role_id: u128, permission: Permission)
        -> Result<()>;
    fn get_global_table_permission_list(&self) -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on tables within the given database.
    fn get_db_table_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_db_table_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on all records.
    fn get_global_record_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_record_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_global_record_permission_list(&self) -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on records within the given database.
    fn get_db_record_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_db_record_permission_list(&self, database_id: u128)
        -> Result<Vec<(String, Permission)>>;

    /// Retrieve the permission struct that governs CRUD operations on records within the given database/table.
    fn get_db_table_record_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission>;
    fn set_db_table_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_db_table_record_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>>;

    fn get_local_table_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission>;
    fn set_local_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()>;
    fn get_local_table_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>>;

    fn get_record_crud(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        Ok(
            self.get_db_table_record_permissions(role_id, database_id, table_id)?
                + self.get_db_record_permissions(role_id, database_id)?
                + self.get_global_record_permissions(role_id)?,
        )
    }
}

pub trait RoleManager {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex: Index<u128, Vec<u8>>;

    fn generate_role_rid(&mut self) -> u128;
    fn get_role_mgr(&self) -> Self::RoleIndex;
    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()>;

    fn get_role(&self, name: &str) -> Option<(u128, Role)> {
        self.get_role_mgr()
            .find_map(|(key, bytes)| match Role::deserialize(bytes) {
                Ok(r) if r.name() == name => Some((*key, r)),
                _ => None,
            })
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
        let pass_hash = crate::crypto::password_hash(password).map_err(Error::Read)?;

        let (idx, role) = match self.get_role(username) {
            Some(x) => x,
            None => return Ok(()),
        };

        let mut role = role;
        role.set_password(pass_hash);
        role_mgr
            .set(idx, role.serialize())
            .map_err(|err| Error::Index(err.to_string()))?;

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn change_role_name(&mut self, current_name: &str, name: &str) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();

        if self.get_role(name).is_some() {
            return Err(Error::Index(format!(
                "Could not rename role {} to {} because the name is already taken",
                current_name, name
            )));
        }

        let (idx, role) = match self.get_role(current_name) {
            Some(x) => x,
            None => return Ok(()),
        };

        let mut role = role;
        role.set_name(name.to_string());
        role_mgr
            .set(idx, role.serialize())
            .map_err(|err| Error::Index(err.to_string()))?;

        self.save_role_mgr(role_mgr)?;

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
        role_mgr
            .set(idx, role.serialize())
            .map_err(|err| Error::Index(err.to_string()))?;

        self.save_role_mgr(role_mgr)?;

        Ok(())
    }

    fn create_role(&mut self, role: Role) -> Result<()> {
        let mut role_mgr = self.get_role_mgr();

        if self.get_role(role.name()).is_some() {
            return Err(Error::Index(format!(
                "Role named {} already exists",
                role.name()
            )));
        }

        role_mgr
            .set(self.generate_role_rid(), role.serialize())
            .map_err(|err| Error::Index(err.to_string()))?;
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
}

/// The `DatabaseManager` trait defines the interface for managing databases in storage.
pub trait DatabaseManager {
    type DbIndex: Index<String, u128>;

    fn generate_database_id(&mut self) -> u128;
    fn get_database_id(&self, database: &str) -> Option<u128>;

    fn get_db_mgr(&self) -> Self::DbIndex;
    fn save_db_mgr(&mut self, db_mgr: Self::DbIndex) -> Result<()>;

    /// Writes the given bytes to the database's metadata storage.
    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()>;

    fn move_database(&mut self, database: &str, name: &str) -> Result<()> {
        self.get_database_id(database)
            .ok_or_else(|| Error::Index(format!("Database {} does not exist", database)))?;
        if self.get_database_id(name).is_some() {
            return Err(Error::Index(format!(
                "Database {} cannot be renamed to {} because it already exists",
                database, name
            )));
        }
        let mut db_mgr = self.get_db_mgr();
        db_mgr
            .rekey(&database.to_string(), name.to_string())
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_db_mgr(db_mgr)
    }

    fn check_db_access(&mut self, database: &str, role: &str) -> Result<bool>;

    /// Reads bytes from the database's metadata storage. If such storage does not exist,
    /// then returns `Error::ReadError`.
    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>>;
    fn list_database_names(&mut self) -> Result<Vec<String>>;

    fn drop_database(&mut self, database: &str) -> Result<()>;
}

/// The `TableManager` trait defines the interface for managing tables in storage.
pub trait TableManager {
    type TableIndex: Index<String, u128>;

    fn generate_table_id(&mut self, database: &str) -> Result<u128>;

    fn get_table_id(&self, database: &str, table: &str) -> Option<u128> {
        self.get_table_mgr(database).ok()?.get(&table.to_string())
    }

    fn get_table_mgr(&self, database: &str) -> Result<Self::TableIndex>;
    fn save_table_mgr(&mut self, database: &str, table_mgr: Self::TableIndex) -> Result<()>;

    /// Writes table metadata into the table's metadata storage.
    fn write_table_md(&mut self, database: &str, table: &str, buffer: Vec<u8>) -> Result<()>;

    /// Reads table metadata from storage. If such storage does not exist, then
    /// returns `Error::ReadError`.
    fn read_table_md(&mut self, database: &str, table: &str) -> Result<Vec<u8>>;

    fn list_table_names(&mut self, database: &str) -> Result<Vec<String>> {
        let table_mgr = self.get_table_mgr(database)?;
        let result = table_mgr.map(|(key, _)| key.to_string());
        Ok(result)
    }

    /// Drops a table and all of its data.
    fn drop_table(&mut self, database: &str, table: &str) -> Result<()>;

    fn move_table(&mut self, database: &str, table: &str, to: &str) -> Result<()>;
}

pub type TupleStart = usize;
pub type TupleLen = usize;

pub trait RecordManager {
    type IndexManager: Index<PrimaryKey, (TupleStart, TupleLen)>;

    fn get_index_mgr(&mut self, database: &str, table: &str) -> Self::IndexManager;

    fn save_index_mgr(
        &mut self,
        database: &str,
        table: &str,
        index_mgr: Self::IndexManager,
    ) -> Result<()>;

    fn rekey(
        &mut self,
        database: &str,
        table: &str,
        reset: Vec<(PrimaryKey, PrimaryKey)>,
    ) -> Result<()> {
        let old_index_mgr = self.get_index_mgr(database, table);
        let mut new_index_mgr = Self::IndexManager::default();

        for (old_pkey, new_pkey) in reset {
            let value = old_index_mgr.get(&old_pkey).ok_or_else(|| {
                Error::Index(format!(
                    "Could not get record key from {}.{}",
                    database, table
                ))
            })?;
            if new_index_mgr.has(&new_pkey) {
                return Err(Error::Index(String::from(
                    "A conflicting key has prevented the operation",
                )));
            }
            new_index_mgr
                .set(new_pkey.clone(), value)
                .map_err(|err| Error::Index(err.to_string()))?;
        }

        self.save_index_mgr(database, table, new_index_mgr)
    }

    fn add_record(
        &mut self,
        database: &str,
        table: &str,
        pkey: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()>;

    fn read_first_record(
        &mut self,
        database: &str,
        table: &str,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>>;
    fn read_next_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>>;

    fn read_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<Vec<u8>>>;

    fn update_record(
        &mut self,
        database: &str,
        table: &str,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()>;

    fn delete_record(&mut self, database: &str, table: &str, key: &PrimaryKey) -> Result<()>;

    fn truncate_table(&mut self, database: &str, table: &str) -> Result<()> {
        self.save_index_mgr(database, table, Self::IndexManager::default())
    }
}

pub trait StagingManager {
    /// Creates a staged index file that can be accepted or discarded later.
    fn create_staged_index(&mut self, database: &str, table: &str) -> Result<()>;

    /// Deletes the backup index file and makes the staged one permanent.
    fn accept_staged_index(&mut self, database: &str, table: &str) -> Result<()>;

    /// Discards the staged index and restores the backup index file.
    fn discard_staged_index(&mut self, database: &str, table: &str) -> Result<()>;

    fn create_staged_metadata(&mut self, database: &str, table: &str) -> Result<()>;
    fn accept_staged_metadata(&mut self, database: &str, table: &str) -> Result<()>;
    fn discard_staged_metadata(&mut self, database: &str, table: &str) -> Result<()>;
}
