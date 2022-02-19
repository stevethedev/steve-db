mod index_cache;
mod persistent;
mod types;
mod worker;

use index_cache::IndexCache;
pub use persistent::Persistent as PersistentStorageManager;
pub use types::{Error, Manager, Result, TableManager};
pub use worker::{
    start_workers, StorageReceiver, StorageRequest, StorageResponse, StorageWorkerSender,
};
