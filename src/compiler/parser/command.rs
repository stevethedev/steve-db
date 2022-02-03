use crate::data::{DataValue, Database, Expression, Field, Identifier, Permission, Role, Table};

#[derive(Debug, PartialEq)]
pub enum Command {
    Show(Showable),
    Create(Creatable),
    Drop(Droppable),

    Alter(Alterable),

    AlterPermission {
        is_grant: bool,
        role: String,
        permissions: PermissionSet,
    },

    Insert {
        table: String,
        columns: Option<Vec<String>>,
        values: Vec<DataValue>,
    },
    Select {
        table: String,
        columns: Option<Vec<String>>,
        join: Option<Joinable>,
        filter: Option<Expression>,
    },
    Update {
        table: String,
        columns: Vec<String>,
        values: Vec<DataValue>,
        filter: Option<Expression>,
    },
    Delete {
        table: String,
        filter: Option<Expression>,
    },
}

#[derive(Debug, PartialEq)]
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

#[derive(Debug, PartialEq)]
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

#[derive(Debug, PartialEq)]
pub enum Droppable {
    Database(String),
    Role(String),
    Table(String),
}

#[derive(Debug, PartialEq)]
pub enum Alterable {
    Table {
        database: Option<String>,
        table: String,
        alteration: TableAlteration,
    },
    Role(String, RoleAlteration),
}

#[derive(Debug, PartialEq)]
pub enum TableAlteration {
    RenameTable { name: String },
    SetPrimaryKey(Vec<String>),
    RenameColumn { from: String, to: String },
    AddColumn(Field),
    AlterColumn { column: String, field: Field },
    DropColumn(String),
}

#[derive(Debug, PartialEq)]
pub enum RoleAlteration {
    RenameRole { name: String },
    ChangePassword { password: String },
}

#[derive(Debug, PartialEq)]
pub enum Joinable {
    Inner { table: String, on: Expression },
    Left { table: String, on: Expression },
    Right { table: String, on: Expression },
    Outer { table: String, on: Expression },
    Cross { table: String },
}

#[derive(Debug, PartialEq)]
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

impl From<Creatable> for Command {
    fn from(creatable: Creatable) -> Self {
        Self::Create(creatable)
    }
}

impl From<Role> for Creatable {
    fn from(role: Role) -> Self {
        Creatable::Role { role }
    }
}

impl From<Database> for Creatable {
    fn from(db: Database) -> Self {
        Creatable::Database(db)
    }
}
