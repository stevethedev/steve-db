use crate::compiler::{Command, Creatable};
use crate::data::{DataType, Field, Instruction};
use crate::executor::iterators::{
    RecordIterator, SimpleRecordIterator, UnionRecordIterator, UniversalRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::{Deserializable, Serializable};
use crate::storage::{
    start_workers, StorageManager, StorageReceiver, StorageRequest, StorageResponse,
};
use crate::MemoryManager;
use std::sync::mpsc::{Receiver, RecvError};

pub fn run<TStorageRequester>(storage_req: TStorageRequester, instructions: Vec<Instruction>)
where
    TStorageRequester: Fn(StorageRequest) -> StorageReceiver,
{
    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            Instruction::ShowDatabases => {
                let result = storage_req(StorageRequest::ReadDatabaseNames)
                    .recv()
                    .unwrap()
                    .unwrap();
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };
                println!("{:?}", names);
            }
            Instruction::CreateDatabase(database, buffer) => {
                storage_req(StorageRequest::WriteDatabaseMetadata { database, buffer }).recv();
            }
            Instruction::ShowDatabase(database) => {
                let result = storage_req(StorageRequest::ReadDatabaseMetadata { database })
                    .recv()
                    .unwrap()
                    .unwrap();
                let result = match result {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => break,
                };
                println!("{:?}", result);
            }
            // ----------------------------------------------------------------
            Instruction::ShowTables => {
                let result = storage_req(StorageRequest::ReadTableNames)
                    .recv()
                    .unwrap()
                    .unwrap();
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };
                println!("{:?}", names);
            }
            Instruction::ShowTable(table) => {
                let result = storage_req(StorageRequest::ReadTableMetadata { table })
                    .recv()
                    .unwrap()
                    .unwrap();
                println!("{:?}", result);
            }
            Instruction::CreateTable(table, buffer) => {
                storage_req(StorageRequest::WriteTableMetadata { table, buffer });
            }
            Instruction::Read { table } => {
                // data = data.put(SimpleRecordIterator::new());
                // data = data.push();
                //
                // data = data.put(SimpleRecordIterator::new());
                // data = data.push();
                //
                // let mut left = None;
                // data = data.pop();
                // data = data.take(&mut left);
                //
                // let mut right = None;
                // data = data.pop();
                // data = data.take(&mut right);
                //
                // let new = UnionRecordIterator::create(left.unwrap(), right.unwrap()).unwrap();
                // data = data.put(new);
                //
                // let mut value = None;
                // data = data.take(&mut value);
                //
                // println!("{:?}", value.unwrap().collect::<Vec<_>>())
            }
            _ => unimplemented!(),
        }
    }
}
