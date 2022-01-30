use crate::data::PrimaryKey;
use crate::index::Index;

#[derive(Clone, PartialEq, Debug)]
pub enum Error {
    Index,
    Write,
    Read,
}

pub type Result<T> = std::result::Result<T, Error>;

/// The `StorageManager` trait ensures that the storage providers have been implemented.
pub trait StorageManager: TableManager + DatabaseManager + RecordManager + RoleManager {}

pub trait RoleManager {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex: Index<String, Vec<u8>>;

    fn get_role_mgr(&self) -> Self::RoleIndex;
    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()>;

    fn check_role_password(&self, username: &str, password: &str) -> Result<bool>;
    fn change_role_password(&mut self, username: &str, password: &str) -> Result<()>;
    fn change_role_name(&mut self, username: &str, name: &str) -> Result<()>;

    fn create_role(&mut self, username: &str, password: &str) -> Result<()>;
    fn list_roles(&self) -> Result<Vec<String>>;
    fn drop_role(&mut self, username: &str) -> Result<()>;
}

/// The `DatabaseManager` trait defines the interface for managing databases in storage.
pub trait DatabaseManager {
    type DbIndex: Index<String, u64>;

    fn get_db_mgr(&mut self) -> Self::DbIndex;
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
