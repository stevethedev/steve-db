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

    AddRecord { table: String, buffer: Vec<u8> },
    ReadRecord { table: String, cursor: usize },
    // ReadAtCursor { table: String, cursor: u128 },
}

#[derive(Debug, PartialEq)]
pub enum StorageResponse {
    Bytes(Vec<u8>),
    Empty,
}

pub type StorageReceiver = Receiver<Result<StorageResponse>>;

/// Launches a worker thread to handle the system I/O.
///
/// This is _basically_ the Actor Model. It may not be entirely necessary in
/// a project like this, but it solves two problems for this application:
///
///   1. *Multiple references.* This is a Rust program. The StorageManager
///      cannot share references to itself the same way that, say, a C++
///      Program could. I did not want to create a broker that handed out
///      pointers, so I moved the StorageManager into a thread and simulate
///      a microservice within the application. It solved the problem, and
///      didn't require any major re-scaffolding of the architecture.
///
///   2. *Concurrency.* Strictly speaking, concurrency isn't necessary in
///      a database. However, given the way I've chosen to structure the
///      RecordIterator types, this gave me a safe way to move I/O tasks
///      or other potentially-computationally-heavy jobs away from the
///      user-facing code.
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

            StorageRequest::AddRecord { table, buffer } => sm
                .add_record(&table, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadRecord { table, cursor } => {
                sm.read_record(&table, cursor).map(StorageResponse::Bytes)
            }
            // 
            // StorageRequest::ReadAtCursor { table, cursor } => sm
            //     .get_next_cursor(&table, cursor)
            //     .map(|results| match results {
            //         Some(bytes) => StorageResponse::Bytes(bytes),
            //         None => StorageResponse::Empty,
            //     }),
        }
    })
}
