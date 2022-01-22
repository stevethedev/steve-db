use crate::data::{DataValue, Database, Expression, Field, Table};

pub enum Instruction {
    ShowDatabases,
    ShowDatabase(String),
    CreateDatabase(String, Vec<u8>),

    ShowTables,
    ShowTable(String),
    CreateTable(String, Vec<u8>),

    Push,
    Pop,
    Cross,
    Difference,
    Union,

    /// Copies the value at the top of the stack into the accumulator.
    Clone,

    /// Swaps the first element on the stack with the value in the accumulator.
    Swap,

    Antijoin {
        expression: Expression,
    },

    Select {
        expression: Expression,
    },
    Project {
        columns: Vec<String>,
    },

    Put {
        table: String,
        values: Vec<DataValue>,
    },
    Read {
        table: String,
    },
    Write {
        table: String,
    },
}
