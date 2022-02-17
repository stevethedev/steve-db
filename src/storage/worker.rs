use crate::data::{Permission, PrimaryKey, Role};
use crate::serdes::Serializable;
use crate::storage::{Error, Manager, Result};
use crate::worker::{manage, WorkerSender};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, RwLock};

#[derive(Clone, PartialEq, Debug)]
pub enum StorageRequest {
    SetSuperuser {
        role: String,
        is_superuser: bool,
    },
    SetGlobalRolePermission {
        role: String,
        permission: Permission,
    },
    SetGlobalDatabasePermission {
        role: String,
        permission: Permission,
    },
    SetLocalDatabasePermission {
        role: String,
        database: String,
        permission: Permission,
    },
    SetGlobalTablePermission {
        role: String,
        permission: Permission,
    },
    SetGlobalRecordPermission {
        role: String,
        permission: Permission,
    },
    SetDbTablePermission {
        role: String,
        database: String,
        permission: Permission,
    },
    SetLocalTablePermission {
        role: String,
        database: String,
        table: String,
        permission: Permission,
    },
    SetDbRecordPermission {
        role: String,
        database: String,
        permission: Permission,
    },
    SetDbTableRecordPermission {
        role: String,
        database: String,
        table: String,
        permission: Permission,
    },

    GetRoleMetadata {
        role: String,
    },
    GetRoleIsSuperuser {
        role: String,
    },
    GetGlobalRolePermission {
        role: String,
    },
    GetGlobalDatabasePermission {
        role: String,
    },
    GetLocalDatabasePermission {
        role: String,
        database: String,
    },
    GetGlobalTablePermission {
        role: String,
    },
    GetDbTablePermission {
        role: String,
        database: String,
    },
    GetLocalTablePermission {
        role: String,
        database: String,
        table: String,
    },
    GetGlobalRecordPermission {
        role: String,
    },
    GetDbRecordPermission {
        role: String,
        database: String,
    },
    GetDbTableRecordPermission {
        role: String,
        database: String,
        table: String,
    },

    ListGlobalRolePermission,
    ListGlobalDatabasePermission,
    ListGlobalTablePermission,
    ListGlobalRecordPermission,
    ListDatabasePermission {
        database: String,
    },
    ListDatabaseTablesPermission {
        database: String,
    },
    ListDatabaseRecordPermission {
        database: String,
    },
    ListDatabaseTablePermission {
        database: String,
        table: String,
    },
    ListDatabaseTableRecordPermission {
        database: String,
        table: String,
    },

    CreateRole {
        role: Role,
    },
    ShowRoles,
    DropRole {
        role: String,
    },

    ChangeRoleName {
        role: String,
        name: String,
    },
    ChangeRolePassword {
        role: String,
        password: String,
    },
    CheckRolePassword {
        role: String,
        password: String,
    },

    CheckDatabaseAccess {
        database: String,
        role: String,
    },
    WriteDatabaseMetadata {
        database: String,
        buffer: Vec<u8>,
    },
    RenameDatabase {
        database: String,
        name: String,
    },
    ReadDatabaseMetadata {
        database: String,
    },
    ReadDatabaseNames,
    DropDatabase {
        database: String,
    },

    WriteTableMetadata {
        database: String,
        table: String,
        buffer: Vec<u8>,
    },
    ReadTableMetadata {
        database: String,
        table: String,
    },
    ReadTableNames {
        database: String,
    },
    DropTable {
        database: String,
        table: String,
    },
    MoveTable {
        database: String,
        table: String,
        to: String,
    },

    RekeyTable {
        database: String,
        table: String,
        keymap: Vec<(PrimaryKey, PrimaryKey)>,
    },

    AddRecord {
        database: String,
        table: String,
        pkey: Option<Vec<u8>>,
        buffer: Vec<u8>,
    },
    UpdateRecord {
        database: String,
        table: String,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    },
    ReadFirstRecord {
        database: String,
        table: String,
    },
    ReadRecord {
        database: String,
        table: String,
        key: PrimaryKey,
    },
    ReadNextRecord {
        database: String,
        table: String,
        key: PrimaryKey,
    },
    DeleteKey {
        database: String,
        table: String,
        key: PrimaryKey,
    },

    StageIndex {
        database: String,
        table: String,
    },
    AcceptIndex {
        database: String,
        table: String,
    },
    RejectIndex {
        database: String,
        table: String,
    },

    StageTableMetadata {
        database: String,
        table: String,
    },
    AcceptTableMetadata {
        database: String,
        table: String,
    },
    RejectTableMetadata {
        database: String,
        table: String,
    },
}

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum StorageResponse {
    Bytes(Vec<u8>),
    Success,
    Failure,
    Empty,
    Record { key: PrimaryKey, bytes: Vec<u8> },
    Permissions { permissions: Permission },
    PermissionList { list: Vec<(String, Permission)> },
}

pub type StorageReceiver = Receiver<Result<StorageResponse>>;
pub type StorageWorkerSender = WorkerSender<StorageRequest, Result<StorageResponse>>;

/// Launches a worker thread to handle the system I/O.
///
/// This is _basically_ the Actor Model. It may not be entirely necessary in
/// a project like this, but it solves two problems for this application:
///
///   1. *Multiple references.* This is a Rust program. The `StorageManager`
///      cannot share references to itself the same way that, say, a C++
///      Program could. I did not want to create a broker that handed out
///      pointers, so I moved the `StorageManager` into a thread and simulate
///      a microservice within the application. It solved the problem, and
///      didn't require any major re-scaffolding of the architecture.
///
///   2. *Concurrency.* Strictly speaking, concurrency isn't necessary in
///      a database. However, given the way I've chosen to structure the
///      `RecordIterator` types, this gave me a safe way to move I/O tasks
///      or other potentially-computationally-heavy jobs away from the
///      user-facing code.
pub fn start_workers(
    storage_manager: impl 'static + Manager + Send + Sync,
) -> (
    impl FnOnce() -> std::thread::Result<()>,
    StorageWorkerSender,
) {
    let storage_manager = Arc::new(RwLock::new(storage_manager));
    manage(move |request| {
        let mut sm = match storage_manager.write() {
            Ok(x) => x,
            Err(_) => {
                return Err(Error::Write(
                    "Storage manager could not be acquired for write-access".to_string(),
                ))
            }
        };

        match request {
            StorageRequest::SetSuperuser { role, is_superuser } => {
                sm.set_superuser(&role, is_superuser)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetGlobalRolePermission { role, permission } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set global role permissions for {}",
                        role
                    ))
                })?;
                sm.set_role_permissions(role_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetLocalDatabasePermission {
                role,
                database,
                permission,
            } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set local database permissions on {} for {}",
                        database, role
                    ))
                })?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                sm.set_db_permissions(role_id, db_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetGlobalDatabasePermission { role, permission } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set global database permissions for {}",
                        role
                    ))
                })?;
                sm.set_global_db_permissions(role_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetGlobalTablePermission { role, permission } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set global table permissions for {}",
                        role
                    ))
                })?;
                sm.set_global_table_permissions(role_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetGlobalRecordPermission { role, permission } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set global record permissions for {}",
                        role
                    ))
                })?;
                sm.set_global_record_permissions(role_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetDbTablePermission {
                role,
                database,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                sm.set_db_table_permissions(role_id, db_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetDbRecordPermission {
                role,
                database,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                sm.set_db_record_permissions(role_id, db_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetDbTableRecordPermission {
                role,
                database,
                table,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table ID for {}.{}", database, table))
                })?;
                sm.set_db_table_record_permissions(role_id, db_id, table_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetLocalTablePermission {
                role,
                database,
                table,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table ID for {}.{}", database, table))
                })?;
                sm.set_local_table_permissions(role_id, db_id, table_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::GetLocalTablePermission {
                role,
                database,
                table,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let db_id = sm.get_database_id(&database).ok_or_else(|| {
                    Error::Read(format!("Could not get database ID for {}", database))
                })?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table ID for {}.{}", database, table))
                })?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_local_table_permissions(role_id, db_id, table_id)?,
                })
            }

            StorageRequest::GetRoleMetadata { role } => sm
                .get_role(&role)
                .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))
                .map(|(_, role)| StorageResponse::Bytes(role.serialize())),

            StorageRequest::GetRoleIsSuperuser { role } => sm
                .get_role(&role)
                .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))
                .map(|(_, role)| {
                    if role.is_superuser() {
                        StorageResponse::Success
                    } else {
                        StorageResponse::Failure
                    }
                }),
            StorageRequest::GetGlobalRolePermission { role } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_role_permissions(role_id)?,
                })
            }
            StorageRequest::GetGlobalDatabasePermission { role } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_global_db_permissions(role_id)?,
                })
            }
            StorageRequest::GetLocalDatabasePermission { role, database } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_permissions(role_id, db_id)?,
                })
            }
            StorageRequest::GetGlobalTablePermission { role } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_global_table_permissions(role_id)?,
                })
            }
            StorageRequest::GetDbTablePermission { role, database } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_table_permissions(role_id, db_id)?,
                })
            }
            StorageRequest::GetGlobalRecordPermission { role } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_global_record_permissions(role_id)?,
                })
            }
            StorageRequest::GetDbRecordPermission { role, database } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_record_permissions(role_id, db_id)?,
                })
            }
            StorageRequest::GetDbTableRecordPermission {
                role,
                database,
                table,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table {}.{}", database, table))
                })?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_record_crud(role_id, db_id, table_id)?,
                })
            }

            StorageRequest::ListGlobalRolePermission => sm
                .get_role_permission_list()
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListGlobalDatabasePermission => sm
                .get_global_db_permission_list()
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListGlobalTablePermission => sm
                .get_global_table_permission_list()
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListGlobalRecordPermission => sm
                .get_global_record_permission_list()
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListDatabasePermission { database } => {
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                sm.get_db_permission_list(db_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }
            StorageRequest::ListDatabaseTablesPermission { database } => {
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                sm.get_db_table_permission_list(db_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }
            StorageRequest::ListDatabaseRecordPermission { database } => {
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                sm.get_db_record_permission_list(db_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }
            StorageRequest::ListDatabaseTablePermission { database, table } => {
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table {}.{}", database, table))
                })?;
                sm.get_local_table_permission_list(db_id, table_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }
            StorageRequest::ListDatabaseTableRecordPermission { database, table } => {
                let db_id = sm
                    .get_database_id(&database)
                    .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
                let table_id = sm.get_table_id(&database, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table {}.{}", database, table))
                })?;
                sm.get_db_table_record_permission_list(db_id, table_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }

            StorageRequest::CreateRole { role } => {
                sm.create_role(role).map(|_| StorageResponse::Success)
            }

            StorageRequest::ShowRoles => sm
                .list_roles()
                .map(|roles| StorageResponse::Bytes(roles.serialize())),

            StorageRequest::DropRole { role } => {
                sm.drop_role(&role).map(|_| StorageResponse::Success)
            }

            StorageRequest::ChangeRoleName { role, name } => sm
                .change_role_name(&role, &name)
                .map(|_| StorageResponse::Success),

            StorageRequest::ChangeRolePassword { role, password } => sm
                .change_role_password(&role, &password)
                .map(|_| StorageResponse::Success),

            StorageRequest::CheckRolePassword { role, password } => {
                sm.check_role_password(&role, &password).map(|val| {
                    if val {
                        StorageResponse::Success
                    } else {
                        StorageResponse::Failure
                    }
                })
            }
            StorageRequest::CheckDatabaseAccess { role, database } => {
                sm.check_db_access(&database, &role).map(|val| {
                    if val {
                        StorageResponse::Success
                    } else {
                        StorageResponse::Failure
                    }
                })
            }

            StorageRequest::WriteDatabaseMetadata { database, buffer } => sm
                .write_database_md(&database, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::RenameDatabase { database, name } => sm
                .move_database(&database, &name)
                .map(|_| StorageResponse::Success),

            StorageRequest::ReadDatabaseMetadata { database } => {
                sm.read_database_md(&database).map(StorageResponse::Bytes)
            }

            StorageRequest::ReadDatabaseNames => sm
                .list_database_names()
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),

            StorageRequest::DropDatabase { database } => {
                sm.drop_database(&database).map(|_| StorageResponse::Empty)
            }

            StorageRequest::WriteTableMetadata {
                database,
                table,
                buffer,
            } => sm
                .write_table_md(&database, &table, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadTableMetadata { database, table } => sm
                .read_table_md(&database, &table)
                .map(StorageResponse::Bytes),

            StorageRequest::ReadTableNames { database } => sm
                .list_table_names(&database)
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),

            StorageRequest::DropTable { database, table } => sm
                .drop_table(&database, &table)
                .map(|_| StorageResponse::Empty),

            StorageRequest::MoveTable {
                database,
                table,
                to,
            } => sm
                .move_table(&database, &table, &to)
                .map(|_| StorageResponse::Empty),

            StorageRequest::RekeyTable {
                database,
                table,
                keymap,
            } => sm
                .rekey(&database, &table, keymap)
                .map(|_| StorageResponse::Empty),

            StorageRequest::AddRecord {
                database,
                table,
                pkey,
                buffer,
            } => sm
                .add_record(&database, &table, pkey, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadFirstRecord { database, table } => {
                sm.read_first_record(&database, &table).map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                })
            }
            StorageRequest::ReadNextRecord {
                database,
                table,
                key,
            } => sm
                .read_next_record(&database, &table, &key)
                .map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                }),
            StorageRequest::ReadRecord {
                database,
                table,
                key,
            } => sm.read_record(&database, &table, &key).map(|x| match x {
                Some(bytes) => StorageResponse::Record { key, bytes },
                _ => StorageResponse::Empty,
            }),

            StorageRequest::UpdateRecord {
                database,
                table,
                old_key,
                new_key,
                buffer,
            } => sm
                .update_record(&database, &table, old_key, new_key, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::DeleteKey {
                database,
                table,
                key,
            } => sm
                .delete_record(&database, &table, &key)
                .map(|_| StorageResponse::Empty),

            StorageRequest::StageIndex { database, table } => sm
                .create_staged_index(&database, &table)
                .map(|_| StorageResponse::Success),

            StorageRequest::AcceptIndex { database, table } => sm
                .accept_staged_index(&database, &table)
                .map(|_| StorageResponse::Success),

            StorageRequest::RejectIndex { database, table } => sm
                .discard_staged_index(&database, &table)
                .map(|_| StorageResponse::Success),

            // --
            StorageRequest::StageTableMetadata { database, table } => sm
                .create_staged_metadata(&database, &table)
                .map(|_| StorageResponse::Success),

            StorageRequest::AcceptTableMetadata { database, table } => sm
                .accept_staged_metadata(&database, &table)
                .map(|_| StorageResponse::Success),

            StorageRequest::RejectTableMetadata { database, table } => sm
                .discard_staged_metadata(&database, &table)
                .map(|_| StorageResponse::Success),
        }
    })
}
