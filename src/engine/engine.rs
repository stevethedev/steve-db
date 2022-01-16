use crate::compiler;
use crate::executor;
use crate::storage::{MemoryManager, StorageManager};

pub fn run_query<S>(storage_mgr: &mut S, query: String)
where
    S: StorageManager,
{
    let instructions = compiler::compile(query).expect("UNWRAP THE INSTRUCTIONS");
    executor::run(storage_mgr, instructions);
}
