use crate::data::PrimaryKey;
use crate::serdes::Serializable;
use crate::storage::{Error, Result, StorageManager};
use crate::worker::{manage, WorkerSender};
use std::sync::mpsc::Receiver;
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
    MoveTable {
        table: String,
        to: String,
    },

    RekeyTable {
        table: String,
        keymap: Vec<(PrimaryKey, PrimaryKey)>,
    },

    AddRecord {
        table: String,
        pkey: Option<Vec<u8>>,
        buffer: Vec<u8>,
    },
    UpdateRecord {
        table: String,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    },
    ReadFirstRecord {
        table: String,
    },
    ReadRecord {
        table: String,
        key: PrimaryKey,
    },
    ReadNextRecord {
        table: String,
        key: PrimaryKey,
    },
    DeleteKey {
        table: String,
        key: PrimaryKey,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum StorageResponse {
    Bytes(Vec<u8>),
    Empty,
    Record { key: PrimaryKey, bytes: Vec<u8> },
}

pub type StorageReceiver = Receiver<Result<StorageResponse>>;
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
            Err(_) => return Err(Error::Write),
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

            StorageRequest::MoveTable { table, to } => {
                sm.move_table(&table, &to).map(|_| StorageResponse::Empty)
            }

            StorageRequest::RekeyTable { table, keymap } => {
                sm.rekey(&table, keymap).map(|_| StorageResponse::Empty)
            }

            StorageRequest::AddRecord {
                table,
                pkey,
                buffer,
            } => sm
                .add_record(&table, pkey, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadFirstRecord { table } => {
                sm.read_first_record(&table).map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                })
            }
            StorageRequest::ReadNextRecord { table, key } => {
                sm.read_next_record(&table, &key).map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                })
            }
            StorageRequest::ReadRecord { table, key } => {
                sm.read_record(&table, &key).map(|x| match x {
                    Some(bytes) => StorageResponse::Record { key, bytes },
                    _ => StorageResponse::Empty,
                })
            }

            StorageRequest::UpdateRecord {
                table,
                old_key,
                new_key,
                buffer,
            } => sm
                .update_record(&table, old_key, new_key, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::DeleteKey { table, key } => sm
                .delete_record(&table, &key)
                .map(|_| StorageResponse::Empty),
        }
    })
}
