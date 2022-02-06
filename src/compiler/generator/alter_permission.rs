use crate::data::Permission;
use crate::{
    compiler::parser::PermissionSet,
    data::{Identifier, Instruction},
};

pub fn generate(
    instructions: &mut Vec<Instruction>,
    role_name: String,
    permissions: PermissionSet,
    is_grant: bool,
) {
    match permissions {
        PermissionSet::Superuser => {
            instructions.push(Instruction::AlterSuperuser {
                is_grant,
                role: role_name,
            });
        }
        PermissionSet::Root {
            role,
            db,
            table,
            record,
        } => {
            generate_root_permissions(instructions, role_name, role, db, table, record, is_grant);
        }

        PermissionSet::Database {
            name,
            db,
            table,
            record,
        } => {
            generate_database_permissions(
                instructions,
                role_name,
                name,
                db,
                table,
                record,
                is_grant,
            );
        }
        PermissionSet::Table {
            name,
            table,
            record,
        } => generate_table_permissions(instructions, role_name, name, table, record, is_grant),
    }
}

fn generate_root_permissions(
    instructions: &mut Vec<Instruction>,
    role_name: String,
    role: Permission,
    db: Permission,
    table: Permission,
    record: Permission,
    is_grant: bool,
) {
    if !role.is_empty() {
        instructions.push(Instruction::AlterGlobalRolePermission {
            is_grant,
            role: role_name.clone(),
            permission: role,
        });
    }
    if !db.is_empty() {
        instructions.push(Instruction::AlterGlobalDbPermission {
            is_grant,
            role: role_name.clone(),
            permission: db,
        });
    }
    if !table.is_empty() {
        instructions.push(Instruction::AlterGlobalTablePermission {
            is_grant,
            role: role_name.clone(),
            permission: table,
        });
    }
    if !record.is_empty() {
        instructions.push(Instruction::AlterGlobalRecordPermission {
            is_grant,
            role: role_name,
            permission: record,
        });
    }
}

fn generate_database_permissions(
    instructions: &mut Vec<Instruction>,
    role_name: String,
    name: String,
    db: Permission,
    table: Permission,
    record: Permission,
    is_grant: bool,
) {
    if !db.is_empty() {
        instructions.push(Instruction::AlterLocalDatabasePermission {
            is_grant,
            role: role_name.clone(),
            database: name.clone(),
            permission: db,
        });
    }
    if !table.is_empty() {
        instructions.push(Instruction::AlterDatabaseTablePermission {
            is_grant,
            role: role_name.clone(),
            database: name.clone(),
            permission: table,
        });
    }
    if !record.is_empty() {
        instructions.push(Instruction::AlterDbRecordPermission {
            is_grant,
            role: role_name,
            database: name,
            permission: record,
        });
    }
}

fn generate_table_permissions(
    instructions: &mut Vec<Instruction>,
    role_name: String,
    table_name: Identifier,
    table: Permission,
    record: Permission,
    is_grant: bool,
) {
    let (name_db, name_table) = match table_name {
        Identifier::Compound(l, r) => (Some(l), r),
        Identifier::Simple(x) => (None, x),
    };

    if !table.is_empty() {
        instructions.push(Instruction::AlterLocalTablePermission {
            is_grant,
            role: role_name.clone(),
            database: name_db.clone(),
            table: name_table.clone(),
            permission: table,
        });
    }
    if !record.is_empty() {
        instructions.push(Instruction::AlterTableRecordPermission {
            is_grant,
            role: role_name,
            database: name_db,
            table: name_table,
            permission: record,
        });
    }
}
