use crate::compiler::Identifier;
use crate::data::{DataValue, Database, Role, Table};

#[derive(Debug, PartialEq)]
pub enum Command {
    Show(Showable),
    Create(Creatable),
    Ident(Identifier),

    Insert {
        table: String,
        columns: Option<Vec<String>>,
        values: Vec<DataValue>,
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
