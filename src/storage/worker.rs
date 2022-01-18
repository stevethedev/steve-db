use crate::serdes::Serializable;
use crate::storage::{Error, Result, StorageManager};
use crate::worker::manage;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};

#[derive(Debug, PartialEq)]
pub enum StorageRequest {
    WriteDatabaseMetadata { database: String, buffer: Vec<u8> },
    ReadDatabaseMetadata { database: String },
    ReadDatabaseNames,

    WriteTableMetadata { table: String, buffer: Vec<u8> },
    ReadTableMetadata { table: String },
    ReadTableNames,
}

#[derive(Debug, PartialEq)]
pub enum StorageResponse {
    Bytes(Vec<u8>),
    Empty,
}

pub type StorageReceiver = Receiver<Result<StorageResponse>>;

pub fn start_workers(
    mut storage_manager: impl 'static + StorageManager + Send + Sync,
) -> (
    impl FnOnce() -> std::thread::Result<()>,
    impl Clone + Fn(StorageRequest) -> StorageReceiver,
) {
    let storage_manager = Arc::new(RwLock::new(storage_manager));
    manage(move |request| {
        let mut sm = match storage_manager.write() {
            Ok(x) => x,
            Err(_) => return Err(Error::WriteError),
        };

        match request {
            StorageRequest::WriteDatabaseMetadata { database, buffer } => sm
                .write_database_md(&database, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadDatabaseMetadata { database } => {
                sm.read_database_md(&database).map(StorageResponse::Bytes)
            }

            StorageRequest::ReadDatabaseNames => sm
                .list_database_names()
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),

            StorageRequest::WriteTableMetadata { table, buffer } => sm
                .write_table_md(&table, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadTableMetadata { table } => {
                sm.read_table_md(&table).map(StorageResponse::Bytes)
            }

            StorageRequest::ReadTableNames => sm
                .list_table_names()
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),
        }
    })
}
