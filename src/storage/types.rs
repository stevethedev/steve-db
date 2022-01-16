use std::slice::Iter;

#[derive(PartialEq, Debug)]
pub enum Error {
    WriteError,
    ReadError,
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait DatabaseManager {
    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()>;
    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>>;
    fn list_database_names(&mut self) -> Result<Vec<String>>;
}

/// The storage manager trait defines the interface for managing tables on the disk.
pub trait TableManager {
    /// Write table metadata into the storage medium.
    fn write_table_md(&mut self, table: &str, buffer: Vec<u8>) -> Result<()>;

    /// Read table metadata from the storage medium.
    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>>;

    fn list_table_names(&mut self) -> Result<Vec<String>>;
}

pub trait StorageManager: TableManager + DatabaseManager {}
