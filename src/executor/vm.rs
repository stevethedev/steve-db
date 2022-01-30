use crate::data::{
    serialize_field_values, DataType, DataValue, Field, Instruction, PrimaryKey, Record, Table,
};
use crate::executor::iterators::{
    AntijoinRecordIterator, CartesianRecordIterator, DeleteRecordIterator, OverwriteRecordIterator,
    ProjectRecordIterator, ReadRecordIterator, RecordIterator, SelectRecordIterator,
    SimpleRecordIterator, UnionRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::{Deserializable, Serializable};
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
    database: String,
    instructions: Vec<Instruction>,
) -> Result<Option<Response>, Error> {
    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            Instruction::ShowRoles => {
                let roles = flatten_result(storage.send(StorageRequest::ShowRoles).recv()).map(
                    |roles| match roles {
                        StorageResponse::Bytes(bytes) => bytes,
                        _ => vec![],
                    },
                )?;

                let roles = Vec::<String>::deserialize(&roles)
                    .unwrap()
                    .into_iter()
                    .map(|role| (None, vec![DataValue::String(role)]))
                    .collect();
                let fields = vec![Field::create("Role".to_string(), DataType::Char(250))];

                proc = proc.put(SimpleRecordIterator::create(fields, roles));
            }
            Instruction::ShowRole { role } => {
                unimplemented!()
            }
            Instruction::CreateRole { role, password } => {
                flatten_result(
                    storage
                        .send(StorageRequest::CreateRole { role, password })
                        .recv(),
                )?;
            }
            Instruction::RenameRole { role, name } => {
                flatten_result(
                    storage
                        .send(StorageRequest::ChangeRoleName { role, name })
                        .recv(),
                )?;
            }
            Instruction::ChangeRolePassword { role, password } => {
                flatten_result(
                    storage
                        .send(StorageRequest::ChangeRolePassword { role, password })
                        .recv(),
                )?;
            }

            Instruction::DropRole { role } => {
                flatten_result(storage.send(StorageRequest::DropRole { role }).recv())?;
            }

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
            Instruction::CreateDatabase { database, buffer } => {
                flatten_result(
                    storage
                        .send(StorageRequest::WriteDatabaseMetadata { database, buffer })
                        .recv(),
                )?;
            }
            Instruction::ShowDatabase { database } => {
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
            Instruction::DropDatabase { database } => {
                flatten_result(
                    storage
                        .send(StorageRequest::DropDatabase { database })
                        .recv(),
                )?;
            }
            Instruction::Overwrite { fields, values } => {
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc =
                    acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))?;
                proc = proc.put(
                    OverwriteRecordIterator::create(acc, fields, values).ok_or_else(|| {
                        Error::Runtime(String::from("Could not overwrite field values"))
                    })?,
                );
            }
            // ----------------------------------------------------------------
            Instruction::ShowTables => {
                let result = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableNames {
                            database: database.clone(),
                        })
                        .recv(),
                )?;
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };
                println!("{:?}", names);
            }
            Instruction::ShowTable { table } => {
                let result = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableMetadata {
                            database: database.clone(),
                            table,
                        })
                        .recv(),
                )?;
                println!("{:?}", result);
            }
            Instruction::CreateTable { table, buffer } => {
                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata {
                            database: database.clone(),
                            table,
                            buffer,
                        })
                        .recv(),
                )?;
            }
            Instruction::DropTable { table } => {
                flatten_result(
                    storage
                        .send(StorageRequest::DropTable {
                            database: database.clone(),
                            table,
                        })
                        .recv(),
                )?;
            }

            Instruction::Put { table, values } => {
                let metadata = retrieve_metadata(&storage, database.clone(), table)?;
                let fields = metadata.fields().to_vec();
                proc = proc.put(SimpleRecordIterator::create(fields, vec![(None, values)]));
            }

            Instruction::Write { table } => {
                // TODO: Support updating records.
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc =
                    acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))?;

                let metadata = retrieve_metadata(&storage, database.clone(), table.to_string())?;
                let fields = metadata.fields();

                acc.map(|(cursor, record)| {
                    let pkey = serialize_pkey(&metadata, &record);
                    // Reject changes where the table expects a primary key but none is defined.
                    if pkey.is_none() && !metadata.primary_key().is_empty() {
                        return None;
                    }
                    serialize_field_values(fields, &record).map(|x| (cursor, pkey, x))
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| Error::Runtime(String::from("Failed to encode records")))?
                .into_iter()
                .map(|(cursor, pkey, buffer)| {
                    flatten_result(
                        storage
                            .send(match cursor {
                                Some(key) => StorageRequest::UpdateRecord {
                                    database: database.clone(),
                                    table: table.clone(),
                                    old_key: key,
                                    new_key: pkey,
                                    buffer,
                                },
                                None => StorageRequest::AddRecord {
                                    database: database.clone(),
                                    table: table.clone(),
                                    pkey,
                                    buffer,
                                },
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
                            database: database.clone(),
                            table: table.to_string(),
                        })
                        .recv(),
                )
                .map(|storage_response| match storage_response {
                    StorageResponse::Bytes(bytes) => Some(bytes),
                    _ => None,
                })
                .ok()
                .flatten()
                .ok_or_else(|| Error::Invalid(String::from("No such table")))?;

                let metadata = Table::deserialize(&metadata_bytes).map_err(|err| {
                    Error::Invalid(format!("Could not decode table metadata: {:?}", err))
                })?;

                proc = proc.put(ReadRecordIterator::create(
                    storage.clone(),
                    database.clone(),
                    table,
                    metadata.fields().to_vec(),
                ));
            }

            Instruction::Delete { table } => {
                let mut source = None;
                proc = proc.take(&mut source);
                let source = source.ok_or_else(|| {
                    Error::Runtime(String::from("Attempted to read from a nonexistent stack"))
                })?;

                proc = proc.put(DeleteRecordIterator::create(
                    storage.clone(),
                    database.clone(),
                    table,
                    source,
                ));
            }

            // ----
            Instruction::RenameTable { table, name } => {
                flatten_result(
                    storage
                        .send(StorageRequest::MoveTable {
                            database: database.clone(),
                            table,
                            to: name,
                        })
                        .recv(),
                )?;
            }
            Instruction::RenameTableField { table, field, to } => {
                let mut table_md = retrieve_metadata(&storage, database.clone(), table.clone())?;
                let target = table_md
                    .fields_mut()
                    .iter_mut()
                    .find(|x| x.name() == field)
                    .ok_or_else(|| {
                        Error::Invalid(format!("Column {}.{} does not exist", &table, &field))
                    })?;
                target.set_name(to);
                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata {
                            database: database.clone(),
                            table,
                            buffer: table_md.serialize(),
                        })
                        .recv(),
                )?;
            }
            Instruction::AddTableField { table, field } => {
                let mut table_md = retrieve_metadata(&storage, database.clone(), table.clone())?;
                table_md.fields_mut().push(field);
                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata {
                            database: database.clone(),
                            table,
                            buffer: table_md.serialize(),
                        })
                        .recv(),
                )?;
            }
            Instruction::SetTableKey { table, pkey } => {
                let mut table_md = retrieve_metadata(&storage, database.clone(), table.clone())?;

                if !table_md.primary_key().is_empty() && !pkey.is_empty() {
                    return Err(Error::Runtime(format!(
                        "Cannot define a new primary-key on {} without deleting the old one.",
                        table
                    )));
                }

                let fields = table_md.fields();
                let pkey = pkey
                    .into_iter()
                    .map(|field_name| {
                        fields.iter().enumerate().find_map(|(id, field)| {
                            if field.name() == field_name {
                                Some(id as u64)
                            } else {
                                None
                            }
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| {
                        Error::Runtime(String::from(
                            "Primary-key definition includes invalid field names",
                        ))
                    })?;

                let is_empty = pkey.is_empty();
                *table_md.primary_key_mut() = pkey;

                let keymap = ReadRecordIterator::create(
                    storage.clone(),
                    database.clone(),
                    table.clone(),
                    table_md.fields().to_vec(),
                )
                .enumerate()
                .map(|(index, (key, record))| {
                    key.and_then(|old_key| {
                        let new_key = if is_empty {
                            Some((index as u128).serialize())
                        } else {
                            serialize_pkey(&table_md, &record)
                        }?;
                        Some((old_key, new_key))
                    })
                })
                .collect::<Option<Vec<(_, _)>>>()
                .ok_or_else(|| Error::Invalid(format!("Could not rekey table {}", &table)))?;

                flatten_result(
                    storage
                        .send(StorageRequest::RekeyTable {
                            database: database.clone(),
                            table: table.clone(),
                            keymap,
                        })
                        .recv(),
                )?;

                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata {
                            database: database.clone(),
                            table,
                            buffer: table_md.serialize(),
                        })
                        .recv(),
                )?;
            }
            Instruction::DropColumn { table, column } => {
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc = acc.ok_or_else(|| {
                    Error::Runtime(format!("Table {} could not be loaded", table))
                })?;
                let fields = acc
                    .fields()
                    .iter()
                    .filter_map(|field| {
                        if field.name() != column {
                            Some(field.clone())
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();

                proc = proc.put(ProjectRecordIterator::create(
                    acc,
                    fields
                        .iter()
                        .map(|field| field.name().to_string())
                        .collect(),
                ));

                let mut table_md = retrieve_metadata(&storage, database.clone(), table.clone())?;
                // Ensure the selected fields aren't part of the key.
                if table_md.is_primary_key_column(&column) {
                    return Err(Error::Invalid(format!(
                        "Cannot remove primary key field {}.{}",
                        table, column
                    )));
                }

                *table_md.fields_mut() = fields;
                let buffer = table_md.serialize();
                flatten_result(
                    storage
                        .send(StorageRequest::WriteTableMetadata {
                            database: database.clone(),
                            table,
                            buffer,
                        })
                        .recv(),
                )?;
            }
            _ => unimplemented!(),
        }
    }

    let mut acc = None;
    proc.take(&mut acc);

    Ok(acc.map(|acc| {
        let fields = acc.fields().to_vec();
        let values = acc.map(|(_, record)| record).collect::<Vec<_>>();
        (fields, values)
    }))
}

fn serialize_pkey(metadata: &Table, record: &Record) -> Option<PrimaryKey> {
    let pkey = metadata.primary_key();

    if pkey.is_empty() {
        return None;
    }

    pkey.iter()
        .map(|&idx| match record.get(idx as usize) {
            Some(DataValue::Integer(int)) => Some(int.serialize()),
            Some(DataValue::String(str)) => Some(str.serialize()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(|x| x.serialize())
}

fn retrieve_metadata(
    storage: &StorageWorkerSender,
    database: String,
    table: String,
) -> Result<Table, Error> {
    let metadata_bytes = flatten_result(
        storage
            .send(StorageRequest::ReadTableMetadata { database, table })
            .recv(),
    )
    .map(|storage_response| match storage_response {
        StorageResponse::Bytes(bytes) => Some(bytes),
        _ => None,
    })?
    .ok_or_else(|| Error::Invalid(String::from("No such table")))?;

    Table::deserialize(&metadata_bytes)
        .map_err(|err| Error::Invalid(format!("Could not decode table metadata: {:?}", err)))
}
