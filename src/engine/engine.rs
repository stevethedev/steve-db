use crate::compiler;
use crate::executor;
use crate::storage::{
    MemoryManager, StorageManager, StorageReceiver, StorageRequest, StorageResponse,
};
use std::sync::mpsc::{Receiver, RecvError};

pub fn run_query<TStorageRequester>(storage_req: TStorageRequester, query: String)
where
    TStorageRequester: Fn(StorageRequest) -> StorageReceiver,
{
    let instructions = compiler::compile(query).expect("UNWRAP THE INSTRUCTIONS");
    executor::run(storage_req, instructions);
}
