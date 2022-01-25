use crate::data::{DataValue, Expression};

pub enum Instruction {
    ShowDatabases,
    ShowDatabase(String),
    CreateDatabase(String, Vec<u8>),
    DropDatabase(String),

    ShowTables,
    ShowTable(String),
    CreateTable(String, Vec<u8>),
    DropTable(String),

    Push,
    Pop,
    Cross,
    Difference,
    Union,

    /// Copies the columns from the previous iterator on the stack.
    CopyColumns,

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
