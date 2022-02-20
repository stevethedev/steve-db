use crate::data::{DataType, DataValue, Expression, Field, Identifier, Permission, Role};

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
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

    ListGlobalRolePermission,
    ListGlobalDatabasePermission,
    ListGlobalTablePermission,
    ListGlobalRecordPermission,
    ListDatabasePermission {
        database: Option<String>,
    },
    ListDatabaseRecordPermission {
        database: Option<String>,
    },
    ListDatabaseTablePermission {
        database: Option<String>,
    },
    ListTablePermission {
        database: Option<String>,
        table: String,
    },
    ListDatabaseTableRecordPermission {
        database: Option<String>,
        table: String,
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
    RenameDatabase {
        database: String,
        name: String,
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
        database: Option<String>,
        table: String,
    },
    RenameTable {
        database: Option<String>,
        table: String,
        name: String,
    },
    SetTableKey {
        database: Option<String>,
        table: String,
        pkey: Vec<String>,
    },
    RenameTableField {
        database: Option<String>,
        table: String,
        field: String,
        to: String,
    },
    AddTableField {
        database: Option<String>,
        table: String,
        field: Field,
    },
    AlterFieldType {
        database: Option<String>,
        table: String,
        field: String,
        data_type: DataType,
    },

    StageIndex {
        database: Option<String>,
        table: String,
    },
    AcceptStagedIndex {
        database: Option<String>,
        table: String,
    },
    RejectStagedIndex {
        database: Option<String>,
        table: String,
    },

    StageMetadata {
        database: Option<String>,
        table: String,
    },
    AcceptStagedMetadata {
        database: Option<String>,
        table: String,
    },
    RejectStagedMetadata {
        database: Option<String>,
        table: String,
    },

    Push,
    Pop,
    Cross,
    Difference,
    Union,
    Intersect,

    /// Copies the columns from the previous iterator on the stack.
    CopyColumns,

    DropColumn {
        database: Option<String>,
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
        columns: Vec<Identifier>,
    },

    Put {
        database: Option<String>,
        table: String,
        columns: Option<Vec<String>>,
        values: Vec<DataValue>,
    },
    Read {
        database: Option<String>,
        table: String,
    },
    Write {
        database: Option<String>,
        table: String,
    },
    Delete {
        database: Option<String>,
        table: String,
    },

    Overwrite {
        fields: Vec<String>,
        values: Vec<DataValue>,
    },
}
