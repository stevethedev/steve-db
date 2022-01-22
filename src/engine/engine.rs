use crate::compiler;
use crate::executor;
use crate::storage::{
    MemoryManager, StorageManager, StorageReceiver, StorageRequest, StorageResponse,
};
use std::sync::mpsc::{Receiver, RecvError};

pub fn run_query<TStorageRequester>(storage_req: TStorageRequester, query: String)
where
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
{
    let instructions = match compiler::compile(query) {
        Ok(instr) => instr,
        Err(err) => {
            eprintln!("{}", err);
            return;
        }
    };

    match executor::run(storage_req, instructions) {
        Ok(Some((fields, values))) => {
            println!("{:?}", fields);
            values.iter().for_each(|v| println!("{:?}", v));
        }
        Ok(None) => {
            println!("No results");
        }
        Err(err) => {
            eprintln!("Error: {:?}", err);
        }
    };
}
