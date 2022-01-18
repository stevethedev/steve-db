use crate::compiler::{Command, Creatable};
use crate::data::{DataType, Field, Instruction};
use crate::executor::iterators::{
    RecordIterator, SimpleRecordIterator, UnionRecordIterator, UniversalRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::{Deserializable, Serializable};
use crate::storage::{
    start_workers, Error as StorageError, StorageManager, StorageReceiver, StorageRequest,
    StorageResponse,
};
use crate::MemoryManager;
use std::sync::mpsc::{Receiver, RecvError};

#[derive(Debug, PartialEq)]
pub enum Error {
    RecvError(RecvError),
    StorageError(StorageError),
    Invalid(String),
}

fn flatten_result<T>(result: Result<Result<T, StorageError>, RecvError>) -> Result<T, Error> {
    result
        .map_err(Error::RecvError)
        .and_then(|outer| outer.map_err(Error::StorageError))
}

pub fn run<TStorageRequester>(
    storage_req: TStorageRequester,
    instructions: Vec<Instruction>,
) -> Result<(), Error>
where
    TStorageRequester: Fn(StorageRequest) -> StorageReceiver,
{
    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            Instruction::ShowDatabases => {
                let names = flatten_result(storage_req(StorageRequest::ReadDatabaseNames).recv())
                    .and_then(|result| match result {
                    StorageResponse::Bytes(bytes) => {
                        Ok(Vec::<String>::deserialize(&bytes).unwrap())
                    }
                    _ => Err(Error::Invalid("Unexpected response value".to_string())),
                })?;
                println!("{:?}", names);
            }
            Instruction::CreateDatabase(database, buffer) => {
                storage_req(StorageRequest::WriteDatabaseMetadata { database, buffer }).recv();
            }
            Instruction::ShowDatabase(database) => {
                let result = flatten_result(
                    storage_req(StorageRequest::ReadDatabaseMetadata { database }).recv(),
                )?;
                let result = match result {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => break,
                };
                println!("{:?}", result);
            }
            // ----------------------------------------------------------------
            Instruction::ShowTables => {
                let result = flatten_result(storage_req(StorageRequest::ReadTableNames).recv())?;
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };
                println!("{:?}", names);
            }
            Instruction::ShowTable(table) => {
                let result = flatten_result(
                    storage_req(StorageRequest::ReadTableMetadata { table }).recv(),
                )?;
                println!("{:?}", result);
            }
            Instruction::CreateTable(table, buffer) => {
                storage_req(StorageRequest::WriteTableMetadata { table, buffer });
            }

            Instruction::Put { fields, values } => {
                proc = proc.put(SimpleRecordIterator::create(fields, values));
            }

            Instruction::Write { table } => {
                let mut acc = None;
                proc = proc.take(&mut acc);
                let mut acc =
                    acc.ok_or(Error::Invalid("No accumulator on the stack".to_string()))?;
                for buffer in acc.collect::<Vec<_>>() {
                    flatten_result(
                        storage_req(StorageRequest::AddRecord {
                            table: table.clone(),
                            buffer,
                        })
                        .recv(),
                    )?;
                }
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

    Ok(())
}
