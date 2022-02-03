use crate::data::{DataValue, Expression, Field, Permission, Role};

#[derive(Debug, PartialEq)]
pub enum Instruction {
    AlterSuperuser {
        is_grant: bool,
        role: String,
    },
    AlterGlobalRolePermission {
        is_grant: bool,
        role: String,
        permission: Permission,
    },
    AlterGlobalDbPermission {
        is_grant: bool,
        role: String,
        permission: Permission,
    },
    AlterGlobalTablePermission {
        is_grant: bool,
        role: String,
        permission: Permission,
    },
    AlterGlobalRecordPermission {
        is_grant: bool,
        role: String,
        permission: Permission,
    },
    AlterLocalDatabasePermission {
        is_grant: bool,
        role: String,
        database: String,
        permission: Permission,
    },
    AlterDatabaseTablePermission {
        is_grant: bool,
        role: String,
        database: String,
        permission: Permission,
    },
    AlterDbRecordPermission {
        is_grant: bool,
        role: String,
        database: String,
        permission: Permission,
    },
    AlterLocalTablePermission {
        is_grant: bool,
        role: String,
        database: Option<String>,
        table: String,
        permission: Permission,
    },
    AlterTableRecordPermission {
        is_grant: bool,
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
        database: Option<String>,
        table: String,
    },
    CreateTable {
        database: Option<String>,
        table: String,
        buffer: Vec<u8>,
    },
    DropTable {
        table: String,
    },
    RenameTable {
        database: Option<String>,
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
