use crate::data::{DataValue, Database, Field, Table};

pub enum Instruction {
    ShowDatabases,
    ShowDatabase(String),
    CreateDatabase(String, Vec<u8>),

    ShowTables,
    ShowTable(String),
    CreateTable(String, Vec<u8>),

    Put {
        fields: Vec<Field>,
        values: Vec<Vec<u8>>,
    },
    Read {
        table: String,
    },
    Write {
        table: String,
    },
}
