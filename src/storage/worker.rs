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
        database_id: u128,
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
        database_id: u128,
        permission: Permission,
    },
    SetLocalTablePermission {
        role: String,
        database_id: u128,
        table: String,
        permission: Permission,
    },
    SetDbRecordPermission {
        role: String,
        database_id: u128,
        permission: Permission,
    },
    SetDbTableRecordPermission {
        role: String,
        database_id: u128,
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
        database_id: u128,
    },
    GetGlobalTablePermission {
        role: String,
    },
    GetDbTablePermission {
        role: String,
        database_id: u128,
    },
    GetLocalTablePermission {
        role: String,
        database_id: u128,
        table: String,
    },
    GetGlobalRecordPermission {
        role: String,
    },
    GetDbRecordPermission {
        role: String,
        database_id: u128,
    },
    GetDbTableRecordPermission {
        role: String,
        database_id: u128,
        table: String,
    },

    ListGlobalRolePermission,
    ListGlobalDatabasePermission,
    ListGlobalTablePermission,
    ListGlobalRecordPermission,
    ListDatabasePermission {
        database_id: u128,
    },
    ListDatabaseTablesPermission {
        database_id: u128,
    },
    ListDatabaseRecordPermission {
        database_id: u128,
    },
    ListDatabaseTablePermission {
        database_id: u128,
        table: String,
    },
    ListDatabaseTableRecordPermission {
        database_id: u128,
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
        database_id: u128,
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
        database_id: u128,
    },
    ReadDatabaseNames,
    DropDatabase {
        database: String,
    },

    WriteTableMetadata {
        database_id: u128,
        table: String,
        buffer: Vec<u8>,
    },
    ReadTableMetadata {
        database_id: u128,
        table_id: u128,
    },
    ReadTableNames {
        database_id: u128,
    },
    DropTable {
        database_id: u128,
        table: String,
    },
    MoveTable {
        database_id: u128,
        table: String,
        to: String,
    },

    RekeyTable {
        database_id: u128,
        table_id: u128,
        keymap: Vec<(PrimaryKey, PrimaryKey)>,
    },

    AddRecord {
        database_id: u128,
        table_id: u128,
        pkey: Option<Vec<u8>>,
        buffer: Vec<u8>,
    },
    UpdateRecord {
        database_id: u128,
        table_id: u128,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    },
    ReadFirstRecord {
        database_id: u128,
        table_id: u128,
    },
    ReadRecord {
        database_id: u128,
        table_id: u128,
        key: PrimaryKey,
    },
    ReadNextRecord {
        database_id: u128,
        table_id: u128,
        key: PrimaryKey,
    },
    DeleteKey {
        database_id: u128,
        table_id: u128,
        key: PrimaryKey,
    },

    StageIndex {
        database_id: u128,
        table_id: u128,
    },
    AcceptIndex {
        database_id: u128,
        table_id: u128,
    },
    RejectIndex {
        database_id: u128,
        table_id: u128,
    },

    StageTableMetadata {
        database_id: u128,
        table_id: u128,
    },
    AcceptTableMetadata {
        database_id: u128,
        table_id: u128,
    },
    RejectTableMetadata {
        database_id: u128,
        table_id: u128,
    },

    GetDatabaseId {
        database: String,
    },
    GetTableId {
        database_id: u128,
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
    DatabaseId { id: u128 },
    TableId { id: u128 },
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
            StorageRequest::GetDatabaseId { database } => sm
                .get_database_id(&database)
                .map(|id| StorageResponse::DatabaseId { id })
                .ok_or_else(|| Error::Read(format!("Could not get database ID for {}", database))),
            StorageRequest::GetTableId { database_id, table } => sm
                .get_table_id(database_id, &table)
                .map(|id| StorageResponse::TableId { id })
                .ok_or_else(|| Error::Read(format!("Could not get table ID for {}", table))),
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
                database_id,
                permission,
            } => {
                let role_id = sm.get_role(&role).map(|(id, _)| id).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not set local database permissions on {} for {}",
                        database_id, role
                    ))
                })?;
                sm.set_db_permissions(role_id, database_id, permission)?;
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
                database_id,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                sm.set_db_table_permissions(role_id, database_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetDbRecordPermission {
                role,
                database_id,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                sm.set_db_record_permissions(role_id, database_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetDbTableRecordPermission {
                role,
                database_id,
                table,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let table_id = sm.get_table_id(database_id, &table).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not get table ID for {}.{}",
                        database_id, table
                    ))
                })?;
                sm.set_db_table_record_permissions(role_id, database_id, table_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::SetLocalTablePermission {
                role,
                database_id,
                table,
                permission,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let table_id = sm.get_table_id(database_id, &table).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not get table ID for {}.{}",
                        database_id, table
                    ))
                })?;
                sm.set_local_table_permissions(role_id, database_id, table_id, permission)?;
                Ok(StorageResponse::Empty)
            }
            StorageRequest::GetLocalTablePermission {
                role,
                database_id,
                table,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role ID for {}", role)))?;
                let table_id = sm.get_table_id(database_id, &table).ok_or_else(|| {
                    Error::Read(format!(
                        "Could not get table ID for {}.{}",
                        database_id, table
                    ))
                })?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_local_table_permissions(role_id, database_id, table_id)?,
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
            StorageRequest::GetLocalDatabasePermission { role, database_id } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_permissions(role_id, database_id)?,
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
            StorageRequest::GetDbTablePermission { role, database_id } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_table_permissions(role_id, database_id)?,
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
            StorageRequest::GetDbRecordPermission { role, database_id } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_db_record_permissions(role_id, database_id)?,
                })
            }
            StorageRequest::GetDbTableRecordPermission {
                role,
                database_id,
                table,
            } => {
                let role_id = sm
                    .get_role(&role)
                    .map(|(id, _)| id)
                    .ok_or_else(|| Error::Read(format!("Could not get role {}", role)))?;
                let table_id = sm
                    .get_table_id(database_id, &table)
                    .ok_or_else(|| Error::Read(format!("Could not get table {}", table)))?;
                Ok(StorageResponse::Permissions {
                    permissions: sm.get_record_crud(role_id, database_id, table_id)?,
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
            StorageRequest::ListDatabasePermission { database_id } => sm
                .get_db_permission_list(database_id)
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListDatabaseTablesPermission { database_id } => sm
                .get_db_table_permission_list(database_id)
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListDatabaseRecordPermission { database_id } => sm
                .get_db_record_permission_list(database_id)
                .map(|list| StorageResponse::PermissionList { list }),
            StorageRequest::ListDatabaseTablePermission { database_id, table } => {
                let table_id = sm
                    .get_table_id(database_id, &table)
                    .ok_or_else(|| Error::Read(format!("Could not get table {}", table)))?;
                sm.get_local_table_permission_list(database_id, table_id)
                    .map(|list| StorageResponse::PermissionList { list })
            }
            StorageRequest::ListDatabaseTableRecordPermission { database_id, table } => {
                let table_id = sm.get_table_id(database_id, &table).ok_or_else(|| {
                    Error::Read(format!("Could not get table {}.{}", database_id, table))
                })?;
                sm.get_db_table_record_permission_list(database_id, table_id)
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
            StorageRequest::CheckDatabaseAccess { role, database_id } => {
                sm.check_db_access(database_id, &role).map(|val| {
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

            StorageRequest::ReadDatabaseMetadata { database_id } => {
                sm.read_database_md(database_id).map(StorageResponse::Bytes)
            }

            StorageRequest::ReadDatabaseNames => sm
                .list_database_names()
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),

            StorageRequest::DropDatabase { database } => {
                sm.drop_database(&database).map(|_| StorageResponse::Empty)
            }

            StorageRequest::WriteTableMetadata {
                database_id,
                table,
                buffer,
            } => sm
                .write_table_md(database_id, &table, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadTableMetadata {
                database_id,
                table_id,
            } => sm
                .read_table_md(database_id, table_id)
                .map(StorageResponse::Bytes),

            StorageRequest::ReadTableNames { database_id } => sm
                .list_table_names(database_id)
                .map(|data| data.serialize())
                .map(StorageResponse::Bytes),

            StorageRequest::DropTable { database_id, table } => sm
                .drop_table(database_id, &table)
                .map(|_| StorageResponse::Empty),

            StorageRequest::MoveTable {
                database_id,
                table,
                to,
            } => sm
                .move_table(database_id, &table, &to)
                .map(|_| StorageResponse::Empty),

            StorageRequest::RekeyTable {
                database_id,
                table_id,
                keymap,
            } => sm
                .rekey(database_id, table_id, keymap)
                .map(|_| StorageResponse::Empty),

            StorageRequest::AddRecord {
                database_id,
                table_id,
                pkey,
                buffer,
            } => sm
                .add_record(database_id, table_id, pkey, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::ReadFirstRecord {
                database_id,
                table_id,
            } => sm
                .read_first_record(database_id, table_id)
                .map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                }),
            StorageRequest::ReadNextRecord {
                database_id,
                table_id,
                key,
            } => sm
                .read_next_record(database_id, table_id, &key)
                .map(|x| match x {
                    Some((key, bytes)) => StorageResponse::Record { key, bytes },
                    None => StorageResponse::Empty,
                }),
            StorageRequest::ReadRecord {
                database_id,
                table_id,
                key,
            } => sm
                .read_record(database_id, table_id, &key)
                .map(|x| match x {
                    Some(bytes) => StorageResponse::Record { key, bytes },
                    _ => StorageResponse::Empty,
                }),

            StorageRequest::UpdateRecord {
                database_id,
                table_id,
                old_key,
                new_key,
                buffer,
            } => sm
                .update_record(database_id, table_id, old_key, new_key, buffer)
                .map(|_| StorageResponse::Empty),

            StorageRequest::DeleteKey {
                database_id,
                table_id,
                key,
            } => sm
                .delete_record(database_id, table_id, &key)
                .map(|_| StorageResponse::Empty),

            StorageRequest::StageIndex {
                database_id,
                table_id,
            } => sm
                .create_staged_index(database_id, table_id)
                .map(|_| StorageResponse::Success),

            StorageRequest::AcceptIndex {
                database_id,
                table_id,
            } => sm
                .accept_staged_index(database_id, table_id)
                .map(|_| StorageResponse::Success),

            StorageRequest::RejectIndex {
                database_id,
                table_id,
            } => sm
                .discard_staged_index(database_id, table_id)
                .map(|_| StorageResponse::Success),

            // --
            StorageRequest::StageTableMetadata {
                database_id,
                table_id,
            } => sm
                .create_staged_metadata(database_id, table_id)
                .map(|_| StorageResponse::Success),

            StorageRequest::AcceptTableMetadata {
                database_id,
                table_id,
            } => sm
                .accept_staged_metadata(database_id, table_id)
                .map(|_| StorageResponse::Success),

            StorageRequest::RejectTableMetadata {
                database_id,
                table_id,
            } => sm
                .discard_staged_metadata(database_id, table_id)
                .map(|_| StorageResponse::Success),
        }
    })
}
