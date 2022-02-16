use crate::data::{
    DataType, DataValue, Database, Expression, Field, Identifier, Permission, Role, Table,
};

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Command {
    Show(Showable),
    Create(Creatable),
    Drop(Droppable),
    ShowGrant(ShowGrant),

    Alter(Alterable),

    AlterPermission {
        is_grant: bool,
        role: String,
        permissions: PermissionSet,
    },

    Insert {
        database: Option<String>,
        table: String,
        columns: Option<Vec<String>>,
        values: Vec<DataValue>,
    },
    Select {
        database: Option<String>,
        table: String,
        columns: Option<Vec<Identifier>>,
        join: Option<Joinable>,
        filter: Option<Expression>,
    },
    Update {
        database: Option<String>,
        table: String,
        columns: Vec<String>,
        values: Vec<DataValue>,
        filter: Option<Expression>,
    },
    Delete {
        database: Option<String>,
        table: String,
        filter: Option<Expression>,
    },
    Union(Box<Command>, Box<Command>),
    Intersect(Box<Command>, Box<Command>),
    Difference(Box<Command>, Box<Command>),
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Creatable {
    Database(Database),
    Role {
        role: Role,
    },
    Table {
        database: Option<String>,
        table: String,
        metadata: Table,
    },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Showable {
    Database {
        name: Option<String>,
    },
    Role {
        name: Option<String>,
    },
    Table {
        database: Option<String>,
        table: Option<String>,
    },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Droppable {
    Database(String),
    Role(String),
    Table {
        database: Option<String>,
        table: String,
    },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Alterable {
    Database {
        database: String,
        alteration: DatabaseAlteration,
    },
    Table {
        database: Option<String>,
        table: String,
        alteration: TableAlteration,
    },
    Role(String, RoleAlteration),
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum DatabaseAlteration {
    RenameDatabase { name: String },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum TableAlteration {
    RenameTable { name: String },
    SetPrimaryKey(Vec<String>),
    RenameColumn { from: String, to: String },
    AddColumn(Field),
    AlterColumn { column: String, data_type: DataType },
    DropColumn(String),
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum RoleAlteration {
    RenameRole { name: String },
    ChangePassword { password: String },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Joinable {
    Inner {
        database: Option<String>,
        table: String,
        on: Expression,
    },
    Left {
        database: Option<String>,
        table: String,
        on: Expression,
    },
    Right {
        database: Option<String>,
        table: String,
        on: Expression,
    },
    Outer {
        database: Option<String>,
        table: String,
        on: Expression,
    },
    Cross {
        database: Option<String>,
        table: String,
    },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum PermissionSet {
    Superuser,
    Root {
        role: Permission,
        db: Permission,
        table: Permission,
        record: Permission,
    },
    Database {
        name: String,
        db: Permission,
        table: Permission,
        record: Permission,
    },
    Table {
        name: Identifier,
        table: Permission,
        record: Permission,
    },
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum ShowGrant {
    AllRoles,
    AllDatabases,
    AllTables,
    AllRecords,
    Database {
        database: Option<String>,
    },
    Tables {
        database: Option<String>,
    },
    Table {
        database: Option<String>,
        table: String,
    },
    Records {
        database: Option<String>,
        table: Option<String>,
    },
}

impl From<Creatable> for Command {
    fn from(creatable: Creatable) -> Self {
        Self::Create(creatable)
    }
}

impl From<Role> for Creatable {
    fn from(role: Role) -> Self {
        Self::Role { role }
    }
}

impl From<Database> for Creatable {
    fn from(db: Database) -> Self {
        Self::Database(db)
    }
}
