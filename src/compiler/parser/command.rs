use crate::data::{DataValue, Database, Expression, Field, Role, Table};

#[derive(Debug, PartialEq)]
pub enum Command {
    Show(Showable),
    Create(Creatable),
    Drop(Droppable),

    Alter(Alterable),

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
    Role(Role),
    Table(Table),
}

#[derive(Debug, PartialEq)]
pub enum Showable {
    Database,
    Role,
    Table,
}

#[derive(Debug, PartialEq)]
pub enum Droppable {
    Database(String),
    Role(String),
    Table(String),
}

#[derive(Debug, PartialEq)]
pub enum Alterable {
    Table(String, TableAlteration),
}

#[derive(Debug, PartialEq)]
pub enum TableAlteration {
    RenameTable { name: String },
    SetPrimaryKey { pkey: Option<Vec<String>> },
    RenameColumn { from: String, to: String },
    AddColumn { column: String, field: Field },
    AlterColumn { column: String, field: Field },
}

#[derive(Debug, PartialEq)]
pub enum Joinable {
    Inner { table: String, on: Expression },
    Left { table: String, on: Expression },
    Right { table: String, on: Expression },
    Outer { table: String, on: Expression },
    Cross { table: String },
}

impl From<Creatable> for Command {
    fn from(creatable: Creatable) -> Self {
        Self::Create(creatable)
    }
}

impl From<Role> for Creatable {
    fn from(role: Role) -> Self {
        Creatable::Role(role)
    }
}

impl From<Table> for Creatable {
    fn from(table: Table) -> Self {
        Creatable::Table(table)
    }
}

impl From<Database> for Creatable {
    fn from(db: Database) -> Self {
        Creatable::Database(db)
    }
}
