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

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Error {
    Recv(RecvError),
    Storage(StorageError),
    Invalid(String),
    Runtime(String),
    AccessDenied,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Recv(err) => write!(f, "{}", err),
            Self::Storage(err) => write!(f, "{}", err),
            Self::Invalid(str) => write!(f, "Validation Error: {}", str),
            Self::Runtime(str) => write!(f, "Runtime Error: {}", str),
            Self::AccessDenied => write!(f, "Access Denied"),
        }
    }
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

macro_rules! push_accumulator {
    ($proc:ident) => {{
        $proc = $proc.push()
    }};
}

macro_rules! storage_request {
    ($storage:ident, $payload: expr) => {{
        flatten_result($storage.send($payload).recv())
    }};
}

macro_rules! storage_request_bytes {
    ($storage:ident, $payload:expr) => {{
        storage_request!($storage, $payload).map(|response| match response {
            StorageResponse::Bytes(bytes) => bytes,
            _ => vec![],
        })
    }};
}

macro_rules! storage_request_perms {
    ($storage:ident, $payload:expr) => {{
        storage_request!($storage, $payload).and_then(|x| match x {
            StorageResponse::PermissionList { list } => Ok(list),
            _ => Err(Error::Runtime(String::from(
                "Could not load permission list",
            ))),
        })
    }};
}

macro_rules! storage_request_db_id {
    ($storage:ident, $name:expr) => {{
        storage_request!(
            $storage,
            StorageRequest::GetDatabaseId {
                database: $name.to_string()
            }
        )
        .and_then(|x| match x {
            StorageResponse::DatabaseId { id } => Ok(id),
            _ => Err(Error::Runtime(format!("Could not load database {}", $name))),
        })
    }};

    ($storage:ident, $fallback:expr, $name:expr) => {{
        if let Some(db_name) = $name {
            storage_request_db_id!($storage, db_name)
        } else {
            Ok($fallback)
        }
    }};
}

macro_rules! storage_request_table_id {
    ($storage:ident, $db_id:expr, $name:expr) => {{
        storage_request!(
            $storage,
            StorageRequest::GetTableId {
                database_id: $db_id,
                table: $name.to_string()
            }
        )
        .and_then(|x| match x {
            StorageResponse::TableId { id } => Ok(id),
            _ => Err(Error::Runtime(format!("Could not load table {}", $name))),
        })
    }};
}

macro_rules! list_grants {
    ($proc:ident, $perms:expr) => {
        put_accumulator!(
            $proc,
            SimpleRecordIterator::create(
                vec![
                    QueryField::new(Identifier::Simple("role".to_string()), DataType::Char(250)),
                    QueryField::new(Identifier::Simple("grant".to_string()), DataType::Char(250)),
                    QueryField::new(
                        Identifier::Simple("create".to_string()),
                        DataType::Char(250)
                    ),
                    QueryField::new(Identifier::Simple("read".to_string()), DataType::Char(250)),
                    QueryField::new(
                        Identifier::Simple("update".to_string()),
                        DataType::Char(250)
                    ),
                    QueryField::new(
                        Identifier::Simple("delete".to_string()),
                        DataType::Char(250)
                    )
                ],
                $perms
                    .into_iter()
                    .map(|(name, perm)| (
                        None,
                        vec![
                            DataValue::String(name),
                            DataValue::String(format!("{}", perm.grant())),
                            DataValue::String(format!("{}", perm.create())),
                            DataValue::String(format!("{}", perm.read())),
                            DataValue::String(format!("{}", perm.update())),
                            DataValue::String(format!("{}", perm.delete()))
                        ]
                    ))
                    .collect()
            )
        );
    };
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

    let current_db_id = storage_request_db_id!(storage, database)?;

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

            Instruction::ListGlobalRolePermission => {
                ensure_perms!(
                    perm_cache.get_role_permission().read()
                        && perm_cache.get_role_permission().grant()
                );
                let perms =
                    storage_request_perms!(storage, StorageRequest::ListGlobalRolePermission)?;
                list_grants!(proc, perms);
            }
            Instruction::ListGlobalDatabasePermission => {
                ensure_perms!(
                    perm_cache.get_role_permission().read()
                        && perm_cache.get_global_db_permission().grant()
                );
                let perms =
                    storage_request_perms!(storage, StorageRequest::ListGlobalDatabasePermission)?;
                list_grants!(proc, perms);
            }
            Instruction::ListGlobalTablePermission => {
                ensure_perms!(
                    perm_cache.get_role_permission().read()
                        && perm_cache.get_global_table_permission().grant()
                );
                let perms =
                    storage_request_perms!(storage, StorageRequest::ListGlobalTablePermission)?;
                list_grants!(proc, perms);
            }
            Instruction::ListGlobalRecordPermission => {
                ensure_perms!(
                    perm_cache.get_role_permission().read()
                        && perm_cache.get_global_record_permission().grant()
                );
                let perms =
                    storage_request_perms!(storage, StorageRequest::ListGlobalRecordPermission)?;
                list_grants!(proc, perms);
            }
            Instruction::ListDatabasePermission { database: db_name } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .grant());
                let perms = storage_request_perms!(
                    storage,
                    StorageRequest::ListDatabasePermission { database_id }
                )?;
                list_grants!(proc, perms);
            }
            Instruction::ListDatabaseTablePermission { database: db_name } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache.get_db_table_permission(database_id).grant());
                let perms = storage_request_perms!(
                    storage,
                    StorageRequest::ListDatabaseTablesPermission { database_id }
                )?;
                list_grants!(proc, perms);
            }
            Instruction::ListDatabaseRecordPermission { database: db_name } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache.get_db_record_permission(database_id).grant());
                let perms = storage_request_perms!(
                    storage,
                    StorageRequest::ListDatabaseRecordPermission { database_id }
                )?;
                list_grants!(proc, perms);
            }
            Instruction::ListTablePermission {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .grant());
                let perms = storage_request_perms!(
                    storage,
                    StorageRequest::ListDatabaseTablePermission { database_id, table }
                )?;
                list_grants!(proc, perms);
            }
            Instruction::ListDatabaseTableRecordPermission {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache
                    .get_table_record_permission(database_id, &table)
                    .grant());
                let perms = storage_request_perms!(
                    storage,
                    StorageRequest::ListDatabaseTableRecordPermission { database_id, table }
                )?;
                list_grants!(proc, perms);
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
                let database_id = storage_request_db_id!(storage, db)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .grant());
                let perm = load_perms!(StorageRequest::GetLocalDatabasePermission {
                    role: role.clone(),
                    database_id
                })?;
                set_perms!(StorageRequest::SetLocalDatabasePermission {
                    role,
                    database_id,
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
                let database_id = storage_request_db_id!(storage, database)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .grant());
                let perm = load_perms!(StorageRequest::GetDbTablePermission {
                    role: role.clone(),
                    database_id
                })?;
                set_perms!(StorageRequest::SetDbTablePermission {
                    role,
                    database_id,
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
                let database_id = storage_request_db_id!(storage, database)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .grant());
                let perm = load_perms!(StorageRequest::GetDbRecordPermission {
                    role: role.clone(),
                    database_id,
                })?;
                set_perms!(StorageRequest::SetDbRecordPermission {
                    role,
                    database_id,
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
                database: db_name,
                table,
                permission,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .grant());
                let perms = load_perms!(StorageRequest::GetLocalTablePermission {
                    role: role.clone(),
                    table: table.clone(),
                    database_id,
                })?;
                set_perms!(StorageRequest::SetLocalTablePermission {
                    role,
                    database_id,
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
                database: db_name,
                table,
                permission,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .grant());
                let perms = load_perms!(StorageRequest::GetDbTableRecordPermission {
                    role: role.clone(),
                    database_id,
                    table: table.clone()
                })?;
                set_perms!(StorageRequest::SetDbTableRecordPermission {
                    role,
                    database_id,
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
                storage_request!(storage, StorageRequest::CreateRole { role })?;
            }

            Instruction::ShowRoles => {
                ensure_perms!(perm_cache.get_role_permission().read());
                let roles = storage_request_bytes!(storage, StorageRequest::ShowRoles)?;
                let roles = Vec::<String>::deserialize(&roles)
                    .map_err(|err| Error::Runtime(err.to_string()))?
                    .into_iter()
                    .map(|role| (None, vec![DataValue::String(role)]))
                    .collect();
                let fields = vec![QueryField::new(
                    Identifier::Simple("Role".to_string()),
                    DataType::Char(250),
                )];

                put_accumulator!(proc, SimpleRecordIterator::create(fields, roles));
            }

            Instruction::ShowRole { role } => {
                ensure_perms!(role == user || perm_cache.get_role_permission().read());
                let bytes =
                    storage_request_bytes!(storage, StorageRequest::GetRoleMetadata { role })?;
                let role =
                    Role::deserialize(&bytes).map_err(|err| Error::Runtime(err.to_string()))?;
                let (fields, records) = role.get_pseudo_table();
                put_accumulator!(proc, SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameRole { role, name } => {
                ensure_perms!(perm_cache.is_superuser());
                storage_request!(storage, StorageRequest::ChangeRoleName { role, name })?;
            }
            Instruction::ChangeRolePassword { role, password } => {
                ensure_perms!(role == user || perm_cache.is_superuser());
                storage_request!(
                    storage,
                    StorageRequest::ChangeRolePassword { role, password }
                )?;
            }
            Instruction::DropRole { role } => {
                ensure_perms!(perm_cache.get_role_permission().delete());
                let is_superuser = storage_request!(
                    storage,
                    StorageRequest::GetRoleIsSuperuser { role: role.clone() }
                )
                .map(|x| matches!(x, StorageResponse::Success))?;
                if is_superuser || role == user {
                    return Err(Error::AccessDenied);
                }
                storage_request!(storage, StorageRequest::DropRole { role })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // DATABASE CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::CreateDatabase { database, buffer } => {
                ensure_perms!(perm_cache.get_global_db_permission().create());
                if storage_request_db_id!(storage, database).is_ok() {
                    return Err(Error::Runtime(format!(
                        "Database {} already exists",
                        database
                    )));
                }
                storage_request!(
                    storage,
                    StorageRequest::WriteDatabaseMetadata { database, buffer }
                )?;
            }
            Instruction::ShowDatabases => {
                ensure_perms!(perm_cache.get_global_db_permission().read());
                let names = storage_request!(storage, StorageRequest::ReadDatabaseNames).and_then(
                    |result| match result {
                        StorageResponse::Bytes(bytes) => Ok(Vec::<String>::deserialize(&bytes)
                            .map_err(|err| Error::Runtime(err.to_string()))?),
                        _ => Err(Error::Invalid("Unexpected response value".to_string())),
                    },
                )?;

                let names = names
                    .into_iter()
                    .map(|name| (None, vec![DataValue::String(name)]))
                    .collect();
                let fields = vec![QueryField::new(
                    Identifier::Simple("Database".to_string()),
                    DataType::Char(250),
                )];

                put_accumulator!(proc, SimpleRecordIterator::create(fields, names));
            }
            Instruction::ShowDatabase { database } => {
                let database_id = storage_request_db_id!(storage, database)?;
                ensure_perms!(perm_cache.get_local_database_permission(database_id).read());
                let bytes = storage_request_bytes!(
                    storage,
                    StorageRequest::ReadDatabaseMetadata { database_id }
                )?;
                let db_md =
                    Database::deserialize(&bytes).map_err(|err| Error::Runtime(err.to_string()))?;
                let (fields, records) = db_md.get_pseudo_table(database);
                put_accumulator!(proc, SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameDatabase { database, name } => {
                let database_id = storage_request_db_id!(storage, database)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .update());
                storage_request!(storage, StorageRequest::RenameDatabase { database, name })?;
            }
            Instruction::DropDatabase { database } => {
                let database_id = storage_request_db_id!(storage, database)?;
                ensure_perms!(perm_cache
                    .get_local_database_permission(database_id)
                    .delete());
                storage_request!(storage, StorageRequest::DropDatabase { database })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // TABLE CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::StageIndex {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                rollback.push(Instruction::RejectStagedIndex {
                    database: db_name,
                    table: table.clone(),
                });
                storage_request!(
                    storage,
                    StorageRequest::StageIndex {
                        database_id,
                        table_id
                    }
                )?;
            }
            Instruction::AcceptStagedIndex {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                storage_request!(
                    storage,
                    StorageRequest::AcceptIndex {
                        database_id,
                        table_id
                    }
                )?;
            }
            Instruction::RejectStagedIndex {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                storage_request!(
                    storage,
                    StorageRequest::RejectIndex {
                        database_id,
                        table_id
                    }
                )?;
            }
            Instruction::StageMetadata {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, &db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                rollback.push(Instruction::RejectStagedMetadata {
                    database: db_name,
                    table: table.clone(),
                });
                storage_request!(
                    storage,
                    StorageRequest::StageTableMetadata {
                        database_id,
                        table_id
                    }
                )?;
            }
            Instruction::AcceptStagedMetadata {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                storage_request!(
                    storage,
                    StorageRequest::AcceptTableMetadata {
                        database_id,
                        table_id
                    }
                )?;
            }
            Instruction::RejectStagedMetadata {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                storage_request!(
                    storage,
                    StorageRequest::RejectTableMetadata {
                        database_id,
                        table_id
                    }
                )?;
            }

            Instruction::CreateTable {
                database: db_name,
                table,
                buffer,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                ensure_perms!(perm_cache.get_db_table_permission(database_id).create());
                if storage_request_table_id!(storage, database_id, table).is_ok() {
                    return Err(Error::Runtime(format!("Table {} already exists!", table)));
                }
                storage_request!(
                    storage,
                    StorageRequest::WriteTableMetadata {
                        database_id,
                        table,
                        buffer,
                    }
                )?;
            }
            Instruction::ShowTables => {
                ensure_perms!(perm_cache.get_db_table_permission(current_db_id).read());
                let result = storage_request!(
                    storage,
                    StorageRequest::ReadTableNames {
                        database_id: current_db_id,
                    }
                )?;
                let names = match result {
                    StorageResponse::Bytes(bytes) => Vec::<String>::deserialize(&bytes)
                        .map_err(|err| Error::Runtime(err.to_string()))?,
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

                put_accumulator!(proc, SimpleRecordIterator::create(fields, names));
            }
            Instruction::ShowTable {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .read());
                let table = retrieve_metadata(storage, database_id, table_id)?;
                let (fields, records) = table.get_pseudo_table();
                put_accumulator!(proc, SimpleRecordIterator::create(fields, records));
            }
            Instruction::RenameTable {
                database: db_name,
                table,
                name,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());
                storage_request!(
                    storage,
                    StorageRequest::MoveTable {
                        database_id,
                        table,
                        to: name,
                    }
                )?;
            }
            Instruction::RenameTableField {
                database: db_name,
                table,
                field,
                to,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());
                let mut table_meta = retrieve_metadata(storage, database_id, table_id)?;
                if table_meta.get_field_by_name(&to).is_some() {
                    return Err(Error::Invalid(format!(
                        "Table {}.{} already has a column named {}",
                        database_id, table, to
                    )));
                }
                let found = table_meta.get_field_by_name_mut(&field).ok_or_else(|| {
                    Error::Invalid(format!(
                        "Table {}.{} does not have a column named {}",
                        database_id, &table, &field
                    ))
                })?;
                found.set_name(to);
                update_metadata(storage, database_id, table, &mut table_meta)?;
            }
            Instruction::AlterFieldType {
                database: db_name,
                table,
                field,
                data_type,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());

                let mut table_meta = retrieve_metadata(storage, database_id, table_id)?;
                let found = table_meta.get_field_by_name_mut(&field).ok_or_else(|| {
                    Error::Invalid(format!("Column {}.{} does not exist", &table, &field))
                })?;
                found.set_data_type(data_type);
                update_metadata(storage, database_id, table.clone(), &mut table_meta)?;

                let acc = take_accumulator!(proc)?;

                let identifier = Identifier::Compound(table.clone(), field.clone());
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
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());
                let mut table_meta = retrieve_metadata(storage, database_id, table_id)?;
                if table_meta.get_field_by_name(field.name()).is_some() {
                    return Err(Error::Invalid(format!(
                        "Table {}.{} already has a field named {}",
                        database,
                        table,
                        field.name()
                    )));
                }
                table_meta.fields_mut().push(field);
                update_metadata(storage, database_id, table, &mut table_meta)?;
            }
            Instruction::SetTableKey {
                database: db_name,
                table,
                pkey,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());
                let mut table_meta = retrieve_metadata(storage, database_id, table_id)?;

                if !table_meta.primary_key().is_empty() && !pkey.is_empty() {
                    return Err(Error::Runtime(format!(
                        "Cannot define a new primary-key on {} without deleting the old one.",
                        table
                    )));
                }

                let fields = table_meta.fields();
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
                *table_meta.primary_key_mut() = pkey;
                let fields = to_query_fields!(table_meta.fields(), table.clone());

                let keymap =
                    ReadRecordIterator::create(storage.clone(), database_id, table_id, fields)
                        .enumerate()
                        .map(|(index, (key, record))| {
                            key.and_then(|old_key| {
                                let new_key = if is_empty {
                                    Some((index as u128).serialize())
                                } else {
                                    serialize_pkey(&table_meta, &record)
                                }?;
                                Some((old_key, new_key))
                            })
                        })
                        .collect::<Option<Vec<(_, _)>>>()
                        .ok_or_else(|| {
                            Error::Invalid(format!("Could not rekey table {}", &table))
                        })?;

                storage_request!(
                    storage,
                    StorageRequest::RekeyTable {
                        database_id,
                        table_id,
                        keymap,
                    }
                )?;
                update_metadata(storage, database_id, table, &mut table_meta)?;
            }
            Instruction::DropColumn {
                database: db_name,
                table,
                column,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .update());
                let acc = take_accumulator!(proc)?;
                let mut found = false;
                let fields = acc
                    .fields()
                    .iter()
                    .filter_map(|field| {
                        if field.identifier()
                            == &Identifier::Compound(table.clone(), column.clone())
                        {
                            found = true;
                            None
                        } else {
                            Some(field.clone())
                        }
                    })
                    .collect::<Vec<_>>();
                if !found {
                    return Err(Error::Invalid(format!(
                        "The table {}.{} does not have a column named {}",
                        database, table, column
                    )));
                }
                let project_iter = ProjectRecordIterator::create(
                    acc,
                    fields
                        .iter()
                        .map(|field| field.identifier().clone())
                        .collect(),
                );
                put_accumulator!(proc, project_iter);

                let mut table_meta = retrieve_metadata(storage, database_id, table_id)?;
                // Ensure the selected fields aren't part of the key.
                if table_meta.is_primary_key_column(&column) {
                    return Err(Error::Invalid(format!(
                        "Cannot remove primary key field {}.{}",
                        table, column
                    )));
                }

                *table_meta.fields_mut() = fields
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
                let buffer = table_meta.serialize();
                storage_request!(
                    storage,
                    StorageRequest::WriteTableMetadata {
                        database_id,
                        table,
                        buffer,
                    }
                )?;
            }
            Instruction::DropTable {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                ensure_perms!(perm_cache
                    .get_local_table_permission(database_id, &table)
                    .delete());
                storage_request!(storage, StorageRequest::DropTable { database_id, table })?;
            }

            // --------------------------------------------------------------------------------------------------------
            // RECORD CRUD
            // --------------------------------------------------------------------------------------------------------
            Instruction::Write {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                let acc = take_accumulator!(proc)?;
                let metadata = retrieve_metadata(storage, database_id, table_id)?;
                let fields = metadata.fields();

                if acc.fields().len() != fields.len() {
                    return Err(Error::Runtime(String::from("Column count mismatch")));
                }

                let result = acc
                    .map(|(cursor, record)| {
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
                        storage_request!(
                            storage,
                            if let Some(key) = cursor {
                                ensure_perms!(perm_cache
                                    .get_table_record_permission(database_id, &table)
                                    .update());
                                StorageRequest::UpdateRecord {
                                    database_id,
                                    table_id,
                                    old_key: key,
                                    new_key: pkey,
                                    buffer,
                                }
                            } else {
                                ensure_perms!(perm_cache
                                    .get_table_record_permission(database_id, &table)
                                    .create());
                                StorageRequest::AddRecord {
                                    database_id,
                                    table_id,
                                    pkey,
                                    buffer,
                                }
                            }
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;

                put_accumulator!(
                    proc,
                    SimpleRecordIterator::create(
                        vec![QueryField::new(
                            Identifier::Simple(String::from("Records")),
                            DataType::Integer
                        )],
                        vec![(None, vec![DataValue::Integer(result.len() as i64)])]
                    )
                );
            }

            Instruction::Read {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_table_record_permission(database_id, &table)
                    .read());
                let metadata = retrieve_metadata(storage, database_id, table_id)?;
                let fields = to_query_fields!(metadata.fields(), table.clone());
                put_accumulator!(
                    proc,
                    ReadRecordIterator::create(storage.clone(), database_id, table_id, fields,)
                );
            }

            Instruction::Delete {
                database: db_name,
                table,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                ensure_perms!(perm_cache
                    .get_table_record_permission(database_id, &table)
                    .delete());
                let source = take_accumulator!(proc)?;
                put_accumulator!(
                    proc,
                    DeleteRecordIterator::create(storage.clone(), database_id, table_id, source,)
                );
            }

            // --------------------------------------------------------------------------------------------------------
            // VM PROCESSOR OPERATIONS
            // --------------------------------------------------------------------------------------------------------
            Instruction::Put {
                database: db_name,
                table,
                columns,
                values: base_values,
            } => {
                let database_id = storage_request_db_id!(storage, current_db_id, db_name)?;
                let table_id = storage_request_table_id!(storage, database_id, table)?;
                let metadata = retrieve_metadata(storage, database_id, table_id)?;
                let fields: Vec<QueryField> = to_query_fields!(metadata.fields(), table.clone());
                let values = match columns {
                    Some(cols) => {
                        let mut used_cols = 0;
                        let mut base_values = base_values;
                        let result = fields
                            .iter()
                            .map(|field| {
                                let idx = cols.iter().enumerate().find_map(|(i, col_name)| {
                                    if field.identifier().simple_string_eq(col_name.as_ref()) {
                                        used_cols += 1;
                                        Some(i)
                                    } else {
                                        None
                                    }
                                });
                                idx.map(|i| std::mem::replace(&mut base_values[i], DataValue::Null))
                                    .unwrap_or(DataValue::Null)
                            })
                            .collect::<Vec<_>>();

                        if cols.len() != used_cols {
                            return Err(Error::Runtime(String::from("Column mismatch")));
                        }

                        result
                    }
                    None => base_values,
                };
                put_accumulator!(
                    proc,
                    SimpleRecordIterator::create(fields, vec![(None, values)])
                );
            }
            Instruction::Push => {
                push_accumulator!(proc);
            }
            Instruction::Pop => {
                pop_accumulator!(proc);
            }
            Instruction::Clone => {
                pop_accumulator!(proc);
                let target = take_accumulator!(proc)?;
                put_accumulator!(proc, target.clone());
                push_accumulator!(proc);
                put_accumulator!(proc, target);
            }
            Instruction::Swap => {
                let first = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let second = take_accumulator!(proc)?;
                put_accumulator!(proc, first);
                push_accumulator!(proc);
                put_accumulator!(proc, second);
            }

            // --------------------------------------------------------------------------------------------------------
            // VM RECORDSET OPERATIONS
            // --------------------------------------------------------------------------------------------------------
            Instruction::Select { expression } => {
                let target = take_accumulator!(proc)?;
                put_accumulator!(proc, SelectRecordIterator::create(target, expression));
            }
            Instruction::Project { columns } => {
                let source = take_accumulator!(proc)?;
                put_accumulator!(proc, ProjectRecordIterator::create(source, columns));
            }
            Instruction::Union => {
                let after = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let before = take_accumulator!(proc)?;

                let union = UnionRecordIterator::create(before, after)
                    .ok_or_else(|| Error::Runtime(String::from("Could not create union")))?;

                put_accumulator!(proc, union);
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
                let copy_into = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let copy_from = take_accumulator!(proc)?;

                let fields = copy_from
                    .fields()
                    .iter()
                    .map(|field| field.identifier().clone())
                    .collect();

                let copy_over = ProjectRecordIterator::create(copy_into, fields);

                put_accumulator!(proc, copy_from);
                push_accumulator!(proc);
                put_accumulator!(proc, copy_over);
            }
            Instruction::Cross => {
                let right = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let left = take_accumulator!(proc)?;
                put_accumulator!(proc, CartesianRecordIterator::create(left, right));
            }
            Instruction::Antijoin { expression } => {
                let right = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let left = take_accumulator!(proc)?;
                put_accumulator!(
                    proc,
                    AntijoinRecordIterator::create(left, right, expression)
                );
            }
            Instruction::Difference => {
                let right = take_accumulator!(proc)?;
                pop_accumulator!(proc);
                let left = take_accumulator!(proc)?;
                let diff = DifferenceRecordIterator::create(left, right)
                    .ok_or_else(|| Error::Runtime(String::from("Could not create difference")))?;
                put_accumulator!(proc, diff);
            }
            Instruction::Overwrite { fields, values } => {
                let fields = fields
                    .into_iter()
                    .map(Identifier::Simple)
                    .collect::<Vec<_>>();
                let acc = take_accumulator!(proc)?;
                put_accumulator!(proc, OverwriteRecordIterator::create(acc, &fields, &values));
            }
        }
    }

    let mut acc = None;
    proc.take(&mut acc);

    Ok(acc.map(|acc| {
        let fields = simplify_fields(acc.fields());
        let values = acc.map(|(_, record)| record).collect::<Vec<_>>();
        (fields, values)
    }))
}

/// Simplify the field names down to the minimum specificity necessary to differentiate them.
fn simplify_fields(query_fields: &[QueryField]) -> Vec<Field> {
    let mut fields = vec![];

    // This isn't very efficient, but it's unlikely to be the biggest bottleneck. O(n^2) is
    // pretty insignificant when there are only a few columns to iterate over.
    'outer: for (i, i_field) in query_fields.iter().enumerate() {
        let identifier = i_field.identifier();
        let data_type = i_field.data_type();

        for (j, j_field) in query_fields.iter().enumerate() {
            if j == i {
                // skip comparisons to self
                continue;
            }
            if identifier.simple_eq(j_field.identifier()) {
                fields.push(Field::create(format!("{}", identifier), data_type));
                continue 'outer;
            }
        }

        fields.push(Field::create(
            format!("{}", identifier.clone().into_simple()),
            data_type,
        ));
    }

    fields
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
    database_id: u128,
    table_id: u128,
) -> Result<Table, Error> {
    let metadata_bytes = storage_request!(
        storage,
        StorageRequest::ReadTableMetadata {
            database_id,
            table_id
        }
    )
    .map(|storage_response| match storage_response {
        StorageResponse::Bytes(bytes) => Some(bytes),
        _ => None,
    })?
    .ok_or_else(|| Error::Invalid(String::from("No such table")))?;

    Table::deserialize(&metadata_bytes)
        .map_err(|err| Error::Invalid(format!("Could not decode table metadata: {}", err)))
}

fn update_metadata(
    storage: &StorageWorkerSender,
    database_id: u128,
    table: String,
    metadata: &mut Table,
) -> Result<(), Error> {
    metadata.update();
    create_metadata(storage, database_id, table, metadata)
}

fn create_metadata(
    storage: &StorageWorkerSender,
    database_id: u128,
    table: String,
    metadata: &Table,
) -> Result<(), Error> {
    storage_request!(
        storage,
        StorageRequest::WriteTableMetadata {
            database_id,
            table,
            buffer: metadata.serialize(),
        }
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
        let is_superuser = storage_request!(
            storage,
            StorageRequest::GetRoleIsSuperuser { role: role.clone() }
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

    pub fn get_db_record_permission(&mut self, database_id: u128) -> Permission {
        self.get_global_record_permission()
            + self.dispatch(StorageRequest::GetDbRecordPermission {
                role: self.role.clone(),
                database_id,
            })
    }

    pub fn get_table_record_permission(&mut self, database_id: u128, table: &str) -> Permission {
        self.get_db_record_permission(database_id)
            + self.dispatch(StorageRequest::GetDbTableRecordPermission {
                role: self.role.clone(),
                database_id,
                table: table.to_string(),
            })
    }

    pub fn get_global_db_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalDatabasePermission {
            role: self.role.clone(),
        })
    }

    pub fn get_local_database_permission(&mut self, database_id: u128) -> Permission {
        self.get_global_db_permission()
            + self.dispatch(StorageRequest::GetLocalDatabasePermission {
                role: self.role.clone(),
                database_id,
            })
    }

    pub fn get_global_table_permission(&mut self) -> Permission {
        self.dispatch(StorageRequest::GetGlobalDatabasePermission {
            role: self.role.clone(),
        })
    }

    pub fn get_db_table_permission(&mut self, database_id: u128) -> Permission {
        self.get_global_table_permission()
            + self.dispatch(StorageRequest::GetDbTablePermission {
                role: self.role.clone(),
                database_id,
            })
    }

    pub fn get_local_table_permission(&mut self, database_id: u128, table: &str) -> Permission {
        self.get_db_table_permission(database_id)
            + self.dispatch(StorageRequest::GetLocalTablePermission {
                role: self.role.clone(),
                database_id,
                table: table.to_string(),
            })
    }
}
