use crate::data::{Database, Table};

pub enum Instruction {
    CreateDatabase(Database),
    ShowDatabases,

    CreateTable(Table),
    ShowTables,
}
