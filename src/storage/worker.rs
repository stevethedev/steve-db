use crate::serdes::Serializable;
use crate::storage::{Error, Result, StorageManager};
use crate::worker::{manage, WorkerSender};
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug, PartialEq)]
pub enum StorageRequest {
    WriteDatabaseMetadata {
        database: String,
        buffer: Vec<u8>,
    },
    ReadDatabaseMetadata {
        database: String,
    },
    ReadDatabaseNames,
    DropDatabase {
        database: String,
    },

    WriteTableMetadata {
        table: String,
        buffer: Vec<u8>,
    },
    ReadTableMetadata {
        table: String,
    },
    ReadTableNames,
    DropTable {
        table: String,
    },

    AddRecord {
        table: String,
        buffer: Vec<u8>,
    },
    UpdateRecord {
        table: String,
        cursor: usize,
        buffer: Vec<u8>,
    },
    ReadRecord {
        table: String,
        cursor: usize,
    },
    DeleteKey {
        table: String,
        cursor: usize,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum StorageResponse {
    Bytes(Vec<u8>),
    Empty,
}

pub type StorageWorkerSender = WorkerSender<StorageRequest, Result<StorageResponse>>;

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
    storage_manager: impl 'static + StorageManager + Send + Sync,
) -> (
    impl FnOnce() -> std::thread::Result<()>,
    StorageWorkerSender,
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

            StorageRequest::DropDatabase { database } => {
                sm.drop_database(&database).map(|_| StorageResponse::Empty)
            }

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

            StorageRequest::DropTable { table } => {
                sm.drop_table(&table).map(|_| StorageResponse::Empty)
            }

            StorageRequest::AddRecord { table, buffer } => sm
                .add_record(&table, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadRecord { table, cursor } => {
                sm.read_record(&table, cursor).map(StorageResponse::Bytes)
            }

            StorageRequest::UpdateRecord {
                table,
                cursor,
                buffer,
            } => sm
                .update_record(&table, cursor, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::DeleteKey { table, cursor } => sm
                .delete_record(&table, cursor)
                .map(|_| StorageResponse::Empty),
        }
    })
}
