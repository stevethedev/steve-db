use crate::data::{
    deserialize_field_values, serialize_field_values, Expression, Field, Instruction, Table,
};
use crate::executor::algebra::check_filters;
use crate::executor::iterators::{
    AntijoinRecordIterator, CartesianRecordIterator, ProjectRecordIterator, ReadRecordIterator,
    Record, RecordIterator, SelectRecordIterator, SimpleRecordIterator, UnionRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::Deserializable;
use crate::storage::{Error as StorageError, StorageRequest, StorageResponse, StorageWorkerSender};
use std::sync::mpsc::RecvError;

#[derive(Debug, PartialEq)]
pub enum Error {
    Recv(RecvError),
    Storage(StorageError),
    Invalid(String),
    Runtime(String),
}

fn flatten_result<T>(result: Result<Result<T, StorageError>, RecvError>) -> Result<T, Error> {
    result
        .map_err(Error::Recv)
        .and_then(|outer| outer.map_err(Error::Storage))
}

pub type Response = (Vec<Field>, Vec<Record>);

pub fn run(
    storage: StorageWorkerSender,
    instructions: Vec<Instruction>,
) -> Result<Option<Response>, Error> {
    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            Instruction::Push => {
                proc = proc.push();
            }
            Instruction::Pop => {
                proc = proc.pop();
            }
            Instruction::Clone => {
                let mut target = None;

                proc = proc.pop().take(&mut target);

                let target = target.ok_or_else(|| {
                    Error::Runtime(String::from("Attempted to clone a nonexistent iterator"))
                })?;

                proc = proc.put(target.clone()).push().put(target.clone());
            }
            Instruction::Swap => {
                let mut first = None;
                let mut second = None;

                proc = proc.take(&mut first).pop().take(&mut second);

                let first = first.ok_or_else(|| {
                    Error::Runtime(String::from("Attempted to swap a nonexistent value"))
                })?;
                let second = second.ok_or_else(|| {
                    Error::Runtime(String::from("Attempted to swap a nonexistent value"))
                })?;

                proc = proc.put(first).push().put(second);
            }
            Instruction::Select { expression } => {
                let mut target = None;
                proc = proc.take(&mut target);
                let select = target
                    .and_then(|target| SelectRecordIterator::create(target, expression))
                    .ok_or_else(|| {
                        Error::Runtime(String::from("Attempted to read from a nonexistent stack"))
                    })?;
                proc = proc.put(select);
            }
            Instruction::Project { columns } => {
                let mut source = None;
                proc = proc.take(&mut source);
                let source = source.ok_or_else(|| {
                    Error::Runtime(String::from("Attempted to read from a nonexistent stack"))
                })?;
                proc = proc.put(ProjectRecordIterator::create(source, columns));
            }
            Instruction::Union => {
                let mut after = None;
                let mut before = None;

                proc = proc.take(&mut after).pop().take(&mut before);

                let after = after.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Attempted to read from a nonexistent iterator",
                    ))
                })?;
                let before = before.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Attempted to read from a nonexistent iterator",
                    ))
                })?;

                let union = UnionRecordIterator::create(before, after)
                    .ok_or_else(|| Error::Runtime(String::from("Could not create union")))?;

                proc = proc.put(union);
            }
            Instruction::CopyColumns => {
                let mut copy_from = None;
                let mut copy_into = None;

                proc = proc.take(&mut copy_into);
                proc = proc.pop();
                proc = proc.take(&mut copy_from);

                let copy_from = copy_from.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Attempted to read from a nonexistent iterator",
                    ))
                })?;
                let copy_into = copy_into.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Attempted to read from a nonexistent iterator",
                    ))
                })?;

                let fields = copy_from
                    .fields()
                    .iter()
                    .map(|field| field.name().to_string())
                    .collect();

                let copy_over = ProjectRecordIterator::create(copy_into, fields);

                proc = proc.put(copy_from);
                proc = proc.push();
                proc = proc.put(copy_over);
            }
            Instruction::Cross => {
                let mut left = None;
                let mut right = None;

                proc = proc.take(&mut right).pop().take(&mut left);

                let left = left.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Invalid cross-join execution missing left hand side",
                    ))
                })?;
                let right = right.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Invalid cross-join execution missing right hand side",
                    ))
                })?;

                proc = proc.put(CartesianRecordIterator::create(left, right));
            }
            Instruction::Antijoin { expression } => {
                let mut left = None;
                let mut right = None;

                proc = proc.take(&mut right).pop().take(&mut left);

                let left = left.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Invalid antijoin execution missing left hand side",
                    ))
                })?;
                let right = right.ok_or_else(|| {
                    Error::Runtime(String::from(
                        "Invalid antijoin execution missing right hand side",
                    ))
                })?;

                proc = proc.put(AntijoinRecordIterator::create(left, right, expression));
            }
            Instruction::Difference => {
                //     let mut left = None;
                //     let mut right = None;
                //
                //     proc = proc.take(&mut right);
                //     proc = proc.pop();
                //     proc = proc.take(&mut left);
                //
                //     let left = left.ok_or_else(|| {
                //         Error::Runtime(String::from(
                //             "Invalid cross-join execution missing left hand side",
                //         ))
                //     })?;
                //     let right = right.ok_or_else(|| {
                //         Error::Runtime(String::from(
                //             "Invalid cross-join execution missing right hand side",
                //         ))
                //     })?;
                //
                //     proc = proc.put(
                //         DifferenceRecordIterator::create(left, right)
                //             .ok_or_else(|| Error::Runtime(String::from(""))),
                //     );
            }
            Instruction::ShowDatabases => {
                let names = flatten_result(storage.send(StorageRequest::ReadDatabaseNames).recv())
                    .and_then(|result| match result {
                        StorageResponse::Bytes(bytes) => {
                            Ok(Vec::<String>::deserialize(&bytes).unwrap())
                        }
                        _ => Err(Error::Invalid("Unexpected response value".to_string())),
                    })?;
                println!("{:?}", names);
            }
            Instruction::CreateDatabase(database, buffer) => {
                flatten_result(
                    storage
                        .send(StorageRequest::WriteDatabaseMetadata { database, buffer })
                        .recv(),
                )?;
            }
            Instruction::ShowDatabase(database) => {
                let result = flatten_result(
                    storage
                        .send(StorageRequest::ReadDatabaseMetadata { database })
                        .recv(),
                )?;
                let result = match result {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => break,
                };
                println!("{:?}", result);
            }
            Instruction::DropDatabase(database) => {
                flatten_result(
                    storage
                        .send(StorageRequest::DropDatabase { database })
                        .recv(),
                )?;
            }
            // ----------------------------------------------------------------
            Instruction::ShowTables => {
                let result = flatten_result(storage.send(StorageRequest::ReadTableNames).recv())?;
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };
                println!("{:?}", names);
            }
            Instruction::ShowTable(table) => {
                let result = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableMetadata { table })
                        .recv(),
                )?;
                println!("{:?}", result);
            }
            Instruction::CreateTable(table, buffer) => {
                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata { table, buffer })
                        .recv(),
                )?;
            }
            Instruction::DropTable(table) => {
                flatten_result(storage.send(StorageRequest::DropTable { table }).recv())?;
            }

            Instruction::Put { table, values } => {
                let metadata = retrieve_metadata(&storage, table)?;
                let fields = metadata.fields().to_vec();
                proc = proc.put(SimpleRecordIterator::create(fields, vec![values]));
            }

            Instruction::Write { table } => {
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc =
                    acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))?;

                let metadata = retrieve_metadata(&storage, table.to_string())?;
                let fields = metadata.fields();

                // TODO: Transactions would help with this error-handling.
                acc.map(|record| serialize_field_values(fields, &record))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| Error::Runtime(String::from("Failed to encode records")))?
                    .into_iter()
                    .map(|buffer| {
                        flatten_result(
                            storage
                                .send(StorageRequest::AddRecord {
                                    table: table.clone(),
                                    buffer,
                                })
                                .recv(),
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            }

            Instruction::Read { table } => {
                let metadata_bytes = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableMetadata {
                            table: table.to_string(),
                        })
                        .recv(),
                )
                .map(|storage_response| match storage_response {
                    StorageResponse::Bytes(bytes) => Some(bytes),
                    StorageResponse::Empty => None,
                })
                .ok()
                .flatten()
                .ok_or_else(|| Error::Invalid(String::from("No such table")))?;

                let metadata = Table::deserialize(&metadata_bytes).map_err(|err| {
                    Error::Invalid(format!("Could not decode table metadata: {:?}", err))
                })?;

                proc = proc.put(ReadRecordIterator::create(
                    storage.clone(),
                    table,
                    metadata.fields().to_vec(),
                ));
            }

            Instruction::Delete { table, expression } => {
                delete_records(&storage, table, expression)?;
            }
        }
    }

    let mut acc = None;
    proc.take(&mut acc);

    Ok(acc.map(|acc| {
        let fields = acc.fields().to_vec();
        let values = acc.collect::<Vec<_>>();
        (fields, values)
    }))
}

/// Deletes records from the system.
fn delete_records(
    storage: &StorageWorkerSender,
    table: String,
    expression: Expression,
) -> Result<(), Error> {
    let metadata = flatten_result(
        storage
            .send(StorageRequest::ReadTableMetadata {
                table: table.to_string(),
            })
            .recv(),
    )?;
    let metadata = match metadata {
        StorageResponse::Bytes(bytes) => Table::deserialize(&bytes)
            .map_err(|err| Error::Runtime(format!("Deserialization error: {:?}", err)))?,
        _ => {
            return Err(Error::Invalid(format!(
                "Could not load metadata for {}",
                table
            )))
        }
    };
    let fields = metadata.fields();

    let mut cursor = 0;

    while let Ok(StorageResponse::Bytes(bytes)) = flatten_result(
        storage
            .send(StorageRequest::ReadRecord {
                table: table.to_string(),
                cursor,
            })
            .recv(),
    ) {
        let values = Vec::deserialize(&bytes)
            .map_err(|_| Error::Runtime("Deserialization error".to_string()))?;
        let record = match deserialize_field_values(fields, &values) {
            Some(record) => record,
            None => break,
        };
        if check_filters(fields, &record, &expression) {
            flatten_result(
                storage
                    .send(StorageRequest::DeleteKey {
                        table: table.to_string(),
                        cursor,
                    })
                    .recv(),
            )?;
            continue;
        }

        cursor += 1;
    }

    Ok(())
}

fn retrieve_metadata(storage: &StorageWorkerSender, table: String) -> Result<Table, Error> {
    let metadata_bytes = flatten_result(
        storage
            .send(StorageRequest::ReadTableMetadata { table })
            .recv(),
    )
    .map(|storage_response| match storage_response {
        StorageResponse::Bytes(bytes) => Some(bytes),
        StorageResponse::Empty => None,
    })?
    .ok_or_else(|| Error::Invalid(String::from("No such table")))?;

    Table::deserialize(&metadata_bytes)
        .map_err(|err| Error::Invalid(format!("Could not decode table metadata: {:?}", err)))
}
