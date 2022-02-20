mod alter_permission;
mod select;

use crate::compiler::parser::ShowGrant;
use crate::crypto::password_hash;
use crate::data::{Identifier, Permission};
use crate::{
    compiler::parser::{
        Alterable, Command, Creatable, DatabaseAlteration, Droppable, RoleAlteration, Showable,
        TableAlteration,
    },
    data::{DataValue, Expression, Instruction, Operand, SimpleExpression},
    serdes::Serializable,
};

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub fn generate(current_role: &str, commands: Vec<Command>) -> Result<Vec<Instruction>, Error> {
    let mut instructions = vec![];

    for command in commands {
        // Every command should leave behind an empty stack and one value on the accumulator.
        match command {
            Command::AlterPermission {
                role,
                is_grant,
                permissions,
            } => {
                alter_permission::generate(&mut instructions, role, permissions, is_grant);
            }

            Command::Create(Creatable::Role { role }) => {
                let mut role = role;
                let hash = password_hash(role.password()).map_err(Error)?;
                role.set_password(hash);
                let role_name = role.name().to_owned();
                instructions.push(Instruction::CreateRole { role });
                instructions.push(Instruction::ShowRole { role: role_name });
            }
            Command::Show(Showable::Role { name }) => {
                instructions.push(match name {
                    Some(role) => Instruction::ShowRole { role },
                    None => Instruction::ShowRoles,
                });
            }
            Command::Drop(Droppable::Role(role)) => {
                instructions.push(Instruction::DropRole { role });
            }

            Command::Create(Creatable::Database { database, metadata }) => {
                instructions.push(Instruction::CreateDatabase {
                    database: database.clone(),
                    buffer: metadata.serialize(),
                });
                instructions.push(Instruction::AlterLocalDatabasePermission {
                    permission: Permission::full(),
                    database: database.clone(),
                    is_grant: true,
                    role: current_role.to_owned(),
                });
                instructions.push(Instruction::ShowDatabase { database });
            }
            Command::Show(Showable::Database { name: db_opt }) => {
                instructions.push(match db_opt {
                    Some(database) => Instruction::ShowDatabase { database },
                    None => Instruction::ShowDatabases,
                });
            }
            Command::Drop(Droppable::Database(database)) => {
                instructions.push(Instruction::DropDatabase { database });
            }

            Command::Create(Creatable::Table {
                database,
                table,
                metadata,
            }) => {
                instructions.push(Instruction::CreateTable {
                    database: database.clone(),
                    table: table.clone(),
                    buffer: metadata.serialize(),
                });
                instructions.push(Instruction::AlterLocalTablePermission {
                    permission: Permission::full(),
                    database: database.clone(),
                    table: table.clone(),
                    is_grant: true,
                    role: current_role.to_owned(),
                });
                instructions.push(Instruction::ShowTable { database, table });
            }
            Command::Show(Showable::Table {
                database: db_name,
                table: table_name,
            }) => match (table_name, db_name) {
                (None, _) => instructions.push(Instruction::ShowTables),
                (Some(table), database) => {
                    instructions.push(Instruction::ShowTable { database, table });
                }
            },
            Command::Drop(Droppable::Table { database, table }) => {
                instructions.push(Instruction::DropTable { database, table });
            }

            Command::Select {
                database,
                table,
                columns,
                filter,
                joins,
            } => {
                select::generate(&mut instructions, database, table, columns, joins, filter);
            }

            Command::Union(boxed_first, boxed_second) => {
                let mut first = generate(current_role, vec![*boxed_first])?;
                let mut second = generate(current_role, vec![*boxed_second])?;

                instructions.append(&mut first);
                instructions.push(Instruction::Push);
                instructions.append(&mut second);
                instructions.push(Instruction::Union);
            }
            Command::Intersect(boxed_first, boxed_second) => {
                let mut first = generate(current_role, vec![*boxed_first])?;
                let mut second = generate(current_role, vec![*boxed_second])?;

                instructions.append(&mut first);
                instructions.push(Instruction::Push);
                instructions.append(&mut second);
                instructions.push(Instruction::Intersect);
            }
            Command::Difference(boxed_first, boxed_second) => {
                let mut first = generate(current_role, vec![*boxed_first])?;
                let mut second = generate(current_role, vec![*boxed_second])?;

                instructions.append(&mut first);
                instructions.push(Instruction::Push);
                instructions.append(&mut second);
                instructions.push(Instruction::Difference);
            }

            Command::Delete {
                database,
                table,
                filter,
            } => {
                // Sequential read of the database.
                instructions.push(Instruction::Read {
                    database: database.clone(),
                    table: table.to_string(),
                });
                // Filter to only select the elements we want.
                instructions.push(Instruction::Select {
                    expression: filter.unwrap_or({
                        Expression::SimpleExpression(SimpleExpression::EqualTo(
                            Operand::DataValue(DataValue::Integer(1)),
                            Operand::DataValue(DataValue::Integer(1)),
                        ))
                    }),
                });
                // Delete them.
                instructions.push(Instruction::Delete { database, table });
            }

            Command::Insert {
                database,
                table,
                values,
                columns: col_opt,
            } => {
                // TODO: Support partial-tuple insertions.
                let columns = match col_opt {
                    Some(columns) if columns.len() != values.len() => {
                        return Err(Error(format!(
                            "{} columns provided, but {} values provided",
                            columns.len(),
                            values.len()
                        )));
                    }
                    Some(cols) => {
                        let idents = cols.into_iter().map(Identifier::Simple).collect::<Vec<_>>();

                        let dupe_check = (0..idents.len()).into_iter().find(|&i| {
                            (i + 1..idents.len())
                                .into_iter()
                                .find(|&j| idents[i] == idents[j])
                                .is_some()
                        });

                        if let Some(dupe_id) = dupe_check {
                            return Err(Error(format!(
                                "No column may appear more than once in the insertion (see: `{}`)",
                                idents[dupe_id]
                            )));
                        }

                        Some(idents)
                    }
                    _ => None,
                };

                instructions.push(Instruction::Put {
                    database: database.clone(),
                    table: table.to_string(),
                    columns: columns
                        .map(|ident| ident.iter().map(ToString::to_string).collect::<Vec<_>>()),
                    values,
                });
                instructions.push(Instruction::StageIndex {
                    database: database.clone(),
                    table: table.clone(),
                });
                instructions.push(Instruction::Write {
                    database: database.clone(),
                    table: table.clone(),
                });
                instructions.push(Instruction::AcceptStagedIndex { database, table });
            }
            Command::Update {
                database,
                table,
                columns,
                values,
                filter,
            } => {
                instructions.push(Instruction::Read {
                    database: database.clone(),
                    table: table.clone(),
                });
                if let Some(expression) = filter {
                    instructions.push(Instruction::Select { expression });
                }
                instructions.push(Instruction::Overwrite {
                    fields: columns,
                    values,
                });
                instructions.push(Instruction::StageIndex {
                    database: database.clone(),
                    table: table.clone(),
                });
                instructions.push(Instruction::Write {
                    database: database.clone(),
                    table: table.clone(),
                });
                instructions.push(Instruction::AcceptStagedIndex { database, table });
            }

            Command::Alter(alterable) => generate_alteration(&mut instructions, alterable),

            Command::ShowGrant(show_grant) => generate_show_grant(&mut instructions, show_grant),
        }
    }

    Ok(instructions)
}

fn generate_show_grant(instructions: &mut Vec<Instruction>, show_grant: ShowGrant) {
    match show_grant {
        ShowGrant::AllRoles => {
            instructions.push(Instruction::ListGlobalRolePermission);
        }
        ShowGrant::AllDatabases => {
            instructions.push(Instruction::ListGlobalDatabasePermission);
        }
        ShowGrant::AllTables => {
            instructions.push(Instruction::ListGlobalTablePermission);
        }
        ShowGrant::AllRecords => {
            instructions.push(Instruction::ListGlobalRecordPermission);
        }
        ShowGrant::Database { database } => {
            instructions.push(Instruction::ListDatabasePermission { database });
        }
        ShowGrant::Tables { database } => {
            instructions.push(Instruction::ListDatabaseTablePermission { database });
        }
        ShowGrant::Table { database, table } => {
            instructions.push(Instruction::ListTablePermission { database, table });
        }
        ShowGrant::Records {
            database,
            table: opt_table,
        } => match opt_table {
            Some(table) => {
                instructions
                    .push(Instruction::ListDatabaseTableRecordPermission { database, table });
            }
            None => {
                instructions.push(Instruction::ListDatabaseRecordPermission { database });
            }
        },
    }
}

fn generate_alteration(instructions: &mut Vec<Instruction>, alterable: Alterable) {
    match alterable {
        Alterable::Role(role, alteration) => match alteration {
            RoleAlteration::RenameRole { name } => {
                instructions.push(Instruction::RenameRole { role, name });
            }
            RoleAlteration::ChangePassword { password } => {
                instructions.push(Instruction::ChangeRolePassword { role, password });
            }
        },
        Alterable::Database {
            database,
            alteration,
        } => match alteration {
            DatabaseAlteration::RenameDatabase { name } => {
                instructions.push(Instruction::RenameDatabase { database, name });
            }
        },
        Alterable::Table {
            database,
            table,
            alteration,
        } => generate_table_alteration(instructions, database, table, alteration),
    }
}

fn generate_table_alteration(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    alteration: TableAlteration,
) {
    match alteration {
        TableAlteration::RenameTable { name } => {
            instructions.push(Instruction::RenameTable {
                database,
                table,
                name,
            });
        }
        TableAlteration::SetPrimaryKey(pkey) => {
            instructions.push(Instruction::SetTableKey {
                database,
                table,
                pkey,
            });
        }
        TableAlteration::RenameColumn { from, to } => {
            instructions.push(Instruction::RenameTableField {
                database,
                table,
                field: from,
                to,
            });
        }
        TableAlteration::AddColumn(field) => {
            instructions.push(Instruction::AddTableField {
                database,
                table,
                field,
            });
        }
        TableAlteration::AlterColumn { column, data_type } => {
            instructions.push(Instruction::Read {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::StageMetadata {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::AlterFieldType {
                database: database.clone(),
                table: table.clone(),
                field: column,
                data_type,
            });
            instructions.push(Instruction::StageIndex {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::Write {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::AcceptStagedMetadata {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::AcceptStagedIndex { database, table });
        }
        TableAlteration::DropColumn(column) => {
            instructions.push(Instruction::Read {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::StageMetadata {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::DropColumn {
                database: database.clone(),
                table: table.clone(),
                column,
            });
            instructions.push(Instruction::StageIndex {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::Write {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::AcceptStagedMetadata {
                database: database.clone(),
                table: table.clone(),
            });
            instructions.push(Instruction::AcceptStagedIndex { database, table });
        }
    }
}
