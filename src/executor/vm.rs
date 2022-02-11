use crate::data::{
    serialize_field_values, DataType, DataValue, Database, Field, Identifier, Instruction,
    Permission, PrimaryKey, QueryField, Record, Role, Table,
};
use crate::executor::iterators::{
    AntijoinRecordIterator, CartesianRecordIterator, ConvertRecordIterator, DeleteRecordIterator,
    DifferenceRecordIterator, IntersectRecordIterator, OverwriteRecordIterator,
    ProjectRecordIterator, ReadRecordIterator, RecordIterator, SelectRecordIterator,
    SimpleRecordIterator, UnionRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::{Deserializable, Serializable};
use crate::storage::{Error as StorageError, StorageRequest, StorageResponse, StorageWorkerSender};
use std::collections::HashMap;
use std::sync::mpsc::RecvError;

macro_rules! ensure_perms {
    ($e:expr) => {
        if !($e) {
            return Err(Error::AccessDenied);
        }
    };
}

macro_rules! to_query_fields {
    ($fields:expr, $table:expr) => {
        $fields
            .iter()
            .map(|field| {
                QueryField::new(
                    Identifier::Compound($table, field.name().to_string()),
                    field.data_type(),
                )
            })
            .collect()
    };
}

#[derive(Debug, PartialEq)]
pub enum Error {
    Recv(RecvError),
    Storage(StorageError),
    Invalid(String),
    Runtime(String),
    AccessDenied,
}

fn flatten_result<T>(result: Result<Result<T, StorageError>, RecvError>) -> Result<T, Error> {
    result
        .map_err(Error::Recv)
        .and_then(|outer| outer.map_err(Error::Storage))
}

pub type Response = (Vec<Field>, Vec<Record>);

macro_rules! take_accumulator {
    ($proc:ident) => {{
        let mut acc = None;
        $proc = $proc.take(&mut acc);
        acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))
    }};
}

macro_rules! pop_accumulator {
    ($proc: ident) => {
        $proc = $proc.pop()
    };
}

macro_rules! put_accumulator {
    ($proc:ident, $acc:expr) => {{
        $proc = $proc.put($acc)
    }};
}

pub fn run(
    storage: &StorageWorkerSender,
    user: &str,
    database: &str,
    instructions: Vec<Instruction>,
) -> Result<Option<Response>, Error> {
    let mut rollback = vec![];
    run_internal(storage, user, database, instructions, &mut rollback).map_err(|err| {
        run_internal(storage, user, database, rollback, &mut vec![]).ok();
        err
    })
}

fn run_internal(
    storage: &StorageWorkerSender,
    user: &str,
    database: &str,
    instructions: Vec<Instruction>,
    rollback: &mut Vec<Instruction>,
) -> Result<Option<Response>, Error> {
    macro_rules! load_perms {
        ($e:expr) => {
            flatten_result(storage.send($e).recv()).and_then(|s| match s {
                StorageResponse::Permissions { permissions } => Ok(permissions),
                _ => Err(Error::Runtime("Could not load permissions".to_string())),
            })
        };
    }

    macro_rules! set_perms {
        ($e:expr) => {
            flatten_result(storage.send($e).recv())
        };
    }

    let mut perm_cache = PermissionCache::new(storage.clone(), user.to_string());

    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            // --------------------------------------------------------------------------------------------------------
            // SUPERUSER CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::AlterSuperuser { is_grant, role } => {
                ensure_perms!(perm_cache.is_superuser());
                set_perms!(StorageRequest::SetSuperuser {
                    role,
                    is_superuser: is_grant,
                })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // GLOBAL PERMISSION CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::AlterGlobalRolePermission {
                is_grant,
                role,
                permission,
            } => {
                ensure_perms!(perm_cache.get_role_permission().grant());
                let perm =
                    load_perms!(StorageRequest::GetGlobalRolePermission { role: role.clone() })?;
                set_perms!(StorageRequest::SetGlobalRolePermission {
                    role,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    },
                })?;
            }
            Instruction::AlterGlobalDbPermission {
                is_grant,
                role,
                permission,
            } => {
                ensure_perms!(perm_cache.get_global_db_permission().grant());
                let perm = load_perms!(StorageRequest::GetGlobalDatabasePermission {
                    role: role.clone()
                })?;
                set_perms!(StorageRequest::SetGlobalDatabasePermission {
                    role,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    },
                })?;
            }
            Instruction::AlterGlobalTablePermission {
                is_grant,
                role,
                permission,
            } => {
                ensure_perms!(perm_cache.get_global_table_permission().grant());
                let perm =
                    load_perms!(StorageRequest::GetGlobalTablePermission { role: role.clone() })?;
                set_perms!(StorageRequest::SetGlobalTablePermission {
                    role,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    }
                })?;
            }
            Instruction::AlterGlobalRecordPermission {
                is_grant,
                role,
                permission,
            } => {
                ensure_perms!(perm_cache.get_global_record_permission().grant());
                let perm =
                    load_perms!(StorageRequest::GetGlobalRecordPermission { role: role.clone() })?;
                set_perms!(StorageRequest::SetGlobalRecordPermission {
                    role,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    }
                })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // DATABASE PERMISSION CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::AlterLocalDatabasePermission {
                is_grant,
                role,
                database: db,
                permission,
            } => {
                ensure_perms!(perm_cache.get_local_database_permission(&db).grant());
                let perm = load_perms!(StorageRequest::GetLocalDatabasePermission {
                    role: role.clone(),
                    database: db.clone()
                })?;
                set_perms!(StorageRequest::SetLocalDatabasePermission {
                    role,
                    database: db,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    }
                })?;
            }
            Instruction::AlterDatabaseTablePermission {
                is_grant,
                role,
                database,
                permission,
            } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).grant());
                let perm = load_perms!(StorageRequest::GetDbTablePermission {
                    role: role.clone(),
                    database: database.clone()
                })?;
                set_perms!(StorageRequest::SetDbTablePermission {
                    role,
                    database,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    }
                })?;
            }
            Instruction::AlterDbRecordPermission {
                is_grant,
                role,
                database,
                permission,
            } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).grant());
                let perm = load_perms!(StorageRequest::GetDbRecordPermission {
                    role: role.clone(),
                    database: database.clone(),
                })?;
                set_perms!(StorageRequest::SetDbRecordPermission {
                    role,
                    database,
                    permission: if is_grant {
                        permission + perm
                    } else {
                        permission - perm
                    },
                })?;
            }
            Instruction::AlterLocalTablePermission {
                is_grant,
                role,
                database: db_opt,
                table,
                permission,
            } => {
                let database = db_opt.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
                let perms = load_perms!(StorageRequest::GetLocalTablePermission {
                    role: role.clone(),
                    table: table.clone(),
                    database: database.clone(),
                })?;
                set_perms!(StorageRequest::SetLocalTablePermission {
                    role,
                    database,
                    table,
                    permission: if is_grant {
                        permission + perms
                    } else {
                        permission - perms
                    },
                })?;
            }
            Instruction::AlterTableRecordPermission {
                is_grant,
                role,
                database: db_opt,
                table,
                permission,
            } => {
                let database = db_opt.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .grant());
                let perms = load_perms!(StorageRequest::GetDbTableRecordPermission {
                    role: role.clone(),
                    database: database.clone(),
                    table: table.clone()
                })?;
                set_perms!(StorageRequest::SetDbTableRecordPermission {
                    role,
                    database,
                    table,
                    permission: if is_grant {
                        permission + perms
                    } else {
                        permission - perms
                    },
                })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // ROLE CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::CreateRole { role } => {
                ensure_perms!(perm_cache.get_role_permission().create());
                flatten_result(storage.send(StorageRequest::CreateRole { role }).recv())?;
            }

            Instruction::ShowRoles => {
                ensure_perms!(perm_cache.get_role_permission().read());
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
                let fields = vec![QueryField::new(
                    Identifier::Simple("Role".to_string()),
                    DataType::Char(250),
                )];

                proc = proc.put(SimpleRecordIterator::create(fields, roles));
            }

            Instruction::ShowRole { role } => {
                ensure_perms!(role == user || perm_cache.get_role_permission().read());
                let bytes = flatten_result(
                    storage
                        .send(StorageRequest::GetRoleMetadata { role })
                        .recv(),
                )
                .map(|response| match response {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => vec![],
                })?;
                let role = Role::deserialize(&bytes)
                    .map_err(|err| Error::Runtime(format!("{:?}", err)))?;

                let (fields, records) = role.get_pseudo_table();

                proc = proc.put(SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameRole { role, name } => {
                ensure_perms!(perm_cache.is_superuser());
                flatten_result(
                    storage
                        .send(StorageRequest::ChangeRoleName { role, name })
                        .recv(),
                )?;
            }
            Instruction::ChangeRolePassword { role, password } => {
                ensure_perms!(role == user || perm_cache.is_superuser());
                flatten_result(
                    storage
                        .send(StorageRequest::ChangeRolePassword { role, password })
                        .recv(),
                )?;
            }
            Instruction::DropRole { role } => {
                ensure_perms!(perm_cache.get_role_permission().delete());
                flatten_result(storage.send(StorageRequest::DropRole { role }).recv())?;
            }

            // --------------------------------------------------------------------------------------------------------
            // DATABASE CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::CreateDatabase { database, buffer } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).create());
                let response = flatten_result(
                    storage
                        .send(StorageRequest::ReadDatabaseMetadata {
                            database: database.clone(),
                        })
                        .recv(),
                );
                if response.is_ok() {
                    return Err(Error::Runtime(format!(
                        "Database {} already exists",
                        database
                    )));
                }
                flatten_result(
                    storage
                        .send(StorageRequest::WriteDatabaseMetadata { database, buffer })
                        .recv(),
                )?;
            }
            Instruction::ShowDatabases => {
                ensure_perms!(perm_cache.get_global_db_permission().read());
                let names = flatten_result(storage.send(StorageRequest::ReadDatabaseNames).recv())
                    .and_then(|result| match result {
                        StorageResponse::Bytes(bytes) => {
                            Ok(Vec::<String>::deserialize(&bytes).unwrap())
                        }
                        _ => Err(Error::Invalid("Unexpected response value".to_string())),
                    })?;

                let names = names
                    .into_iter()
                    .map(|name| (None, vec![DataValue::String(name)]))
                    .collect();
                let fields = vec![QueryField::new(
                    Identifier::Simple("Database".to_string()),
                    DataType::Char(250),
                )];

                proc = proc.put(SimpleRecordIterator::create(fields, names));
            }
            Instruction::ShowDatabase { database } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).read());
                let bytes = flatten_result(
                    storage
                        .send(StorageRequest::ReadDatabaseMetadata { database })
                        .recv(),
                )
                .map(|result| match result {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => vec![],
                })?;

                let database = Database::deserialize(&bytes)
                    .map_err(|err| Error::Runtime(format!("{:?}", err)))?;

                let (fields, records) = database.get_pseudo_table();

                proc = proc.put(SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameDatabase { database, name } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).update());
                flatten_result(
                    storage
                        .send(StorageRequest::RenameDatabase { database, name })
                        .recv(),
                )?;
            }
            Instruction::DropDatabase { database } => {
                ensure_perms!(perm_cache.get_local_database_permission(&database).delete());
                flatten_result(
                    storage
                        .send(StorageRequest::DropDatabase { database })
                        .recv(),
                )?;
            }

            // --------------------------------------------------------------------------------------------------------
            // TABLE CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::StageIndex {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                rollback.push(Instruction::RejectStagedIndex {
                    database: Some(database.clone()),
                    table: table.clone(),
                });
                flatten_result(
                    storage
                        .send(StorageRequest::StageIndex { database, table })
                        .recv(),
                )?;
            }
            Instruction::AcceptStagedIndex {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                flatten_result(
                    storage
                        .send(StorageRequest::AcceptIndex { database, table })
                        .recv(),
                )?;
            }
            Instruction::RejectStagedIndex {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                flatten_result(
                    storage
                        .send(StorageRequest::RejectIndex { database, table })
                        .recv(),
                )?;
            }
            Instruction::StageMetadata {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                rollback.push(Instruction::RejectStagedMetadata {
                    database: Some(database.clone()),
                    table: table.clone(),
                });
                flatten_result(
                    storage
                        .send(StorageRequest::StageTableMetadata { database, table })
                        .recv(),
                )?;
            }
            Instruction::AcceptStagedMetadata {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                flatten_result(
                    storage
                        .send(StorageRequest::AcceptTableMetadata { database, table })
                        .recv(),
                )?;
            }
            Instruction::RejectStagedMetadata {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                flatten_result(
                    storage
                        .send(StorageRequest::RejectTableMetadata { database, table })
                        .recv(),
                )?;
            }

            Instruction::CreateTable {
                database: db_name,
                table,
                buffer,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache.get_db_table_permission(&database).create());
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
            Instruction::ShowTables => {
                ensure_perms!(perm_cache.get_db_table_permission(database).read());
                let result = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableNames {
                            database: database.to_string(),
                        })
                        .recv(),
                )?;
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes).unwrap(),
                    _ => break,
                };

                let names = names
                    .into_iter()
                    .map(|name| (None, vec![DataValue::String(name)]))
                    .collect();
                let fields = vec![QueryField::new(
                    Identifier::Simple("Table".to_string()),
                    DataType::Char(250),
                )];

                proc = proc.put(SimpleRecordIterator::create(fields, names));
            }
            Instruction::ShowTable {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .read());
                let bytes = flatten_result(
                    storage
                        .send(StorageRequest::ReadTableMetadata {
                            database: database.clone(),
                            table,
                        })
                        .recv(),
                )
                .map(|result| match result {
                    StorageResponse::Bytes(bytes) => bytes,
                    _ => vec![],
                })?;

                let table = Table::deserialize(&bytes)
                    .map_err(|err| Error::Runtime(format!("{:?}", err)))?;

                let (fields, records) = table.get_pseudo_table();

                proc = proc.put(SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameTable {
                database: db_name,
                table,
                name,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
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
            Instruction::RenameTableField {
                database: db_name,
                table,
                field,
                to,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
                let mut table_md = retrieve_metadata(storage, database.clone(), table.clone())?;
                let target = table_md
                    .fields_mut()
                    .iter_mut()
                    .find(|x| x.name() == field)
                    .ok_or_else(|| {
                        Error::Invalid(format!("Column {}.{} does not exist", &table, &field))
                    })?;
                target.set_name(to);
                update_metadata(storage, database, table, &mut table_md)?;
            }
            Instruction::AlterFieldType {
                database: db_name,
                table,
                column,
                data_type,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());

                let mut table_md = retrieve_metadata(storage, database.clone(), table.clone())?;
                let found = table_md
                    .fields_mut()
                    .iter_mut()
                    .find(|field| field.name() == column)
                    .ok_or_else(|| {
                        Error::Invalid(format!("Column {}.{} does not exist", &table, &column))
                    })?;
                found.set_data_type(data_type);
                update_metadata(storage, database.clone(), table.clone(), &mut table_md)?;

                let acc = take_accumulator!(proc)?;

                let identifier = Identifier::Compound(table.clone(), column.clone());
                let fields = acc
                    .fields()
                    .iter()
                    .map(|field| {
                        let mut field = field.clone();
                        if field.identifier() == &identifier {
                            field.set_data_type(data_type);
                        }
                        field
                    })
                    .collect::<Vec<_>>();

                put_accumulator!(proc, ConvertRecordIterator::create(acc, fields));
            }
            Instruction::AddTableField {
                database: db_name,
                table,
                field,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
                let mut table_md = retrieve_metadata(storage, database.clone(), table.clone())?;
                table_md.fields_mut().push(field);
                update_metadata(storage, database, table, &mut table_md)?;
            }
            Instruction::SetTableKey {
                database: db_name,
                table,
                pkey,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
                let mut table_md = retrieve_metadata(storage, database.clone(), table.clone())?;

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
                let fields = to_query_fields!(table_md.fields(), table.clone());

                let keymap = ReadRecordIterator::create(
                    storage.clone(),
                    database.clone(),
                    table.clone(),
                    fields,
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
                update_metadata(storage, database, table, &mut table_md)?;
            }
            Instruction::DropColumn {
                database: db_name,
                table,
                column,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .update());
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc = acc.ok_or_else(|| {
                    Error::Runtime(format!("Table {} could not be loaded", table))
                })?;
                let fields = acc
                    .fields()
                    .iter()
                    .filter_map(|field| {
                        if field.identifier()
                            == &Identifier::Compound(table.clone(), column.clone())
                        {
                            None
                        } else {
                            Some(field.clone())
                        }
                    })
                    .collect::<Vec<_>>();

                proc = proc.put(ProjectRecordIterator::create(
                    acc,
                    fields
                        .iter()
                        .map(|field| field.identifier().clone())
                        .collect(),
                ));

                let mut table_md = retrieve_metadata(storage, database.clone(), table.clone())?;
                // Ensure the selected fields aren't part of the key.
                if table_md.is_primary_key_column(&column) {
                    return Err(Error::Invalid(format!(
                        "Cannot remove primary key field {}.{}",
                        table, column
                    )));
                }

                *table_md.fields_mut() = fields
                    .iter()
                    .map(|query_field| {
                        Field::create(
                            match query_field.identifier() {
                                Identifier::Simple(x) | Identifier::Compound(_, x) => x.clone(),
                            },
                            query_field.data_type(),
                        )
                    })
                    .collect();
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
            Instruction::DropTable {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_local_table_permission(&database, &table)
                    .delete());
                flatten_result(
                    storage
                        .send(StorageRequest::DropTable {
                            database: database.clone(),
                            table,
                        })
                        .recv(),
                )?;
            }

            // --------------------------------------------------------------------------------------------------------
            // RECORD CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::Write {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc =
                    acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))?;

                let metadata = retrieve_metadata(storage, database.clone(), table.to_string())?;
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
                            .send(if let Some(key) = cursor {
                                ensure_perms!(perm_cache
                                    .get_table_record_permission(&database, &table)
                                    .update());
                                StorageRequest::UpdateRecord {
                                    database: database.clone(),
                                    table: table.clone(),
                                    old_key: key,
                                    new_key: pkey,
                                    buffer,
                                }
                            } else {
                                ensure_perms!(perm_cache
                                    .get_table_record_permission(&database, &table)
                                    .create());
                                StorageRequest::AddRecord {
                                    database: database.clone(),
                                    table: table.clone(),
                                    pkey,
                                    buffer,
                                }
                            })
                            .recv(),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            }

            Instruction::Read {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_table_record_permission(&database, &table)
                    .read());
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

                let fields = to_query_fields!(metadata.fields(), table.clone());

                proc = proc.put(ReadRecordIterator::create(
                    storage.clone(),
                    database.clone(),
                    table,
                    fields,
                ));
            }

            Instruction::Delete {
                database: db_name,
                table,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                ensure_perms!(perm_cache
                    .get_table_record_permission(&database, &table)
                    .delete());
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

            // --------------------------------------------------------------------------------------------------------
            // VM PROCESSOR OPERATIONS
            // --------------------------------------------------------------------------------------------------------
            Instruction::Put {
                database: db_name,
                table,
                values,
            } => {
                let database = db_name.unwrap_or_else(|| database.to_string());
                let metadata = retrieve_metadata(storage, database.clone(), table.clone())?;
                let fields = to_query_fields!(metadata.fields(), table.clone());
                proc = proc.put(SimpleRecordIterator::create(fields, vec![(None, values)]));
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

            // --------------------------------------------------------------------------------------------------------
            // VM RECORDSET OPERATIONS
            // --------------------------------------------------------------------------------------------------------
            Instruction::Select { expression } => {
                let mut target = None;
                proc = proc.take(&mut target);
                let select = target
                    .map(|target| SelectRecordIterator::create(target, expression))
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
            Instruction::Intersect => {
                let first = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let second = take_accumulator!(proc)?;

                let intersect = IntersectRecordIterator::create(first, second)
                    .ok_or_else(|| Error::Runtime(String::from("Could not create intersection")))?;

                put_accumulator!(proc, intersect);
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
                    .map(|field| field.identifier().clone())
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
                let mut left = None;
                let mut right = None;

                proc = proc.take(&mut right);
                proc = proc.pop();
                proc = proc.take(&mut left);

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

                proc = proc.put(
                    DifferenceRecordIterator::create(left, right)
                        .ok_or_else(|| Error::Runtime(String::from("")))?,
                );
            }
            Instruction::Overwrite { fields, values } => {
                let fields = fields
                    .into_iter()
                    .map(Identifier::Simple)
                    .collect::<Vec<_>>();
                let mut acc = None;
                proc = proc.take(&mut acc);
                let acc =
                    acc.ok_or_else(|| Error::Invalid("No accumulator on the stack".to_string()))?;
                proc = proc.put(OverwriteRecordIterator::create(acc, &fields, &values));
            }
        }
    }

    let mut acc = None;
    proc.take(&mut acc);

    Ok(acc.map(|acc| {
        // TODO: Use the least-specific field-name possible.
        let fields = acc
            .fields()
            .iter()
            .map(|field| Field::create(format!("{}", field.identifier()), field.data_type()))
            .collect();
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

fn update_metadata(
    storage: &StorageWorkerSender,
    database: String,
    table: String,
    metadata: &mut Table,
) -> Result<(), Error> {
    metadata.update();
    create_metadata(storage, database, table, metadata)
}

fn create_metadata(
    storage: &StorageWorkerSender,
    database: String,
    table: String,
    metadata: &Table,
) -> Result<(), Error> {
    flatten_result(
        storage
            .send(StorageRequest::WriteTableMetadata {
                database,
                table,
                buffer: metadata.serialize(),
            })
            .recv(),
    )?;

    Ok(())
}

struct PermissionCache {
    storage: StorageWorkerSender,
    role: String,
    is_superuser: bool,
    cache: HashMap<String, Permission>,
}

impl PermissionCache {
    pub fn new(storage: StorageWorkerSender, role: String) -> Self {
        let is_superuser = flatten_result(
            storage
                .send(StorageRequest::GetRoleIsSuperuser { role: role.clone() })
                .recv(),
        )
        .map(|x| matches!(x, StorageResponse::Success))
        .unwrap_or(false);

        Self {
            storage,
            role,
            is_superuser,
            cache: HashMap::new(),
        }
    }

    pub const fn is_superuser(&self) -> bool {
        self.is_superuser
    }

    fn dispatch(&mut self, request: StorageRequest) -> Permission {
        if self.is_superuser {
            return Permission::full();
        }

        let key = format!("{:?}", request);

        if let Some(&x) = self.cache.get(&key) {
            return x;
        }

        let p = flatten_result(self.storage.send(request).recv())
            .map(|x| match x {
                StorageResponse::Permissions { permissions } => permissions,
                _ => Permission::default(),
            })
            .unwrap_or_default();

        self.cache.insert(key, p);

        p
    }

    pub fn get_role_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalRolePermission {
            role: self.role.clone(),
        })
    }

    pub fn get_global_record_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalRecordPermission {
            role: self.role.clone(),
        })
    }

    pub fn get_db_record_permission(&mut self, database: &str) -> Permission {
        self.get_global_record_permission()
            + self.dispatch(StorageRequest::GetDbRecordPermission {
                role: self.role.clone(),
                database: database.to_string(),
            })
    }

    pub fn get_table_record_permission(&mut self, database: &str, table: &str) -> Permission {
        self.get_db_record_permission(database)
            + self.dispatch(StorageRequest::GetDbTableRecordPermission {
                role: self.role.clone(),
                database: database.to_string(),
                table: table.to_string(),
            })
    }

    pub fn get_global_db_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalDatabasePermission {
            role: self.role.clone(),
        })
    }

    pub fn get_local_database_permission(&mut self, database: &str) -> Permission {
        self.get_global_db_permission()
            + self.dispatch(StorageRequest::GetLocalDatabasePermission {
                role: self.role.clone(),
                database: database.to_string(),
            })
    }

    pub fn get_global_table_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalDatabasePermission {
            role: self.role.clone(),
        })
    }

    pub fn get_db_table_permission(&mut self, database: &str) -> Permission {
        self.get_global_table_permission()
            + self.dispatch(StorageRequest::GetDbTablePermission {
                role: self.role.clone(),
                database: database.to_string(),
            })
    }

    pub fn get_local_table_permission(&mut self, database: &str, table: &str) -> Permission {
        self.get_db_table_permission(database)
            + self.dispatch(StorageRequest::GetLocalTablePermission {
                role: self.role.clone(),
                database: database.to_string(),
                table: table.to_string(),
            })
    }
}
