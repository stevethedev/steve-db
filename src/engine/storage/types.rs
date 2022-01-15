#[derive(PartialEq, Debug)]
pub enum Error {
    WriteError,
    ReadError,
}

pub type Result<T> = std::result::Result<T, Error>;

/// The storage manager trait defines the interface for managing tables on the disk.
pub trait TableManager {
    /// Write table metadata into the storage medium.
    fn write_table_md(&mut self, table: &str, metadata: Vec<u8>) -> Result<()>;

    /// Read table metadata from the storage medium.
    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>>;
}
