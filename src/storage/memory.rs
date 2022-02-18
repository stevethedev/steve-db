use super::{Result, TableManager};
use crate::crypto::password_hash;
use crate::data::{Database, Permission, PrimaryKey, Role};
use crate::index::{Index, SerialIndex};
use crate::serdes::{Deserializable, Serializable};
use crate::storage::types::{
    DatabaseManager, Manager, PermissionManager, RecordManager, RoleManager, StagingManager,
    TupleLen, TupleStart,
};
use crate::storage::Error;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct MemoryManager {
    storage: HashMap<String, Vec<u8>>,
}

const DEFAULT_USER: &str = "dbuser";
const DEFAULT_PASS: &str = "dbpass";
const DEFAULT_DB: &str = "default";

impl Default for MemoryManager {
    fn default() -> Self {
        let storage = HashMap::default();
        let mut db = Self { storage };

        // Initialize the roles file.
        let mut role_mgr = <Self as RoleManager>::RoleIndex::default();
        let hash = password_hash(DEFAULT_PASS)
            .unwrap_or_else(|x| panic!("Could not generate a default user password: {}", x));
        role_mgr
            .set(
                0,
                Role::create_superuser(DEFAULT_USER.to_string(), hash).serialize(),
            )
            .unwrap_or_else(|err| panic!("Could not generate the role manager: {}", err));

        let mut bytes = 1u128.serialize();
        bytes.append(&mut role_mgr.serialize());
        db.write_pseudo_file("<root>/role", bytes);

        // Initialize the database index.
        db.save_db_mgr(db.get_db_mgr())
            .unwrap_or_else(|err| panic!("Save the database manager: {}", err));

        // Initialize the database metadata
        let bytes = Database::create(DEFAULT_DB.to_string(), None).serialize();
        db.write_database_md(DEFAULT_DB, bytes)
            .unwrap_or_else(|err| panic!("Default database should be written: {}", err));

        db
    }
}

impl MemoryManager {
    fn open_pseudo_file(&self, filename: &str) -> Result<Vec<u8>> {
        self.storage
            .get(filename)
            .ok_or_else(|| Error::Read(format!("Could not read file {}", filename)))
            .map(std::clone::Clone::clone)
    }

    fn write_pseudo_file(&mut self, filename: &str, value: Vec<u8>) {
        self.storage.remove(filename);
        self.storage.insert(filename.to_string(), value);
    }

    fn delete_pseudo_file(&mut self, filename: &str) {
        self.storage.remove(filename);
    }

    fn copy_pseudo_file(&mut self, from: &str, to: &str) {
        let bytes = self.storage.get(from).cloned().unwrap_or_default();
        self.storage.insert(to.to_string(), bytes);
    }
}

impl Manager for MemoryManager {}

impl PermissionManager for MemoryManager {
    type PermissionIndex = SerialIndex<u128, Permission>;

    /// Retrieve the permission struct that governs CRUD operations on roles.
    fn get_role_permissions(&self, role_id: u128) -> Result<Permission> {
        let file = self.open_pseudo_file("<root>/r_perm")?;
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_role_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let filename = "<root>/r_perm".to_string();
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_role_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let filename = "<root>/r_perm".to_string();
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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
        let file = self.open_pseudo_file("<root>/d_perm").unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_db_permissions(&mut self, role_id: u128, permission: Permission) -> Result<()> {
        let filename = "<root>/d_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(filename, index.serialize());
        Ok(())
    }

    fn get_global_db_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let filename = "<root>/d_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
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
            .open_pseudo_file(&format!("<root>/{}/d_perm", database_id))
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
        let filename = format!("<root>/{}/d_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_db_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>> {
        let filename = format!("<root>/{}/d_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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
        let file = self.open_pseudo_file("<root>/t_perm").unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_table_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = "<root>/t_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(filename, index.serialize());
        Ok(())
    }

    fn get_global_table_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let filename = "<root>/t_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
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
            .open_pseudo_file(&format!("<root>/{}/t_perm", database_id))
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
        let filename = format!("<root>/{}/t_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_db_table_permission_list(&self, database_id: u128) -> Result<Vec<(String, Permission)>> {
        let filename = format!("<root>/{}/t_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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
        let file = self.open_pseudo_file("<root>/x_perm").unwrap_or_default();
        let index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        Ok(index.get(&role_id).unwrap_or_default())
    }

    fn set_global_record_permissions(
        &mut self,
        role_id: u128,
        permission: Permission,
    ) -> Result<()> {
        let filename = "<root>/x_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(filename, index.serialize());
        Ok(())
    }

    fn get_global_record_permission_list(&self) -> Result<Vec<(String, Permission)>> {
        let filename = "<root>/x_perm";
        let file = self.open_pseudo_file(filename).unwrap_or_default();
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
            .open_pseudo_file(&format!("<root>/{}/x_perm", database_id))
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
        let filename = format!("<root>/{}/x_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_db_record_permission_list(
        &self,
        database_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let filename = format!("<root>/{}/x_perm", database_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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

    fn get_db_table_record_permissions(
        &self,
        role_id: u128,
        database_id: u128,
        table_id: u128,
    ) -> Result<Permission> {
        let file = self
            .open_pseudo_file(&format!("<root>/{}/{}/x_perm", database_id, table_id))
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
        let filename = format!("<root>/{}/{}/x_perm", database_id, table_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_db_table_record_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let filename = format!("<root>/{}/{}/x_perm", database_id, table_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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
            .open_pseudo_file(&format!("<root>/{}/{}/t_perm", database_id, table_id))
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
        let filename = format!("<root>/{}/{}/t_perm", database_id, table_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut index = Self::PermissionIndex::deserialize(&file).unwrap_or_default();
        index
            .set(role_id, permission)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.write_pseudo_file(&filename, index.serialize());
        Ok(())
    }

    fn get_local_table_permission_list(
        &self,
        database_id: u128,
        table_id: u128,
    ) -> Result<Vec<(String, Permission)>> {
        let filename = format!("<root>/{}/{}/t_perm", database_id, table_id);
        let file = self.open_pseudo_file(&filename).unwrap_or_default();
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

impl RoleManager for MemoryManager {
    /// Index manager uses usernames as the key and the user's buffer as the value.
    type RoleIndex = SerialIndex<u128, Vec<u8>>;

    fn generate_role_rid(&mut self) -> u128 {
        let mut role_file = self
            .open_pseudo_file("<root>/role")
            .unwrap_or_else(|err| panic!("{}", err));

        let cid = u128::deserialize(&role_file).unwrap_or_else(|err| panic!("{}", err));
        (cid + 1).serialize_into(&mut role_file).ok();

        cid
    }

    fn get_role_mgr(&self) -> Self::RoleIndex {
        let role_file = self
            .open_pseudo_file("<root>/role")
            .unwrap_or_else(|err| panic!("Role manager is missing: {}", err));

        Self::RoleIndex::deserialize(&role_file[0u128.serialize_len()..])
            .unwrap_or_else(|err| panic!("{}", err))
    }

    fn save_role_mgr(&mut self, role_mgr: Self::RoleIndex) -> Result<()> {
        let file = self
            .open_pseudo_file("<root>/role")
            .unwrap_or_else(|err| panic!("{}", err));
        let mut new_file = file[0..0u128.serialize_len()].to_vec();
        new_file.append(&mut role_mgr.serialize());
        self.write_pseudo_file("<root>/role", new_file);
        Ok(())
    }
}

impl DatabaseManager for MemoryManager {
    type DbIndex = SerialIndex<String, u128>;

    /// Since these are unlikely to be generated rapid-fire, just use the system-time.
    fn generate_database_id(&mut self) -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    }

    fn get_database_id(&self, database: &str) -> Option<u128> {
        self.get_db_mgr().get(&database.to_string())
    }

    fn get_db_mgr(&self) -> Self::DbIndex {
        let db_file = self.open_pseudo_file("<root>/index").unwrap_or_default();
        Self::DbIndex::deserialize(&db_file).unwrap_or_else(|_| {
            let mut db_mgr = Self::DbIndex::default();
            db_mgr.set(DEFAULT_DB.to_string(), 0).ok();
            db_mgr
        })
    }

    fn save_db_mgr(&mut self, db_mgr: Self::DbIndex) -> Result<()> {
        self.write_pseudo_file("<root>/index", db_mgr.serialize());
        Ok(())
    }

    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()> {
        let db_id = self.generate_database_id();
        let mut db_mgr = self.get_db_mgr();
        db_mgr
            .set(database.to_string(), db_id)
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_db_mgr(db_mgr)?;
        self.write_pseudo_file(&format!("<root>/{}/meta", db_id), buffer);
        Ok(())
    }

    fn check_db_access(&mut self, database: &str, role: &str) -> Result<bool> {
        let db_id = match self.get_database_id(database) {
            Some(x) => x,
            None => return Ok(false),
        };

        let (role_id, role) = self
            .get_role(role)
            .ok_or_else(|| Error::Index(format!("Could not get role {}", role)))?;
        Ok(
            role.is_superuser() || self.get_global_db_permissions(role_id)?.read() || {
                let lperms = self.get_db_permissions(role_id, db_id)?;
                lperms.read()
            },
        )
    }

    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        self.open_pseudo_file(&format!("<root>/{}/meta", db_id))
    }

    fn list_database_names(&mut self) -> Result<Vec<String>> {
        let db_mgr = self.get_db_mgr();
        Ok(db_mgr.map(|(key, _)| key.clone()))
    }

    fn drop_database(&mut self, database: &str) -> Result<()> {
        let mut db_mgr = self.get_db_mgr();
        db_mgr.delete(&database.to_string());
        self.save_db_mgr(db_mgr)?;

        self.storage
            .retain(|key, _| !key.starts_with(&format!("<root>/{}", database)));

        Ok(())
    }
}

impl TableManager for MemoryManager {
    type TableIndex = SerialIndex<String, u128>;

    /// Since these are unlikely to be generated rapid-fire, just use the system-time.
    fn generate_table_id(&mut self, _: &str) -> Result<u128> {
        Ok(SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|err| Error::Read(format!("System time could not be generated {}", err)))?
            .as_millis())
    }

    fn get_table_mgr(&self, database: &str) -> Result<Self::TableIndex> {
        let database_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Index(format!("Could not get database {}", database)))?;
        let table_file = self
            .open_pseudo_file(&format!("<root>/{}/index", database_id))
            .unwrap_or_default();
        Ok(Self::TableIndex::deserialize(&table_file).unwrap_or_default())
    }

    fn save_table_mgr(&mut self, database: &str, table_mgr: Self::TableIndex) -> Result<()> {
        let database_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Index(format!("Could not get database {}", database)))?;
        self.write_pseudo_file(
            &format!("<root>/{}/index", database_id),
            table_mgr.serialize(),
        );
        Ok(())
    }

    fn write_table_md(&mut self, database: &str, table: &str, buffer: Vec<u8>) -> Result<()> {
        let mut table_mgr = self.get_table_mgr(database)?;
        if !table_mgr.has(&table.to_string()) {
            table_mgr
                .set(table.to_string(), self.generate_table_id(database)?)
                .map_err(|err| Error::Index(err.to_string()))?;
            self.save_table_mgr(database, table_mgr)?;
        }
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;
        // .unwrap_or_else(|| self.generate_table_id(database).expect("Generated"));
        self.write_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id), buffer);
        Ok(())
    }

    fn read_table_md(&mut self, database: &str, table: &str) -> Result<Vec<u8>> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;
        self.open_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id))
    }

    fn drop_table(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/index", db_id, table_id));
        self.delete_pseudo_file(&format!("<root>/{}/{}/data", db_id, table_id));
        self.delete_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id));

        Ok(())
    }

    fn move_table(&mut self, database: &str, table: &str, to: &str) -> Result<()> {
        if self.get_table_id(database, table).is_none() {
            return Err(Error::Index(format!(
                "Table {}.{} does not exist",
                database, table
            )));
        }
        if self.get_table_id(database, to).is_some() {
            return Err(Error::Index(format!(
                "Table {}.{} already exists",
                database, table
            )));
        }

        let mut mgr = self.get_table_mgr(database)?;
        mgr.rekey(&table.to_string(), to.to_string())
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_table_mgr(database, mgr)?;

        Ok(())
    }
}

type IndexKey = Vec<u8>;

impl MemoryManager {
    fn read_record_bytes(
        &self,
        database: &str,
        table: &str,
        read_location: usize,
        read_len: usize,
    ) -> Result<Option<Vec<u8>>> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database ID for {}", database)))?;
        let table_id = self.get_table_id(database, table).ok_or_else(|| {
            Error::Read(format!("Could not get table ID for {}.{}", database, table))
        })?;

        let filename = format!("<root>/{}/{}/data", db_id, table_id);
        let file = self.open_pseudo_file(&filename)?;

        match file.get(read_location..read_location + read_len) {
            Some(value) => Ok(Some(value.to_vec())),
            None => Err(Error::Read(format!(
                "Could not read {}..{} from {}",
                read_location,
                read_location + read_len,
                filename
            ))),
        }
    }
}

impl RecordManager for MemoryManager {
    type IndexManager = SerialIndex<IndexKey, (TupleStart, TupleLen)>;

    fn get_index_mgr(&mut self, database: &str, table: &str) -> Self::IndexManager {
        let db_id = match self.get_database_id(database) {
            Some(x) => x,
            None => return Self::IndexManager::default(),
        };
        let table_id = match self.get_table_id(database, table) {
            Some(x) => x,
            None => return Self::IndexManager::default(),
        };

        let index_file = self
            .open_pseudo_file(&format!("<root>/{}/{}/index", db_id, table_id))
            .unwrap_or_default();
        SerialIndex::deserialize(&index_file).unwrap_or_else(|_| Self::IndexManager::default())
    }

    fn save_index_mgr(
        &mut self,
        database: &str,
        table: &str,
        index_mgr: Self::IndexManager,
    ) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.write_pseudo_file(
            &format!("<root>/{}/{}/index", db_id, table_id),
            index_mgr.serialize(),
        );
        Ok(())
    }

    fn add_record(
        &mut self,
        database: &str,
        table: &str,
        pkey: Option<Vec<u8>>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;
        let filename = format!("<root>/{}/{}/data", db_id, table_id);
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let mut file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut buffer = buffer;

        if file.is_empty() {
            file.append(&mut 0u128.serialize());
        }

        // The number of records in the file
        let counter = u128::deserialize(&file).unwrap_or(0);
        u128::serialize_into(&(counter + 1), &mut file)
            .map_err(|err| Error::Write(format!("Could not serialize record counter: {}", err)))?;

        let pkey = pkey.unwrap_or_else(|| counter.serialize());

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);
        self.write_pseudo_file(&filename, file);

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(database, table);
        if index_mgr.has(&pkey) {
            return Err(Error::Index(String::from(
                "Could not insert duplicate index",
            )));
        }
        index_mgr
            .set(pkey, (insert_location, insert_size))
            .map_err(|err| Error::Index(err.to_string()))?;
        self.save_index_mgr(database, table, index_mgr)?;

        Ok(())
    }

    fn read_first_record(
        &mut self,
        database: &str,
        table: &str,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(database, table).get_first() {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(database, table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_next_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<(PrimaryKey, Vec<u8>)>> {
        let (key, (start, size)) = match self.get_index_mgr(database, table).get_next(key) {
            Some(value) => value,
            None => return Ok(None),
        };

        self.read_record_bytes(database, table, start, size)
            .map(|x| x.map(|bytes| (key, bytes)))
    }

    fn read_record(
        &mut self,
        database: &str,
        table: &str,
        key: &PrimaryKey,
    ) -> Result<Option<Vec<u8>>> {
        let index_mgr = self.get_index_mgr(database, table);

        let (read_location, read_len) = match index_mgr.get(key) {
            None => {
                return Err(Error::Read(format!(
                    "Could not read record key in {}.{}",
                    database, table
                )))
            }
            Some(s) => s,
        };

        self.read_record_bytes(database, table, read_location, read_len)
    }

    fn update_record(
        &mut self,
        database: &str,
        table: &str,
        old_key: PrimaryKey,
        new_key: Option<PrimaryKey>,
        buffer: Vec<u8>,
    ) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;
        let filename = format!("<root>/{}/{}/data", db_id, table_id);
        let new_key = new_key.unwrap_or_else(|| old_key.clone());
        // File format:
        // [u8; 16] stores the current index count, followed by all of the records in serial
        // without any delimiters.
        let mut file = self.open_pseudo_file(&filename).unwrap_or_default();
        let mut buffer = buffer;

        // The location where the record starts
        let insert_location = file.len();
        let insert_size = buffer.len();
        file.append(&mut buffer);

        self.write_pseudo_file(&filename, file);

        // The counter is used as an index, here
        let mut index_mgr = self.get_index_mgr(database, table);
        if old_key != new_key && index_mgr.has(&new_key) {
            return Err(Error::Index(String::from("Could not rekey record")));
        }

        index_mgr
            .rekey(&old_key, new_key.clone())
            .map_err(|err| Error::Index(err.to_string()))?;
        index_mgr
            .set(new_key, (insert_location, insert_size))
            .map_err(|err| Error::Index(err.to_string()))?;

        self.save_index_mgr(database, table, index_mgr)?;

        Ok(())
    }

    fn delete_record(&mut self, database: &str, table: &str, key: &IndexKey) -> Result<()> {
        let mut index_mgr = self.get_index_mgr(database, table);
        index_mgr.delete(key);
        self.save_index_mgr(database, table, index_mgr)?;
        Ok(())
    }
}

impl StagingManager for MemoryManager {
    /// Creates a staged index file that can be accepted or discarded later.
    fn create_staged_index(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.copy_pseudo_file(
            &format!("<root>/{}/{}/index", db_id, table_id),
            &format!("<root>/{}/{}/index.bak", db_id, table_id),
        );
        Ok(())
    }

    /// Deletes the backup index file and makes the staged one permanent.
    fn accept_staged_index(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/index.bak", db_id, table_id));
        Ok(())
    }

    /// Discards the staged index and restores the backup index file.
    fn discard_staged_index(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/index", db_id, table_id));
        self.copy_pseudo_file(
            &format!("<root>/{}/{}/index.bak", db_id, table_id),
            &format!("<root>/{}/{}/index", db_id, table_id),
        );
        self.delete_pseudo_file(&format!("<root>/{}/{}/index.bak", db_id, table_id));
        Ok(())
    }

    fn create_staged_metadata(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.copy_pseudo_file(
            &format!("<root>/{}/{}/meta", db_id, table_id),
            &format!("<root>/{}/{}/meta.bak", db_id, table_id),
        );

        Ok(())
    }

    fn accept_staged_metadata(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/meta.bak", db_id, table_id));
        Ok(())
    }

    fn discard_staged_metadata(&mut self, database: &str, table: &str) -> Result<()> {
        let db_id = self
            .get_database_id(database)
            .ok_or_else(|| Error::Read(format!("Could not get database {}", database)))?;
        let table_id = self
            .get_table_id(database, table)
            .ok_or_else(|| Error::Read(format!("Could not get table {}.{}", database, table)))?;

        self.delete_pseudo_file(&format!("<root>/{}/{}/meta", db_id, table_id));
        self.copy_pseudo_file(
            &format!("<root>/{}/{}/meta.bak", db_id, table_id),
            &format!("<root>/{}/{}/meta", db_id, table_id),
        );
        self.delete_pseudo_file(&format!("<root>/{}/{}/meta.bak", db_id, table_id));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, Database, Field as FieldMetadata, Table as TableMetadata};
    use crate::serdes::{Deserializable, Serializable};
    use crate::storage::worker::{start_workers, StorageRequest, StorageResponse};
    use crate::storage::Error;

    #[test]
    fn test_write_database() {
        let database = Database::create("foo".to_string(), None);
        let mut mgr = MemoryManager::default();
        mgr.write_database_md("test_database", database.serialize())
            .expect("Should create the test database");
        assert_eq!(
            mgr.read_database_md("test_database"),
            Ok(database.serialize())
        );
    }

    #[test]
    fn test_read_table_md_error() {
        let mut mgr = MemoryManager::default();
        assert_eq!(
            mgr.read_table_md("testing", "table_a"),
            Err(Error::Read(format!("Could not get database {}", "testing")))
        );
    }

    #[test]
    fn test_write_table_md_operations() {
        let table_md = TableMetadata::create(
            vec![
                FieldMetadata::create(String::from("field_a"), DataType::Integer),
                FieldMetadata::create(String::from("field_b"), DataType::Integer),
            ],
            vec![],
        );
        let mut mgr = MemoryManager::default();
        mgr.write_database_md(
            "testing",
            Database::create("tester".to_string(), None).serialize(),
        )
        .expect("Write testing database metadata");
        mgr.write_table_md("testing", "table_a", table_md.serialize())
            .expect("Write table metadata");

        assert_eq!(
            mgr.read_table_md("testing", "table_a")
                .expect("Read table metadata"),
            table_md.serialize()
        );
        assert_eq!(
            TableMetadata::deserialize(&mgr.read_table_md("testing", "table_a").unwrap()),
            Ok(table_md)
        );
    }

    #[test]
    fn worker_read_table_md_error() {
        let (stop, request) = start_workers(MemoryManager::default());
        let response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received a response");

        stop().expect("Should have stopped");

        assert_eq!(
            response,
            Err(Error::Read(format!("Could not get database {}", "testing")))
        );
    }

    #[test]
    fn test_worker_write_table_md_operations() {
        let mut mgr = MemoryManager::default();
        mgr.write_database_md(
            "testing",
            Database::create("testing".to_string(), None).serialize(),
        )
        .expect("Create testing database");
        let (stop, request) = start_workers(mgr);

        let table_md = TableMetadata::create(
            vec![
                FieldMetadata::create(String::from("field_a"), DataType::Integer),
                FieldMetadata::create(String::from("field_b"), DataType::Integer),
            ],
            vec![],
        );

        let writing_response = request
            .send(StorageRequest::WriteTableMetadata {
                database: "testing".to_string(),
                table: "table_a".to_string(),
                buffer: table_md.serialize(),
            })
            .recv()
            .expect("Should have received a response");

        let reading_response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received the second response");

        let deserialize_response = request
            .send(StorageRequest::ReadTableMetadata {
                database: "testing".to_string(),
                table: "table_a".to_string(),
            })
            .recv()
            .expect("Should have received the third response")
            .and_then(|x| match x {
                StorageResponse::Bytes(bytes) => Ok(TableMetadata::deserialize(&bytes)),
                _ => Err(Error::Read(
                    "Should have deserialized the table's metadata".to_string(),
                )),
            });

        stop().expect("Should have stopped");

        assert_eq!(writing_response, Ok(StorageResponse::Empty));
        assert_eq!(
            reading_response,
            Ok(StorageResponse::Bytes(table_md.serialize()))
        );
        assert_eq!(deserialize_response, Ok(Ok(table_md)));
    }

    #[test]
    fn test_global_db_permissions() {
        let mut storage = MemoryManager::default();
        assert_eq!(
            storage.get_global_db_permissions(1),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_db_permissions(1, perms)
            .expect("Set global db permissions");

        assert_eq!(storage.get_global_db_permissions(1), Ok(perms));
    }

    #[test]
    fn test_global_table_permissions() {
        let mut storage = MemoryManager::default();
        assert_eq!(
            storage.get_global_db_permissions(1),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_table_permissions(1, perms)
            .expect("Set global table permissions");

        assert_eq!(storage.get_global_table_permissions(1), Ok(perms));
    }

    #[test]
    fn test_db_permissions() {
        let mut storage = MemoryManager::default();
        storage
            .write_database_md(
                "testing",
                Database::create("testing".to_string(), None).serialize(),
            )
            .expect("Create database");
        let db_id = storage.get_database_id("testing").expect("Database ID");
        assert_eq!(
            storage.get_db_permissions(1, db_id),
            Ok(Permission::default())
        );

        let mut perms = Permission::empty();
        perms.set_create(true);
        perms.set_read(true);
        storage
            .set_global_db_permissions(1, perms)
            .expect("Set global db permissions");

        assert_eq!(storage.get_global_db_permissions(1), Ok(perms));
    }
}
