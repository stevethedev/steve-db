use crate::data::{Permission, PrimaryKey, Role};
use crate::index::Index;

#[derive(Clone, PartialEq, Debug)]
pub enum Error {
    Index,
    Write,
    Read,
}

pub type Result<T> = std::result::Result<T, Error>;

/// The `StorageManager` trait ensures that the storage providers have been implemented.
pub trait StorageManager:
    TableManager + DatabaseManager + RecordManager + RoleManager + PermissionManager
{
}

pub trait PermissionManager {
    type PermissionIndex: Index<u128, Permission>;

    /// Retrieve the permission struct that governs CRUD operations on roles.
    fn get_role_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_role_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()>;

    /// Retrieve the permission struct that governs CRUD operations on databases.
    fn get_global_db_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_db_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()>;

    fn get_db_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;

    /// Retrieve the permission struct that governs CRUD operations on all tables.
    fn get_global_table_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_table_permissions(&mut self, role_id: u128, permission: Permission)
        -> Result<()>;

    /// Retrieve the permission struct that governs CRUD operations on tables within the given database.
    fn get_db_table_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;

    /// Retrieve the permission struct that governs CRUD operations on all records.
    fn get_global_record_permissions(&self, role_id: u128) -> Result<Permission>;
    fn set_global_record_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()>;

    /// Retrieve the permission struct that governs CRUD operations on records within the given database.
    fn get_db_record_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission>;
    fn set_db_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()>;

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
    fn get_role(&self, name: &str) -> Option<(u128, Role)>;
    fn get_role_mgr(&self) -> Self::RoleIndex;
    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()>;

    fn check_role_password(&self, username: &str, password: &str) -> Result<bool>;
    fn change_role_password(&mut self, username: &str, password: &str) -> Result<()>;
    fn change_role_name(&mut self, username: &str, name: &str) -> Result<()>;
    fn set_superuser(&mut self, role: &str, is_superuser: bool) -> Result<()>;

    fn create_role(&mut self, role: Role) -> Result<()>;
    fn list_roles(&self) -> Result<Vec<String>>;
    fn drop_role(&mut self, username: &str) -> Result<()>;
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

    fn generate_table_id(&mut self) -> u128;
    fn get_table_id(&self, database: &str, table: &str) -> Option<u128>;
    fn get_table_mgr(&self, database: &str) -> Result<Self::TableIndex>;
    fn save_table_mgr(&mut self, database: &str, table_mgr: Self::TableIndex) -> Result<()>;

    /// Writes table metadata into the table's metadata storage.
    fn write_table_md(&mut self, database: &str, table: &str, buffer: Vec<u8>) -> Result<()>;

    /// Reads table metadata from storage. If such storage does not exist, then
    /// returns `Error::ReadError`.
    fn read_table_md(&mut self, database: &str, table: &str) -> Result<Vec<u8>>;

    fn list_table_names(&mut self, database: &str) -> Result<Vec<String>>;

    /// Drops a table and all of its data.
    fn drop_table(&mut self, database: &str, table: &str) -> Result<()>;

    fn move_table(&mut self, database: &str, table: &str, to: &str) -> Result<()>;
}

pub trait RecordManager {
    /// Index<$PrimaryKey, ($TupleStart, $TupleSize)>
    type IndexManager: Index<PrimaryKey, (usize, usize)>;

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
    ) -> Result<()>;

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
}
