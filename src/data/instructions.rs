use crate::data::{DataValue, Expression, Field};

#[derive(Debug, PartialEq)]
pub enum Instruction {
    ShowDatabases,
    ShowDatabase(String),
    CreateDatabase(String, Vec<u8>),
    DropDatabase(String),

    ShowTables,
    ShowTable(String),
    CreateTable(String, Vec<u8>),
    DropTable(String),
    RenameTable(String, String),
    SetTableKey(String, Vec<String>),
    RenameTableField {
        table: String,
        field: String,
        to: String,
    },
    AddTableField {
        table: String,
        field: Field,
    },
    AlterTableField {
        table: String,
        field: String,
        metadata: Field,
    },

    Push,
    Pop,
    Cross,
    Difference,
    Union,

    /// Copies the columns from the previous iterator on the stack.
    CopyColumns,

    DropColumn {
        table: String,
        column: String,
    },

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
    Delete {
        table: String,
    },

    Overwrite {
        fields: Vec<String>,
        values: Vec<DataValue>,
    },
}
