use crate::data::{DataValue, Expression, Field, Permission, Role};

#[derive(Debug, PartialEq)]
pub enum Instruction {
    GrantSuperuser {
        role: String,
    },
    GrantGlobalRolePermission {
        role: String,
        permission: Permission,
    },
    GrantGlobalDbPermission {
        role: String,
        permission: Permission,
    },
    GrantGlobalTablePermission {
        role: String,
        permission: Permission,
    },
    GrantGlobalRecordPermission {
        role: String,
        permission: Permission,
    },
    GrantLocalDatabasePermission {
        role: String,
        database: String,
        permission: Permission,
    },
    GrantDatabaseTablePermission {
        role: String,
        database: String,
        permission: Permission,
    },
    GrantDbRecordPermission {
        role: String,
        database: String,
        permission: Permission,
    },
    GrantLocalTablePermission {
        role: String,
        database: Option<String>,
        table: String,
        permission: Permission,
    },
    GrantTableRecordPermission {
        role: String,
        database: Option<String>,
        table: String,
        permission: Permission,
    },

    ShowRoles,
    ShowRole {
        role: String,
    },
    CreateRole {
        role: Role,
    },
    DropRole {
        role: String,
    },
    RenameRole {
        role: String,
        name: String,
    },
    ChangeRolePassword {
        role: String,
        password: String,
    },

    ShowDatabases,
    ShowDatabase {
        database: String,
    },
    CreateDatabase {
        database: String,
        buffer: Vec<u8>,
    },
    DropDatabase {
        database: String,
    },

    ShowTables,
    ShowTable {
        table: String,
    },
    CreateTable {
        table: String,
        buffer: Vec<u8>,
    },
    DropTable {
        table: String,
    },
    RenameTable {
        table: String,
        name: String,
    },
    SetTableKey {
        table: String,
        pkey: Vec<String>,
    },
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
