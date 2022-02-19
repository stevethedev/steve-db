use crate::crypto::password_hash;
use crate::data::{Database, Permission, PrimaryKey, Role};
use crate::index::{BTreeIndex, Index};
use crate::serdes::{Deserializable, Serializable};
use crate::storage::index_cache::IndexCache;
use crate::storage::types::{
    DatabaseManager, PermissionManager, RecordManager, RoleManager, StagingManager, TupleLen,
    TupleStart,
};
use crate::storage::{Error, Manager, Result, TableManager};
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const DEFAULT_USER: &str = "dbuser";
const DEFAULT_PASS: &str = "dbpass";
const DEFAULT_DB: &str = "default";

const ROLE_INDEX_FILE: &str = "role.index";
const DATABASE_INDEX_FILE: &str = "db.index";
const DATABASE_META_FILE: &str = "db.meta";
const TABLE_INDEX_FILE: &str = "table.index";
const TABLE_META_FILE: &str = "table.meta";
const TABLE_META_FILE_BAK: &str = "table.meta.bak";

const RECORD_DATA_FILE: &str = "record.data";
const RECORD_INDEX_FILE: &str = "record.index";
const RECORD_INDEX_FILE_BAK: &str = "record.index.bak";

const ROLE_PERMS_FILE: &str = "role.perm";
const DATABASE_PERMS_FILE: &str = "db.perm";
const TABLE_PERMS_FILE: &str = "table.perm";
const RECORD_PERMS_FILE: &str = "record.perm";

fn get_data_root() -> PathBuf {
    std::env::var("DB_DATA_ROOT").map_or_else(
        |_| {
            PathBuf::from(
                &std::env::current_dir()
                    .unwrap_or_else(|err| panic!("Insufficient permissions: {}", err)),
            )
            .join(Path::new("data"))
        },
        PathBuf::from,
    )
}

pub struct Persistent {
    data_root: std::path::PathBuf,
    table_indexes: IndexCache<(u128, u128), <Self as RecordManager>::IndexManager, 10>,
}

impl Default for Persistent {
    fn default() -> Self {
        let data_root = get_data_root();
        let mut db = Self {
            data_root,
            table_indexes: Default::default(),
        };

        db.initialize().unwrap_or_else(|_| {
            panic!(
                "Could not initialize database in {}",
                db.data_root.to_str().unwrap_or("<INVALID>")
            )
        });

        db
    }
}

impl Persistent {
    fn read_and_put_table_mgr(
        &mut self,
        database_id: u128,
        table_id: u128,
    ) -> &mut <Self as RecordManager>::IndexManager {
        let mgr = {
            let index_file = self
                .read_table_file(database_id, table_id, RECORD_INDEX_FILE)
                .unwrap_or_default();
            BTreeIndex::deserialize(&index_file)
                .unwrap_or_else(|_| <Self as RecordManager>::IndexManager::default())
        };
        self.table_indexes.put((database_id, table_id), mgr)
    }

    fn with_index_mgr<T>(
        &mut self,
        database_id: u128,
        table_id: u128,
        handle: impl Fn(&<Self as RecordManager>::IndexManager) -> T,
    ) -> T {
        match self.table_indexes.get(&(database_id, table_id)) {
            Some(index_mgr) => handle(index_mgr),
            None => {
                let index_mgr = self.get_index_mgr(database_id, table_id);
                let result = handle(&index_mgr);
                self.table_indexes.put((database_id, table_id), index_mgr);
                result
            }
        }
    }

    fn with_index_mgr_mut<T>(
        &mut self,
        database_id: u128,
        table_id: u128,
        handle: impl FnOnce(&mut <Self as RecordManager>::IndexManager) -> T,
    ) -> Result<T> {
        if let Some((k, mut index_mgr)) = self.table_indexes.take(&(database_id, table_id)) {
            let result = handle(&mut index_mgr);
            self.save_index_mgr(database_id, table_id, &index_mgr)?;
            self.table_indexes.put(k, index_mgr);
            Ok(result)
        } else {
            let index_mgr = &mut self.get_index_mgr(database_id, table_id);
            let result = handle(index_mgr);
            self.save_index_mgr(database_id, table_id, index_mgr)?;
            Ok(result)
        }
    }
}

impl Persistent {
    fn is_file(&self, path: &Path) -> bool {
        self.data_root.join(path).is_file()
    }

    fn ensure_dir(&self, path: &Path) -> Result<()> {
        let path = self.data_root.join(path);
        std::fs::create_dir_all(&path).map_err(|err| {
            Error::Write(format!(
                "Could not ensure directory {} exists - {}",
                path.to_string_lossy(),
                err
            ))
        })
    }

    fn ensure_file(&self, path: impl AsRef<Path>, default: impl Fn() -> Vec<u8>) -> Result<()> {
        let path = self.data_root.join(path.as_ref());

        if path.is_file() {
            return Ok(());
        }

        self.write_file(&path, default().as_ref())?;

        Ok(())
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<()> {
        let from = self.data_root.join(from);
        let to = self.data_root.join(to);

        std::fs::copy(&from, &to).map_err(|err| {
            Error::Write(format!(
                "Could not copy file {} to {} - {}",
                from.to_string_lossy(),
                to.to_string_lossy(),
                err
            ))
        })?;

        Ok(())
    }

    fn write_file(&self, path: impl AsRef<Path>, bytes: &[u8]) -> Result<()> {
        let file_path = self.data_root.join(path.as_ref());
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&file_path)
            .map_err(|err| {
                Error::Write(format!(
                    "Could not open file {} for overwrite - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?
            .write(bytes)
            .map_err(|err| {
                Error::Write(format!(
                    "Could not write file {} - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?;
        Ok(())
    }

    fn write_file_at(&self, path: impl AsRef<Path>, index: usize, bytes: &[u8]) -> Result<()> {
        let file_path = self.data_root.join(path);

        let mut file = OpenOptions::new()
            .write(true)
            .open(&file_path)
            .map_err(|err| {
                Error::Write(format!(
                    "Could not open file {} for write-at - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?;

        let offset: u64 = file.seek(SeekFrom::Start(index as u64)).map_err(|err| {
            Error::Read(format!(
                "Could not seek to {} in file {} - {}",
                index,
                file_path.to_string_lossy(),
                err
            ))
        })?;

        if (offset as usize) < index {
            file.write(&vec![0; index - (offset as usize)])
                .map_err(|err| {
                    Error::Write(format!(
                        "Could not extend file {} at {} - {}",
                        file_path.to_string_lossy(),
                        index,
                        err
                    ))
                })?;

            file.seek(SeekFrom::Start(index as u64)).map_err(|err| {
                Error::Read(format!(
                    "Could not seek to {} in file {} - {}",
                    index,
                    file_path.to_string_lossy(),
                    err
                ))
            })?;
        }

        file.write(bytes).map_err(|err| {
            Error::Write(format!(
                "Could not write bytes to {} in file {} - {}",
                index,
                file_path.to_string_lossy(),
                err
            ))
        })?;

        file.flush()
            .map_err(|err| Error::Write(format!("Could not flush file to disk - {}", err)))?;

        Ok(())
    }

    fn append_file(&self, path: impl AsRef<Path>, bytes: &[u8]) -> Result<(TupleStart, TupleLen)> {
        let path = self.data_root.join(path.as_ref());
        let mut file = OpenOptions::new().append(true).open(&path).map_err(|err| {
            Error::Write(format!(
                "Could not open file {} for append - {}",
                path.to_string_lossy(),
                err
            ))
        })?;
        let start = file
            .metadata()
            .map_err(|err| {
                Error::Read(format!(
                    "Could not read file metadata for {} - {}",
                    path.to_string_lossy(),
                    err
                ))
            })?
            .len() as usize;
        let count = file.write(bytes).map_err(|err| {
            Error::Write(format!(
                "Could not write to file {} - {}",
                path.to_string_lossy(),
                err
            ))
        })?;
        Ok((start, count))
    }

    fn read_file(&self, path: impl AsRef<Path>) -> Result<Vec<u8>> {
        let path = path.as_ref();
        let file_path = self.data_root.join(path);
        let mut buffer = Vec::new();

        OpenOptions::new()
            .read(true)
            .open(&file_path)
            .map_err(|err| {
                Error::Read(format!(
                    "Could not open file {} for reading - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?
            .read_to_end(&mut buffer)
            .map_err(|err| {
                Error::Read(format!(
                    "Could not read file {} - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?;

        Ok(buffer)
    }

    fn read_file_at(&self, path: &Path, range: std::ops::Range<usize>) -> Result<Vec<u8>> {
        let file_path = self.data_root.join(path);
        let mut buffer = vec![0; range.len()];

        let mut file = OpenOptions::new()
            .read(true)
            .open(&file_path)
            .map_err(|err| {
                Error::Read(format!(
                    "Could not open file {} for read-at - {}",
                    file_path.to_string_lossy(),
                    err
                ))
            })?;

        let _offset: u64 = file
            .seek(SeekFrom::Start(range.start as u64))
            .map_err(|err| {
                Error::Read(format!(
                    "Could not seek to {} in file {} - {}",
                    range.start,
                    file_path.to_string_lossy(),
                    err
                ))
            })?;
        let bytes_read = file.read(&mut buffer).map_err(|err| {
            Error::Read(format!(
                "Could not read buffer from file {} - {}",
                file_path.to_string_lossy(),
                err
            ))
        })?;

        if bytes_read != buffer.len() {
            return Err(Error::Read(format!(
                "Could not read {} bytes from {}",
                buffer.len(),
                file_path.to_string_lossy()
            )));
        }

        Ok(buffer)
    }

    fn remove_dir(&self, path: &Path) -> Result<()> {
        let path = self.data_root.join(path);
        std::fs::remove_dir_all(&path).map_err(|err| {
            Error::Delete(format!(
                "Could not remove dir {} - {}",
                path.to_string_lossy(),
                err
            ))
        })
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        let path = self.data_root.join(path);
        std::fs::remove_file(&path).map_err(|err| {
            Error::Delete(format!(
                "Could not remove file {} - {}",
                path.to_string_lossy(),
                err
            ))
        })
    }
}

impl Persistent {
    fn is_db_file(&self, database_id: u128, path: &Path) -> bool {
        let path = PathBuf::from(format!("{}", database_id)).join(path);
        self.is_file(&path)
    }

    fn ensure_db_file(
        &self,
        database_id: u128,
        path: impl AsRef<Path>,
        default: impl Fn() -> Vec<u8>,
    ) -> Result<()> {
        self.ensure_db_dir(database_id, None)?;
        let file_path = PathBuf::from(format!("{}", database_id)).join(path.as_ref());
        self.ensure_file(file_path, default)
    }

    fn ensure_db_dir(&self, database_id: u128, path: Option<&Path>) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", database_id));
        let file_path = match path {
            None => file_path,
            Some(p) => file_path.join(p),
        };
        self.ensure_dir(&file_path)
    }

    fn copy_db_file(&self, database_id: u128, from: &Path, to: &Path) -> Result<()> {
        let db_path = PathBuf::from(format!("{}", database_id));
        self.copy_file(&db_path.join(from), &db_path.join(to))
    }

    fn write_db_file(&self, database_id: u128, path: impl AsRef<Path>, bytes: &[u8]) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", database_id));
        self.ensure_db_dir(database_id, None)?;
        let file_path = file_path.join(path.as_ref());
        self.write_file(file_path, bytes)?;
        Ok(())
    }

    fn read_db_file(&self, database_id: u128, path: impl AsRef<Path>) -> Result<Vec<u8>> {
        let file_path = PathBuf::from(format!("{}", database_id)).join(path.as_ref());

        self.read_file(file_path)
    }

    fn read_db_file_at(
        &self,
        database_id: u128,
        path: impl AsRef<Path>,
        range: std::ops::Range<usize>,
    ) -> Result<Vec<u8>> {
        let file_path = PathBuf::from(format!("{}", database_id)).join(path.as_ref());
        self.read_file_at(&file_path, range)
    }

    fn remove_db_path(&self, database_id: u128, path: Option<&Path>) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", database_id));
        let file_path = match path {
            None => file_path,
            Some(p) => file_path.join(p),
        };
        self.remove_dir(&file_path)
    }

    fn write_db_file_at(
        &self,
        database_id: u128,
        path: impl AsRef<Path>,
        index: usize,
        bytes: &[u8],
    ) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", database_id));
        self.ensure_db_dir(database_id, Some(&file_path))?;
        let file_path = file_path.join(path.as_ref());
        self.write_file_at(file_path, index, bytes)
    }

    fn append_db_file(
        &self,
        database_id: u128,
        path: impl AsRef<Path>,
        bytes: &[u8],
    ) -> Result<(TupleStart, TupleLen)> {
        self.append_file(&PathBuf::from(format!("{}", database_id)).join(path), bytes)
    }

    fn remove_db_file(&self, database_id: u128, path: &Path) -> Result<()> {
        self.remove_file(&PathBuf::from(format!("{}", database_id)).join(path))
    }
}

impl Persistent {
    fn is_table_file(&self, database_id: u128, table: u128, path: &Path) -> bool {
        let path = PathBuf::from(format!("{}", table)).join(path);
        self.is_db_file(database_id, &path)
    }

    fn ensure_table_file(
        &self,
        database_id: u128,
        table_id: u128,
        path: impl AsRef<Path>,
        default: impl Fn() -> Vec<u8>,
    ) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", table_id));
        self.ensure_db_dir(database_id, Some(&file_path))?;
        let file_path = file_path.join(path.as_ref());
        self.ensure_db_file(database_id, file_path, default)
    }

    fn ensure_table_dir(
        &self,
        database_id: u128,
        table_id: u128,
        path: Option<&Path>,
    ) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", table_id));
        let file_path = match path {
            None => file_path,
            Some(p) => file_path.join(p),
        };
        self.ensure_db_dir(database_id, Some(&file_path))
    }

    fn copy_table_file(
        &self,
        database_id: u128,
        table_id: u128,
        from: &Path,
        to: &Path,
    ) -> Result<()> {
        let table_path = PathBuf::from(format!("{}", table_id));
        self.copy_db_file(database_id, &table_path.join(from), &table_path.join(to))
    }

    fn write_table_file(
        &self,
        database_id: u128,
        table_id: u128,
        path: impl AsRef<Path>,
        bytes: &[u8],
    ) -> Result<()> {
        self.write_db_file(
            database_id,
            PathBuf::from(format!("{}", table_id)).join(path.as_ref()),
            bytes,
        )
    }

    fn read_table_file(
        &self,
        database_id: u128,
        table_id: u128,
        path: impl AsRef<Path>,
    ) -> Result<Vec<u8>> {
        self.read_db_file(
            database_id,
            PathBuf::from(format!("{}", table_id)).join(path.as_ref()),
        )
    }

    fn read_table_file_at(
        &self,
        database_id: u128,
        table: u128,
        path: impl AsRef<Path>,
        range: std::ops::Range<usize>,
    ) -> Result<Vec<u8>> {
        self.read_db_file_at(
            database_id,
            PathBuf::from(format!("{}", table)).join(path.as_ref()),
            range,
        )
    }

    fn remove_table_path(&self, database_id: u128, table: u128, path: Option<&Path>) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", table));
        let file_path = match path {
            None => file_path,
            Some(p) => file_path.join(p),
        };
        self.remove_db_path(database_id, Some(&file_path))
    }

    fn write_table_file_at(
        &self,
        database_id: u128,
        table: u128,
        path: impl AsRef<Path>,
        index: usize,
        bytes: &[u8],
    ) -> Result<()> {
        let file_path = PathBuf::from(format!("{}", table)).join(path.as_ref());
        self.write_db_file_at(database_id, file_path, index, bytes)
    }

    fn append_table_file(
        &self,
        database_id: u128,
        table: u128,
        path: impl AsRef<Path>,
        bytes: &[u8],
    ) -> Result<(TupleStart, TupleLen)> {
        self.append_db_file(
            database_id,
            &PathBuf::from(format!("{}", table)).join(path),
            bytes,
        )
    }

    fn remove_table_file(&self, database_id: u128, table: u128, path: &Path) -> Result<()> {
        self.remove_db_file(database_id, &PathBuf::from(format!("{}", table)).join(path))
    }
}

impl Persistent {
    fn initialize(&mut self) -> Result<()> {
        std::fs::create_dir_all(&self.data_root).map_err(|err| {
            Error::Write(format!(
                "Could not ensure directory {} exists - {}",
                self.data_root.to_string_lossy(),
                err
            ))
        })?;

        // Ensure the role index file exists.
        self.ensure_file(ROLE_INDEX_FILE, || {
            let mut role_mgr = <Self as RoleManager>::RoleIndex::default();
            let hash = password_hash(DEFAULT_PASS)
                .unwrap_or_else(|err| panic!("Could not generate default password hash: {}", err));
            role_mgr
                .set(
                    0,
                    Role::create_superuser(DEFAULT_USER.to_string(), hash).serialize(),
                )
                .unwrap_or_else(|err| panic!("Could not populate role manager: {}", err));

            let mut bytes = 1u128.serialize();
            bytes.append(&mut role_mgr.serialize());
            bytes
        })?;

        // ensure the database index file exists.
        self.ensure_file(DATABASE_INDEX_FILE, || {
            let mut db_mgr = <Self as DatabaseManager>::DbIndex::default();
            db_mgr
                .set(DEFAULT_DB.to_string(), 0)
                .unwrap_or_else(|err| panic!("Could not populate database index file: {}", err));

            // Ensure the default database exists.
            self.write_db_file(
                0,
                DATABASE_META_FILE,
                &Database::create(DEFAULT_DB.to_string()).serialize(),
            )
            .unwrap_or_else(|err| panic!("Ensure the default database exists: {}", err));

            // Ensure the table-index file exists.
            self.ensure_db_file(0, TABLE_INDEX_FILE, || {
                let mut buffer = 0u128.serialize();
                buffer.append(&mut <Self as TableManager>::TableIndex::default().serialize());
                buffer
            })
            .unwrap_or_else(|err| panic!("Ensure the table-index file exists: {}", err));

            let mut bytes = 1u128.serialize();
            bytes.append(&mut db_mgr.serialize());
            bytes
        })?;

        Ok(())
    }
}

impl Manager for Persistent {}

impl PermissionManager for Persistent {
    type PermissionIndex = BTreeIndex<u128, Permission>;

    /// Retrieve the permission struct that governs CRUD operations on roles.
    fn get_role_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.read_file(ROLE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_role_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let file = self.read_file(ROLE_PERMS_FILE).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_file(ROLE_PERMS_FILE, &index.serialize())
    }

    fn get_role_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let file = self.read_file(ROLE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on databases.
    fn get_global_db_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.read_file(DATABASE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_db_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let file = self.read_file(DATABASE_PERMS_FILE).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_file(DATABASE_PERMS_FILE, &index.serialize())
    }

    fn get_global_db_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let file = self.read_file(DATABASE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    fn get_db_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .read_db_file(database_id, DATABASE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self
            .read_db_file(database_id, DATABASE_PERMS_FILE)
            .unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_db_file(database_id, DATABASE_PERMS_FILE, &index.serialize())
    }

    fn get_db_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>> {
        let file = self
            .read_db_file(database_id, DATABASE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on all tables.
    fn get_global_table_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.read_file(TABLE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_table_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self.read_file(TABLE_PERMS_FILE).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_file(TABLE_PERMS_FILE, &index.serialize())
    }

    fn get_global_table_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let file = self.read_file(TABLE_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on tables within the given database.
    fn get_db_table_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .read_db_file(database_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self
            .read_db_file(database_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_db_file(database_id, TABLE_PERMS_FILE, &index.serialize())
    }

    fn get_db_table_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>> {
        let file = self
            .read_db_file(database_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on all records.
    fn get_global_record_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.read_file(RECORD_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_record_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self.read_file(RECORD_PERMS_FILE).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_file(RECORD_PERMS_FILE, &index.serialize())
    }

    fn get_global_record_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let file = self.read_file(RECORD_PERMS_FILE).unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on records within the given database.
    fn get_db_record_permissions(&self, role_id: u128, database_id: u128) -> Result<Permission> {
        let file = self
            .read_db_file(database_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self
            .read_db_file(database_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_db_file(database_id, RECORD_PERMS_FILE, &index.serialize())
    }

    fn get_db_record_permission_list(
        &self,
        database_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let file = self
            .read_db_file(database_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    /// Retrieve the permission struct that governs CRUD operations on records within the given database/table.
    fn get_db_table_record_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        let file = self
            .read_table_file(database_id, table_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_db_table_record_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self
            .read_table_file(database_id, table_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_table_file(database_id, table_id, RECORD_PERMS_FILE, &index.serialize())
    }

    fn get_db_table_record_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let file = self
            .read_table_file(database_id, table_id, RECORD_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }

    fn get_local_table_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        let file = self
            .read_table_file(database_id, table_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_local_table_permissions(
        &mut self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let file = self
            .read_table_file(database_id, table_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_table_file(database_id, table_id, TABLE_PERMS_FILE, &index.serialize())
    }

    fn get_local_table_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let file = self
            .read_table_file(database_id, table_id, TABLE_PERMS_FILE)
            .unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        let role_mgr = self.get_role_mgr();
        Ok(index.map(|(id, perm)| {
            let name = role_mgr
                .get(id)
                .and_then(|x| Role::deserialize(&x).ok().map(|y| y.name().to_string()))
                .unwrap_or_else(|| format!("<unknown {}>", id));
            (name, *perm)
        }))
    }
}

impl RoleManager for Persistent {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex = BTreeIndex<u128, Vec<u8>>;

    fn generate_role_rid(&mut self) -> u128 {
        let index_size = 0u128.serialize_len();
        let buffer = self
            .read_file_at(ROLE_INDEX_FILE.as_ref(), 0..index_size)
            .unwrap_or_else(|err| panic!("Could not read the Role ID counter: {}", err));
        let cid = u128::deserialize(&buffer)
            .unwrap_or_else(|err| panic!("Could not deserialize the Role ID counter: {}", err));
        self.write_file_at(ROLE_INDEX_FILE, 0, &(cid + 1).serialize())
            .unwrap_or_else(|err| panic!("Could not write the role index file.: {}", err));

        cid
    }

    fn get_role_mgr(&self) -> Self::RoleIndex {
        let role_file = self
            .read_file(ROLE_INDEX_FILE)
            .unwrap_or_else(|err| panic!("Role manager is missing: {}", err));

        Self::RoleIndex::deserialize(&role_file[0u128.serialize_len()..])
            .unwrap_or_else(|err| panic!("Could not deserialize role-index: {}", err))
    }

    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()> {
        self.write_file_at(
            ROLE_INDEX_FILE,
            0u128.serialize_len(),
            &role_mgr.serialize(),
        )
    }
}

/// The `DatabaseManager` trait defines the interface for managing databases in storage.
impl DatabaseManager for Persistent {
    type DbIndex = BTreeIndex<String, u128>;

    fn generate_database_id(&mut self) -> u128 {
        let index_size = 0u128.serialize_len();
        let buffer = self
            .read_file_at(DATABASE_INDEX_FILE.as_ref(), 0..index_size)
            .unwrap_or_else(|err| panic!("Could not read the Database ID counter: {}", err));
        let cid = u128::deserialize(&buffer)
            .unwrap_or_else(|err| panic!("Could not deserialize the Database ID counter: {}", err));
        self.write_file_at(DATABASE_INDEX_FILE, 0, &(cid + 1).serialize())
            .unwrap_or_else(|err| panic!("Could not write to database index file.: {}", err));

        cid
    }

    fn get_database_id(&self, database: &str) -> Option<u128> {
        self.get_db_mgr().get(&database.to_owned())
    }

    fn get_db_mgr(&self) -> Self::DbIndex {
        let db_file = self
            .read_file(DATABASE_INDEX_FILE)
            .unwrap_or_else(|err| panic!("Database index file is missing: {}", err));

        Self::DbIndex::deserialize(&db_file[0u128.serialize_len()..])
            .unwrap_or_else(|err| panic!("Could not deserialize database index: {}", err))
    }

    fn save_db_mgr(&mut self, db_mgr: Self::DbIndex) -> Result<()> {
        self.write_file_at(
            DATABASE_INDEX_FILE,
            0u128.serialize_len(),
            &db_mgr.serialize(),
        )
    }

    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()> {
        let database_id = self
            .get_database_id(database)
            .unwrap_or_else(|| self.generate_database_id());
        let mut db_mgr = self.get_db_mgr();
        db_mgr
            .set(database.to_string(), database_id)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_db_mgr(db_mgr)?;
        self.write_db_file(database_id, DATABASE_META_FILE, &buffer)?;

        // Initialize the table-index
        self.ensure_db_file(database_id, TABLE_INDEX_FILE, || {
            let mut buffer = 0u128.serialize();
            buffer.append(&mut <Self as TableManager>::TableIndex::default().serialize());
            buffer
        })?;

        self.ensure_db_file(database_id, DATABASE_PERMS_FILE, Vec::new)?;

        Ok(())
    }

    fn check_db_access(&mut self, database_id: u128, role: &str) -> Result<bool> {
        let (role_id, role) = self
            .get_role(role)
            .ok_or_else(|| Error::Index(format!("Could not get role {}", role)))?;
        Ok(
            role.is_superuser() || self.get_global_db_permissions(role_id)?.read() || {
                let lperms = self.get_db_permissions(role_id, database_id)?;
                lperms.read()
            },
        )
    }

    fn read_database_md(&mut self, database_id: u128) -> Result<Vec<u8>> {
        self.read_db_file(database_id, DATABASE_META_FILE)
    }

    fn list_database_names(&mut self) -> Result<Vec<String>> {
        let db_mgr = self.get_db_mgr();

        let mut names = vec![];
        let (key, _) = db_mgr
            .get_first()
            .unwrap_or_else(|| panic!("Get first database from list"));
        names.push(key);

        while let Some((key, _)) = db_mgr.get_next(
            names
                .last()
                .unwrap_or_else(|| panic!("Get next database from list")),
        ) {
            names.push(key);
        }

        Ok(names)
    }

    fn drop_database(&mut self, database: &str) -> Result<()> {
        let database = database.to_string();
        let mut db_mgr = self.get_db_mgr();
        if let Some(database_id) = db_mgr.get(&database) {
            self.remove_db_path(database_id, None)?;
        }
        db_mgr.delete(&database);
        self.save_db_mgr(db_mgr)?;
        Ok(())
    }
}

/// The `TableManager` trait defines the interface for managing tables in storage.
impl TableManager for Persistent {
    type TableIndex = BTreeIndex<String, u128>;

    fn generate_table_id(&mut self, database_id: u128) -> Result<u128> {
        let index_size = 0u128.serialize_len();
        let buffer = self
            .read_db_file_at(database_id, &PathBuf::from(TABLE_INDEX_FILE), 0..index_size)
            .unwrap_or_else(|err| panic!("Could not read the Database ID counter: {}", err));
        let cid = u128::deserialize(&buffer)
            .unwrap_or_else(|err| panic!("Could not deserialize the Database ID counter: {}", err));
        self.write_db_file_at(
            database_id,
            &PathBuf::from(TABLE_INDEX_FILE),
            0,
            &(cid + 1).serialize(),
        )?;

        Ok(cid)
    }

    fn get_table_mgr(&self, database_id: u128) -> Result<Self::TableIndex> {
        let tbl_file = self
            .read_db_file(database_id, TABLE_INDEX_FILE)
            .unwrap_or_else(|err| panic!("Table index file is missing: {}", err));

        Self::TableIndex::deserialize(&tbl_file[0u128.serialize_len()..]).map_err(|_| {
            Error::Read(format!(
                "Could not deserialize table index counter for {}",
                database_id
            ))
        })
    }

    fn save_table_mgr(&mut self, database_id: u128, table_mgr: Self::TableIndex) -> Result<()> {
        self.write_db_file_at(
            database_id,
            TABLE_INDEX_FILE,
            0u128.serialize_len(),
            &table_mgr.serialize(),
        )
    }

    fn write_table_md(&mut self, database_id: u128, table: &str, buffer: Vec<u8>) -> Result<u128> {
        let mut table_mgr = self.get_table_mgr(database_id)?;
        if !table_mgr.has(&table.to_string()) {
            table_mgr
                .set(table.to_string(), self.generate_table_id(database_id)?)
                .map_err(|err| Error::Index(err.to_string()))?;
            self.save_table_mgr(database_id, table_mgr)?;
        }
        let table_id = self.get_table_id(database_id, table).ok_or_else(|| {
            Error::Read(format!("Could not read table {}.{}", database_id, table))
        })?;
        self.ensure_table_dir(database_id, table_id, None)?;
        self.write_table_file(database_id, table_id, TABLE_META_FILE, &buffer)?;
        self.ensure_table_file(database_id, table_id, RECORD_DATA_FILE, || {
            0u128.serialize()
        })?;
        Ok(table_id)
    }

    fn read_table_md(&mut self, database_id: u128, table_id: u128) -> Result<Vec<u8>> {
        self.read_table_file(database_id, table_id, TABLE_META_FILE)
    }

    fn drop_table(&mut self, database_id: u128, table: &str) -> Result<()> {
        let table_id = self
            .get_table_id(database_id, table)
            .ok_or_else(|| Error::Read(format!("Could not read table {}", table)))?;

        let mut tbl_mgr = self.get_table_mgr(database_id)?;
        tbl_mgr.delete(&table.to_string());
        self.save_table_mgr(database_id, tbl_mgr)?;

        self.remove_table_path(database_id, table_id, None)
    }

    fn move_table(&mut self, database_id: u128, table: &str, to: &str) -> Result<()> {
        if self.get_table_id(database_id, table).is_none() {
            return Err(Error::Index(format!(
                "Table {}.{} does not exist",
                database_id, table
            )));
        }
        if self.get_table_id(database_id, to).is_some() {
            return Err(Error::Read(format!(
                "Table {}.{} already exists",
                database_id, table
            )));
        }

        let mut mgr = self.get_table_mgr(database_id)?;
        mgr.rekey(&table.to_string(), to.to_string())
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_table_mgr(database_id, mgr)?;

        Ok(())
    }
}

impl RecordManager for Persistent {
    type IndexManager = BTreeIndex<PrimaryKey, (TupleStart, TupleLen)>;

    fn get_index_mgr(&mut self, database_id: u128, table_id: u128) -> Self::IndexManager {
        let index_file = self
            .read_table_file(database_id, table_id, RECORD_INDEX_FILE)
            .unwrap_or_default();
        BTreeIndex::deserialize(&index_file).unwrap_or_else(|_| Self::IndexManager::default())
    }

    fn save_index_mgr(
        &mut self,
        database_id: u128,
        table_id: u128,
        index_mgr: &Self::IndexManager,
    ) -> Result<()> {
        self.write_table_file(
            database_id,
            table_id,
            RECORD_INDEX_FILE,
            &index_mgr.serialize(),
        )?;
        Ok(())
    }

    fn add_record(
        &mut self,
        database_id: u128,
        table_id: u128,
        pkey: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        self.ensure_table_file(database_id, table_id, RECORD_DATA_FILE, || {
            0u128.serialize()
        })?;

        // The number of records in the file
        let counter = u128::deserialize(&self.read_table_file_at(
            database_id,
            table_id,
            RECORD_DATA_FILE,
            0..0u128.serialize_len(),
        )?)
        .map_err(|_| Error::Index(String::from("Could not deserialize record counter")))?;

        // The location where the record starts
        let (insert_location, insert_size) =
            self.append_table_file(database_id, table_id, RECORD_DATA_FILE, &buffer)?;

        self.write_table_file_at(
            database_id,
            table_id,
            RECORD_DATA_FILE,
            0,
            &(counter + 1).serialize(),
        )?;

        let pkey = pkey.unwrap_or_else(|| counter.serialize());

        // The counter is used as an index, here
        self.with_index_mgr_mut(database_id, table_id, {
            move |index_mgr| {
                if index_mgr.has(&pkey) {
                    return Err(Error::Index(String::from(
                        "Duplicate index during insertion",
                    )));
                }
                index_mgr
                    .set(pkey, (insert_location, insert_size))
                    .map_err(|err| Error::Index(err.to_string()))?;
                Ok(())
            }
        })?
    }

    fn read_first_record(
        &mut self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) =
            match self.with_index_mgr(database_id, table_id, |im| im.get_first()) {
                Some(value) => value,
                None => return Ok(None),
            };

        Ok(Some((
            key,
            self.read_table_file_at(database_id, table_id, RECORD_DATA_FILE, start..start + size)?,
        )))
    }

    fn read_next_record(
        &mut self,
        database_id: u128,
        table_id: u128,
        key: &PrimaryKey,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) =
            match self.with_index_mgr(database_id, table_id, |im| im.get_next(key)) {
                Some(value) => value,
                None => return Ok(None),
            };

        Ok(Some((
            key,
            self.read_table_file_at(database_id, table_id, RECORD_DATA_FILE, start..start + size)?,
        )))
    }

    fn read_record(
        &mut self,
        database_id: u128,
        table_id: u128,
        key: &PrimaryKey,
    ) -> Result<Option<Vec<u8>>> {
        let (read_location, read_len) =
            match self.with_index_mgr(database_id, table_id, |im| im.get(key)) {
                None => return Err(Error::Read(String::from("Could not read record key"))),
                Some(s) => s,
            };

        Ok(Some(self.read_table_file_at(
            database_id,
            table_id,
            RECORD_DATA_FILE,
            read_location..read_location + read_len,
        )?))
    }

    fn update_record(
        &mut self,
        database_id: u128,
        table_id: u128,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let new_key = new_key.unwrap_or_else(|| old_key.clone());
        let (insert_location, insert_size) =
            self.append_table_file(database_id, table_id, RECORD_DATA_FILE, &buffer)?;

        // The counter is used as an index, here
        self.with_index_mgr_mut(database_id, table_id, |index_mgr| {
            if old_key != new_key && index_mgr.has(&new_key) {
                return Err(Error::Index(String::from("Could not rekey indexes")));
            }

            index_mgr
                .rekey(&old_key, new_key.clone())
                .map_err(|err| Error::Index(err.to_string()))?;
            index_mgr
                .set(new_key, (insert_location, insert_size))
                .map_err(|err| Error::Index(err.to_string()))?;

            Ok(())
        })?
    }

    fn delete_record(&mut self, database_id: u128, table_id: u128, key: &PrimaryKey) -> Result<()> {
        self.with_index_mgr_mut(database_id, table_id, |index_mgr| {
            index_mgr.delete(key);
        });
        Ok(())
    }

    fn rekey(
        &mut self,
        database_id: u128,
        table_id: u128,
        reset: Vec<(PrimaryKey, PrimaryKey)>,
    ) -> Result<()> {
        let reset_ref = &reset;
        let index_mgr = self.with_index_mgr(database_id, table_id, move |old_index_mgr| {
            let mut new_index_mgr = Self::IndexManager::default();

            for (old_pkey, new_pkey) in reset_ref {
                let value = old_index_mgr
                    .get(old_pkey)
                    .ok_or_else(|| Error::Index(String::from("Could not get record key")))?;
                if new_index_mgr.has(new_pkey) {
                    return Err(Error::Index(String::from(
                        "A conflicting key has prevented the operation",
                    )));
                }
                new_index_mgr
                    .set(new_pkey.clone(), value)
                    .map_err(|err| Error::Index(err.to_string()))?;
            }

            Ok(new_index_mgr)
        })?;

        self.save_index_mgr(database_id, table_id, &index_mgr)?;
        self.table_indexes.put((database_id, table_id), index_mgr);

        Ok(())
    }
}

impl StagingManager for Persistent {
    /// Creates a staged index file that can be accepted or discarded later.
    fn create_staged_index(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        self.ensure_table_file(database_id, table_id, RECORD_INDEX_FILE, Vec::new)?;
        self.copy_table_file(
            database_id,
            table_id,
            RECORD_INDEX_FILE.as_ref(),
            RECORD_INDEX_FILE_BAK.as_ref(),
        )
    }

    /// Deletes the backup index file and makes the staged one permanent.
    fn accept_staged_index(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        self.remove_table_file(database_id, table_id, RECORD_INDEX_FILE_BAK.as_ref())
    }

    /// Discards the staged index and restores the backup index file.
    fn discard_staged_index(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        if !self.is_table_file(database_id, table_id, RECORD_INDEX_FILE_BAK.as_ref()) {
            return Ok(());
        }

        self.table_indexes.take(&(database_id, table_id));
        self.remove_table_file(database_id, table_id, RECORD_INDEX_FILE.as_ref())
            .ok();
        self.copy_table_file(
            database_id,
            table_id,
            RECORD_INDEX_FILE_BAK.as_ref(),
            RECORD_INDEX_FILE.as_ref(),
        )?;
        self.remove_table_file(database_id, table_id, RECORD_INDEX_FILE_BAK.as_ref())?;

        Ok(())
    }

    // --

    fn create_staged_metadata(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        self.copy_table_file(
            database_id,
            table_id,
            TABLE_META_FILE.as_ref(),
            TABLE_META_FILE_BAK.as_ref(),
        )
    }

    fn accept_staged_metadata(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        self.remove_table_file(database_id, table_id, TABLE_META_FILE_BAK.as_ref())
    }

    fn discard_staged_metadata(&mut self, database_id: u128, table_id: u128) -> Result<()> {
        if !self.is_table_file(database_id, table_id, TABLE_META_FILE_BAK.as_ref()) {
            return Ok(());
        }

        self.remove_table_file(database_id, table_id, TABLE_META_FILE.as_ref())
            .ok();
        self.copy_table_file(
            database_id,
            table_id,
            TABLE_META_FILE_BAK.as_ref(),
            TABLE_META_FILE.as_ref(),
        )?;
        self.remove_table_file(database_id, table_id, TABLE_META_FILE_BAK.as_ref())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::password_hash;
    use crate::data::{DataType, DataValue, Database, Field, Table};

    impl Persistent {
        pub fn new(data_root: impl Into<PathBuf>) -> Self {
            let data_root = data_root.into();
            let mut db = Self {
                data_root,
                ..Default::default()
            };

            db.initialize().unwrap_or_else(|_| {
                panic!(
                    "Could not initialize database in {}",
                    db.data_root.to_str().unwrap_or("<INVALID>")
                )
            });

            db
        }
    }

    fn get_dbs() -> (PathBuf, Persistent) {
        // Generate a random-ish number for the temp directory.
        let ptr = Box::into_raw(Box::new(0)) as usize;
        let dir = std::env::temp_dir().join(format!("db-{}", ptr));

        if dir.exists() {
            std::fs::remove_dir_all(&dir).ok();
        }

        let dbs = Persistent::new(dir.clone());

        (dir, dbs)
    }

    #[test]
    fn test_initialization() {
        let (dir, _) = get_dbs();
        assert!(dir.exists());
    }

    #[test]
    fn test_generate_role_rid() {
        let (_, mut dbs) = get_dbs();

        assert_ne!(dbs.generate_role_rid(), dbs.generate_role_rid());
    }

    #[test]
    fn test_get_role() {
        let (_, dbs) = get_dbs();

        let (id, role) = dbs
            .get_role(DEFAULT_USER)
            .unwrap_or_else(|| panic!("Got role"));

        assert_eq!((id, role.name()), (0, DEFAULT_USER));
    }

    #[test]
    fn test_get_role_mgr() {
        let (_, dbs) = get_dbs();

        let mut role_mgr = <Persistent as RoleManager>::RoleIndex::default();
        role_mgr
            .set(
                0,
                Role::create_superuser(
                    DEFAULT_USER.to_string(),
                    password_hash(DEFAULT_PASS)
                        .unwrap_or_else(|err| panic!("Generate password: {}", err)),
                )
                .serialize(),
            )
            .unwrap();

        assert_eq!(dbs.get_role_mgr(), role_mgr);
    }

    #[test]
    fn test_save_role_mgr() {
        let (dir, mut dbs) = get_dbs();

        let file_data_one = dbs
            .read_file(&dir.join(ROLE_INDEX_FILE))
            .expect("Read file data one");

        let mut role_mgr = dbs.get_role_mgr();
        role_mgr
            .set(
                1,
                Role::create(
                    "foo".to_string(),
                    password_hash("bar").expect("Generate password"),
                )
                .serialize(),
            )
            .unwrap();
        dbs.save_role_mgr(role_mgr)
            .expect("Save the database role manager");

        let file_data_two = dbs
            .read_file(&dir.join(ROLE_INDEX_FILE))
            .expect("Read file data two");

        assert_ne!(file_data_one, file_data_two);
    }

    #[test]
    fn test_check_role_password() {
        let (_, dbs) = get_dbs();

        assert_eq!(
            dbs.check_role_password(DEFAULT_USER, DEFAULT_PASS),
            Ok(true)
        );
        assert_eq!(dbs.check_role_password(DEFAULT_USER, "foo_bar"), Ok(false));
    }

    #[test]
    fn test_change_role_password() {
        let (_, mut dbs) = get_dbs();

        assert_eq!(dbs.change_role_password(DEFAULT_USER, "foo_bar"), Ok(()));
        assert_eq!(dbs.check_role_password(DEFAULT_USER, "foo_bar"), Ok(true));
        assert_eq!(
            dbs.check_role_password(DEFAULT_USER, DEFAULT_PASS),
            Ok(false)
        );
    }

    #[test]
    fn test_change_role_name() {
        let (_, mut dbs) = get_dbs();

        assert_eq!(dbs.change_role_name(DEFAULT_USER, "newname"), Ok(()));
        assert_eq!(
            dbs.change_role_name(DEFAULT_USER, "newname"),
            Err(Error::Index(format!(
                "Could not rename role {} to {} because the name is already taken",
                DEFAULT_USER, "newname"
            )))
        );
        assert_eq!(dbs.change_role_name("newname", DEFAULT_USER), Ok(()));

        dbs.create_role(Role::create(
            "newname".to_string(),
            password_hash("testpass").expect("Generate password"),
        ))
        .expect("Could not create new role");

        assert_eq!(
            dbs.change_role_name("newname", DEFAULT_USER),
            Err(Error::Index(format!(
                "Could not rename role {} to {} because the name is already taken",
                "newname", DEFAULT_USER
            )))
        );
    }

    #[test]
    fn test_set_superuser() {
        let (_, mut dbs) = get_dbs();

        dbs.create_role(Role::create(
            "newname".to_string(),
            password_hash("testpass").expect("Generate password"),
        ))
        .expect("Could not create new role");

        assert_eq!(dbs.set_superuser("newname", true), Ok(()));
        assert!(dbs
            .get_role("newname")
            .expect("Could not retrieve user")
            .1
            .is_superuser());
    }

    #[test]
    fn test_create_role() {
        let (_, mut dbs) = get_dbs();

        let role = Role::create(
            "newname".to_string(),
            password_hash("testpass").expect("Generate password"),
        );
        dbs.create_role(role.clone())
            .expect("Could not create new role");

        assert_eq!(dbs.get_role("newname"), Some((1, role)));
    }

    #[test]
    fn test_list_roles() {
        let (_, mut dbs) = get_dbs();

        let role = Role::create(
            "newname".to_string(),
            password_hash("testpass").expect("Generate password"),
        );
        dbs.create_role(role).expect("Could not create new role");

        assert_eq!(
            dbs.list_roles(),
            Ok(vec![DEFAULT_USER.to_string(), "newname".to_string()])
        );
    }

    #[test]
    fn test_drop_role() {
        let (_, mut dbs) = get_dbs();

        let role = Role::create(
            "newname".to_string(),
            password_hash("testpass").expect("Generate password"),
        );
        dbs.create_role(role.clone())
            .expect("Could not create new role");

        assert_eq!(dbs.get_role("newname"), Some((1, role)));

        dbs.drop_role("newname").expect("Drop the role");

        assert_eq!(dbs.get_role("newname"), None);
        assert_eq!(dbs.list_roles(), Ok(vec![DEFAULT_USER.to_string()]));
    }

    #[test]
    fn test_generate_database_id() {
        let (_, mut dbs) = get_dbs();
        assert_ne!(dbs.generate_database_id(), dbs.generate_database_id());
    }

    #[test]
    fn test_get_database_id() {
        let (_, mut dbs) = get_dbs();
        assert_eq!(dbs.get_database_id(DEFAULT_DB), Some(0));
        assert!(dbs.get_database_id("newdb").is_none());

        dbs.write_database_md("newdb", Database::create("newdb".to_owned()).serialize())
            .expect("Create the new database");

        assert_eq!(dbs.get_database_id(DEFAULT_DB), Some(0));
        assert!(dbs.get_database_id("newdb").is_some());
        assert_ne!(
            dbs.get_database_id(DEFAULT_DB),
            dbs.get_database_id("newdb")
        );

        dbs.drop_database("newdb").expect("Drop the newdb database");

        assert_eq!(dbs.get_database_id(DEFAULT_DB), Some(0));
        assert!(dbs.get_database_id("newdb").is_none());
    }

    #[test]
    fn test_get_db_mgr() {
        let (_, dbs) = get_dbs();

        let mut db_mgr = <Persistent as DatabaseManager>::DbIndex::default();
        db_mgr.set(DEFAULT_DB.to_string(), 0).unwrap();

        assert_eq!(dbs.get_db_mgr(), db_mgr);
    }

    #[test]
    fn test_save_db_mgr() {
        let (_, mut dbs) = get_dbs();

        let mut db_mgr = dbs.get_db_mgr();
        db_mgr.set("foo".to_string(), 1).unwrap();
        dbs.save_db_mgr(db_mgr).expect("Save the DB Manager");

        let mut db_mgr = <Persistent as DatabaseManager>::DbIndex::default();
        db_mgr.set(DEFAULT_DB.to_string(), 0).unwrap();
        db_mgr.set("foo".to_string(), 1).unwrap();

        assert_eq!(dbs.get_db_mgr(), db_mgr);
    }

    #[test]
    fn test_write_database_md() {
        let (_, mut dbs) = get_dbs();

        dbs.write_database_md("newdb", Database::create("newdb".to_string()).serialize())
            .expect("Create the new database");

        assert_ne!(
            dbs.get_database_id(DEFAULT_DB),
            dbs.get_database_id("newdb")
        );
        assert!(dbs.get_database_id("newdb").is_some());
    }

    #[test]
    fn test_check_db_access() {
        let (_, mut dbs) = get_dbs();
        dbs.create_role(Role::create(
            "foo".to_string(),
            password_hash("test").expect("Generate password"),
        ))
        .expect("Create a new role");
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        assert_eq!(dbs.check_db_access(database_id, DEFAULT_USER), Ok(true));
        assert_eq!(dbs.check_db_access(database_id, "foo"), Ok(false));
        assert!(dbs.check_db_access(database_id, "bar").is_err());
    }

    #[test]
    fn test_read_database_md() {
        let (_, mut dbs) = get_dbs();
        let db = Database::create(DEFAULT_DB.to_string()).serialize();
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        assert!(dbs.get_database_id("foo").is_none());
        assert_eq!(dbs.read_database_md(database_id), Ok(db));
    }

    #[test]
    fn test_list_database_names() {
        let (_, mut dbs) = get_dbs();

        dbs.write_database_md("newdb", Database::create("newdb".to_string()).serialize())
            .expect("Create the new database");

        assert_eq!(
            dbs.list_database_names(),
            Ok(vec![DEFAULT_DB.to_string(), "newdb".to_string()])
        );
    }

    #[test]
    fn test_drop_database() {
        let (_, mut dbs) = get_dbs();

        dbs.write_database_md("newdb", Database::create("newdb".to_string()).serialize())
            .expect("Create the new database");

        assert_eq!(
            dbs.list_database_names(),
            Ok(vec![DEFAULT_DB.to_string(), "newdb".to_string()])
        );

        dbs.drop_database("newdb").expect("Drop the database");

        assert_eq!(dbs.list_database_names(), Ok(vec![DEFAULT_DB.to_string()]));
        assert!(dbs.get_database_id("foo").is_none());
    }

    #[test]
    fn test_generate_table_id() {
        let (_, mut dbs) = get_dbs();
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        assert_ne!(
            dbs.generate_table_id(database_id),
            dbs.generate_table_id(database_id)
        );
    }

    #[test]
    fn test_get_table_id() {
        let (_, mut dbs) = get_dbs();

        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        assert_eq!(dbs.get_table_id(database_id, "tablename"), None);

        let mut table_mgr = dbs.get_table_mgr(database_id).expect("Table manager");
        table_mgr.set("tablename".to_string(), 1).unwrap();
        dbs.save_table_mgr(database_id, table_mgr).expect("Save");

        assert_eq!(dbs.get_table_id(database_id, "tablename"), Some(1));
    }

    #[test]
    fn test_get_table_mgr() {
        let (_, dbs) = get_dbs();
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        dbs.get_table_mgr(database_id).expect("Table manager");
        assert!(dbs.get_database_id("foo").is_none());
    }

    #[test]
    fn test_save_table_mgr() {
        let (_, mut dbs) = get_dbs();
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        let mut table_mgr = dbs.get_table_mgr(database_id).expect("Table manager");
        table_mgr.set("tablename".to_string(), 1).unwrap();
        let table_mgr_two =
            <Persistent as TableManager>::TableIndex::deserialize(&table_mgr.serialize())
                .expect("Clone table manager");
        dbs.save_table_mgr(database_id, table_mgr).expect("Save");

        assert_eq!(dbs.get_table_mgr(database_id), Ok(table_mgr_two));
    }

    #[test]
    fn test_write_table_md() {
        let (_, mut dbs) = get_dbs();
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        dbs.write_table_md(database_id, "tablename", table.serialize())
            .expect("Write table");
        let table_id = dbs
            .get_table_id(database_id, "tablename")
            .expect("Table ID");

        assert_eq!(
            dbs.read_table_md(database_id, table_id),
            Ok(table.serialize())
        );
    }

    #[test]
    fn test_read_table_md() {
        let (_, mut dbs) = get_dbs();
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        assert!(dbs.read_table_md(database_id, 999_999).is_err());
        let table_id = dbs
            .write_table_md(database_id, "tablename", table.serialize())
            .expect("Write table");
        assert_eq!(
            dbs.read_table_md(database_id, table_id),
            Ok(table.serialize())
        );
    }

    #[test]
    fn test_list_table_names() {
        let (_, mut dbs) = get_dbs();
        let table = Table::create(
            vec![Field::create("tablename".to_string(), DataType::Null)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        assert_eq!(dbs.list_table_names(database_id), Ok(vec![]));

        dbs.write_table_md(database_id, "tablename", table.serialize())
            .expect("Write table");

        assert_eq!(
            dbs.list_table_names(database_id),
            Ok(vec!["tablename".to_string()])
        );
        assert!(dbs.get_database_id("foo").is_none());
    }

    #[test]
    fn test_drop_table() {
        let (_, mut dbs) = get_dbs();
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        dbs.write_table_md(database_id, "tablename", table.serialize())
            .expect("Write table");
        let table_id = dbs
            .get_table_id(database_id, "tablename")
            .expect("Table ID");

        dbs.drop_table(database_id, "tablename")
            .expect("Dropped the table");

        assert_eq!(dbs.list_table_names(database_id), Ok(vec![]));
        assert!(dbs.read_table_md(database_id, table_id).is_err());
        assert_eq!(dbs.get_table_id(database_id, "tablename"), None);
    }

    #[test]
    fn test_move_table() {
        let (_, mut dbs) = get_dbs();
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        let table_id = dbs
            .write_table_md(database_id, "tablename", table.serialize())
            .expect("Write table");

        dbs.move_table(database_id, "tablename", "newname")
            .expect("Moved the table");

        assert_eq!(
            dbs.list_table_names(database_id),
            Ok(vec!["newname".to_string()])
        );

        assert!(dbs.read_table_md(database_id, table_id).is_ok());
        assert_eq!(dbs.get_table_id(database_id, "tablename"), None);
        assert_eq!(dbs.get_table_id(database_id, "newname"), Some(table_id));
    }

    #[test]
    fn test_get_index_mgr() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![
                Field::create(String::from("field_a"), DataType::Integer),
                Field::create(String::from("field_b"), DataType::Integer),
            ],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        dbs.write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");
        let table_id = dbs
            .get_table_id(database_id, "tablename")
            .expect("Table ID");

        assert_eq!(
            dbs.get_index_mgr(database_id, table_id),
            <Persistent as RecordManager>::IndexManager::default()
        );
    }

    #[test]
    fn test_save_index_mgr() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![
                Field::create(String::from("field_a"), DataType::Integer),
                Field::create(String::from("field_b"), DataType::Integer),
            ],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        let mut index_mgr = <Persistent as RecordManager>::IndexManager::default();
        index_mgr.set(vec![1, 2, 3, 4], (123, 456)).unwrap();

        dbs.save_index_mgr(
            database_id,
            table_id,
            &<Persistent as RecordManager>::IndexManager::deserialize(&index_mgr.serialize())
                .expect("deserialization"),
        )
        .expect("Save the index manager");

        assert_eq!(dbs.get_index_mgr(database_id, table_id), index_mgr);
    }

    #[test]
    fn test_rekey() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert!(dbs
            .read_record(database_id, table_id, &vec![1, 2, 3, 4])
            .is_ok());
        assert!(dbs
            .read_record(database_id, table_id, &vec![4, 3, 2, 1])
            .is_err());

        dbs.rekey(
            database_id,
            table_id,
            vec![(vec![1, 2, 3, 4], vec![4, 3, 2, 1])],
        )
        .expect("Finish rekey");

        assert!(dbs
            .read_record(database_id, table_id, &vec![1, 2, 3, 4])
            .is_err());
        assert!(dbs
            .read_record(database_id, table_id, &vec![4, 3, 2, 1])
            .is_ok());
    }

    #[test]
    fn test_add_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert!(dbs
            .add_record(
                database_id,
                table_id,
                Some(vec![1, 2, 3, 4]),
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(2))
                    .expect("Serialization")]
                .serialize(),
            )
            .is_err());

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add second record");
    }

    #[test]
    fn test_read_first_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");
        dbs.add_record(
            database_id,
            table_id,
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert_eq!(
            dbs.read_first_record(database_id, table_id),
            Ok(Some((
                vec![1, 2, 3, 4],
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(1))
                    .expect("Serialization")]
                .serialize(),
            )))
        );
    }

    #[test]
    fn test_read_next_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");

        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");
        dbs.add_record(
            database_id,
            table_id,
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert_eq!(
            dbs.read_next_record(database_id, table_id, &vec![1, 2, 3, 4]),
            Ok(Some((
                vec![2, 2, 3, 4],
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(1))
                    .expect("Serialization")]
                .serialize(),
            )))
        );
    }

    #[test]
    fn test_read_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");
        dbs.add_record(
            database_id,
            table_id,
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(2))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add second record");

        assert_eq!(
            dbs.read_record(database_id, table_id, &vec![1, 2, 3, 4]),
            Ok(Some(
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(1))
                    .expect("Serialization")]
                .serialize()
            ))
        );
        assert_eq!(
            dbs.read_record(database_id, table_id, &vec![2, 2, 3, 4]),
            Ok(Some(
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(2))
                    .expect("Serialization")]
                .serialize()
            ))
        );
        assert!(dbs
            .read_record(database_id, table_id, &vec![4, 3, 2, 1])
            .is_err());
    }

    #[test]
    fn test_update_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert_eq!(
            dbs.read_record(database_id, table_id, &vec![1, 2, 3, 4]),
            Ok(Some(
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(1))
                    .expect("Serialization")]
                .serialize()
            ))
        );

        dbs.update_record(
            database_id,
            table_id,
            vec![1, 2, 3, 4],
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(2))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Update");

        assert_eq!(
            dbs.read_record(database_id, table_id, &vec![2, 2, 3, 4]),
            Ok(Some(
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(2))
                    .expect("Serialization")]
                .serialize()
            ))
        );
    }

    #[test]
    fn test_delete_record() {
        let (_, mut dbs) = get_dbs();
        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Default database ID");
        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        assert_eq!(
            dbs.read_record(database_id, table_id, &vec![1, 2, 3, 4]),
            Ok(Some(
                vec![DataType::Integer
                    .serialize_value(&DataValue::Integer(1))
                    .expect("Serialization")]
                .serialize()
            ))
        );

        dbs.delete_record(database_id, table_id, &vec![1, 2, 3, 4])
            .expect("Update");

        assert!(dbs
            .read_record(database_id, table_id, &vec![1, 2, 3, 4])
            .is_err());
    }

    #[test]
    fn test_get_role_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(dbs.get_role_permissions(0), Ok(Permission::default()));
    }

    #[test]
    fn test_set_role_permissions() {
        let (_, mut dbs) = get_dbs();

        let perms = Permission::from(0b1010);
        assert!(dbs.set_role_permissions(1, perms).is_ok());
        assert_eq!(dbs.get_role_permissions(1), Ok(perms));
    }

    #[test]
    fn test_get_global_db_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(dbs.get_global_db_permissions(0), Ok(Permission::default()));
        assert_eq!(dbs.get_global_db_permissions(1), Ok(Permission::default()));
    }

    #[test]
    fn test_set_global_db_permissions() {
        let (_, mut dbs) = get_dbs();

        let perms = Permission::from(0b1010);
        assert!(dbs.set_global_db_permissions(1, perms).is_ok());
        assert_eq!(dbs.get_global_db_permissions(1), Ok(perms));
    }

    #[test]
    fn test_get_db_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(dbs.get_db_permissions(0, 0), Ok(Permission::default()));
        assert_eq!(dbs.get_db_permissions(1, 0), Ok(Permission::default()));
        assert_eq!(dbs.get_db_permissions(0, 1), Ok(Permission::default()));
        assert_eq!(dbs.get_db_permissions(1, 1), Ok(Permission::default()));
    }

    #[test]
    fn test_set_db_permissions() {
        let (_, mut dbs) = get_dbs();

        let rid = dbs.get_role(DEFAULT_USER).expect("Get default role").0;
        let perms = Permission::from(0b1010);

        assert!(dbs.set_db_permissions(rid, 0, perms).is_ok());
        assert_eq!(dbs.get_db_permissions(rid, 0), Ok(perms));
    }

    #[test]
    fn test_get_global_table_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(
            dbs.get_global_table_permissions(0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_global_table_permissions(1),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_global_table_permissions() {
        let (_, mut dbs) = get_dbs();

        let perms = Permission::from(0b1010);
        assert!(dbs.set_global_table_permissions(1, perms).is_ok());
        assert_eq!(dbs.get_global_table_permissions(1), Ok(perms));
    }

    #[test]
    fn test_get_db_table_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(
            dbs.get_db_table_permissions(0, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_table_permissions(1, 0),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_db_table_permissions() {
        let (_, mut dbs) = get_dbs();
        let perms = Permission::from(0b1010);

        assert!(dbs.set_db_table_permissions(1, 0, perms).is_ok());
        assert_eq!(dbs.get_db_table_permissions(1, 0), Ok(perms));
    }

    #[test]
    fn test_get_global_record_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(
            dbs.get_global_record_permissions(0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_global_record_permissions(1),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_global_record_permissions() {
        let (_, mut dbs) = get_dbs();

        let perms = Permission::from(0b1010);
        assert!(dbs.set_global_record_permissions(1, perms).is_ok());
        assert_eq!(dbs.get_global_record_permissions(1), Ok(perms));
    }

    #[test]
    fn test_get_db_record_permissions() {
        let (_, dbs) = get_dbs();

        assert_eq!(
            dbs.get_db_record_permissions(0, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_record_permissions(1, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_record_permissions(0, 1),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_record_permissions(1, 1),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_db_record_permissions() {
        let (_, mut dbs) = get_dbs();

        let perms = Permission::from(0b1010);
        assert!(dbs.set_db_record_permissions(1, 0, perms).is_ok());
        assert_eq!(dbs.get_db_record_permissions(1, 0), Ok(perms));
    }

    #[test]
    fn test_get_db_table_record_permissions() {
        let (_, mut dbs) = get_dbs();
        let role_id = dbs.get_role(DEFAULT_USER).expect("Get default role").0;
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Get default database");
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );

        assert_eq!(
            dbs.get_db_table_record_permissions(role_id, database_id, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_table_record_permissions(role_id, database_id + 1, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_table_record_permissions(role_id + 1, database_id, 0),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_table_record_permissions(role_id + 1, database_id + 1, 0),
            Ok(Permission::default())
        );

        dbs.write_table_md(database_id, "testtable", table.serialize())
            .expect("Write table metadata");
        let tid = dbs
            .get_table_id(database_id, "testtable")
            .expect("Table ID");

        assert_eq!(
            dbs.get_db_table_record_permissions(role_id, database_id, tid),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_db_table_record_permissions(role_id + 1, database_id, tid),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_db_table_record_permissions() {
        let (_, mut dbs) = get_dbs();
        let role_id = dbs.get_role(DEFAULT_USER).expect("Get default role").0;
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Get default database");
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );

        dbs.write_table_md(database_id, "testtable", table.serialize())
            .expect("Write table metadata");
        let tid = dbs
            .get_table_id(database_id, "testtable")
            .expect("Table ID");
        let perms = Permission::from(0b1010);

        dbs.set_db_table_record_permissions(role_id, database_id, tid, perms)
            .expect("Write permissions");

        assert_eq!(
            dbs.get_db_table_record_permissions(role_id, database_id, tid),
            Ok(perms)
        );
        assert_eq!(
            dbs.get_db_table_record_permissions(role_id + 1, database_id, tid),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_get_local_table_permissions() {
        let (_, mut dbs) = get_dbs();
        let role_id = dbs.get_role(DEFAULT_USER).expect("Get default role").0;
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Get default database");
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );

        assert_eq!(
            dbs.get_local_table_permissions(role_id, database_id, 0),
            Ok(Permission::default())
        );

        dbs.write_table_md(database_id, "testtable", table.serialize())
            .expect("Write table metadata");
        let tid = dbs
            .get_table_id(database_id, "testtable")
            .expect("Table ID");

        assert_eq!(
            dbs.get_local_table_permissions(role_id, database_id, tid),
            Ok(Permission::default())
        );
        assert_eq!(
            dbs.get_local_table_permissions(role_id + 1, database_id, tid),
            Ok(Permission::default())
        );
    }

    #[test]
    fn test_set_local_table_permissions() {
        let (_, mut dbs) = get_dbs();
        let role_id = dbs.get_role(DEFAULT_USER).expect("Get default role").0;
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Get default database");
        let table = Table::create(
            vec![Field::create("testname".to_string(), DataType::Null)],
            vec![],
        );
        let perms = Permission::from(0b1010);

        assert!(dbs
            .set_local_table_permissions(role_id, database_id, 0, perms)
            .is_err());
        assert!(dbs
            .set_local_table_permissions(role_id + 1, database_id, 0, perms)
            .is_err());
        assert!(dbs
            .set_local_table_permissions(role_id, database_id + 1, 0, perms)
            .is_err());
        assert!(dbs
            .set_local_table_permissions(role_id + 1, database_id + 1, 0, perms)
            .is_err());

        dbs.write_table_md(database_id, "testtable", table.serialize())
            .expect("Write table metadata");
        let tid = dbs
            .get_table_id(database_id, "testtable")
            .expect("Table ID");

        dbs.set_local_table_permissions(role_id, database_id, tid, perms)
            .expect("Set local permissions");
        dbs.set_local_table_permissions(role_id, database_id, tid + 1, perms)
            .expect_err("Invalid table");
        dbs.set_local_table_permissions(role_id, database_id + 1, tid, perms)
            .expect_err("Invalid database");

        assert_eq!(
            dbs.get_local_table_permissions(role_id, database_id, tid),
            Ok(perms)
        );
        assert_eq!(
            dbs.get_local_table_permissions(role_id + 1, database_id, tid),
            Ok(Permission::default())
        );

        dbs.set_local_table_permissions(role_id + 1, database_id, tid, perms)
            .expect("Preset local permissions");

        assert_eq!(
            dbs.get_local_table_permissions(role_id, database_id, tid),
            Ok(perms)
        );
        assert_eq!(
            dbs.get_local_table_permissions(role_id + 1, database_id, tid),
            Ok(perms)
        );
    }

    /// Creates a temporary table for the given database and table pair.
    #[test]
    fn test_temp_table_processing() {
        let (_, mut dbs) = get_dbs();
        let database_id = dbs
            .get_database_id(DEFAULT_DB)
            .expect("Get default database");

        let table_metadata = Table::create(
            vec![Field::create(String::from("field_a"), DataType::Integer)],
            vec![],
        );
        let table_id = dbs
            .write_table_md(database_id, "tablename", table_metadata.serialize())
            .expect("Table written");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![1, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        dbs.create_staged_index(database_id, table_id)
            .expect("Retrieve temp-table-ID");
        dbs.truncate_table(database_id, table_id)
            .expect("Truncate table");

        dbs.add_record(
            database_id,
            table_id,
            Some(vec![2, 2, 3, 4]),
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize(),
        )
        .expect("Add record");

        dbs.accept_staged_index(database_id, table_id)
            .expect("Staged index is saved");

        dbs.read_record(database_id, table_id, &vec![1, 2, 3, 4])
            .expect_err("Should not fail to get the record");

        let record = dbs
            .read_record(database_id, table_id, &vec![2, 2, 3, 4])
            .expect("Retrieve the record")
            .expect("Unwrap the record");

        assert_eq!(
            record,
            vec![DataType::Integer
                .serialize_value(&DataValue::Integer(1))
                .expect("Serialization")]
            .serialize()
        );
    }
}
