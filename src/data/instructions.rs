use crate::data::{Database, Table};

pub enum Instruction {
    ShowDatabases,
    ShowDatabase(String),
    CreateDatabase(String, Vec<u8>),

    ShowTables,
    ShowTable(String),
    CreateTable(String, Vec<u8>),

    Read { table: String },
}
