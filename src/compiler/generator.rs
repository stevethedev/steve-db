use super::parser::{Command, Creatable, Showable};
use crate::compiler::parser::{
    Alterable, Droppable, Joinable, PermissionSet, RoleAlteration, TableAlteration,
};
use crate::data::{DataValue, Expression, Identifier, Instruction, Operand, SimpleExpression};
use crate::serdes::Serializable;

#[derive(Debug, PartialEq)]
pub enum Error {
    // ColumnCountMismatch { columns: usize, values: usize },
}

pub fn generate(commands: Vec<Command>) -> Result<Vec<Instruction>, Error> {
    let mut instructions = vec![];

    for command in commands {
        // Every command should leave behind an empty stack and one value on the accumulator.
        match command {
            Command::AlterPermission {
                role: role_name,
                is_grant,
                permissions,
            } => match permissions {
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
                            role: role_name.clone(),
                            permission: record,
                        });
                    }
                }
                PermissionSet::Database {
                    name,
                    db,
                    table,
                    record,
                } => {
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
                PermissionSet::Table {
                    name,
                    table,
                    record,
                } => {
                    let (name_db, name_table) = match name {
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
                            role: role_name.clone(),
                            database: name_db.clone(),
                            table: name_table.clone(),
                            permission: record,
                        });
                    }
                }
            },

            Command::Create(Creatable::Role { role }) => {
                instructions.push(Instruction::CreateRole { role })
            }
            Command::Show(Showable::Role { name }) => instructions.push(match name {
                Some(role) => Instruction::ShowRole { role },
                None => Instruction::ShowRoles,
            }),
            Command::Drop(Droppable::Role(role)) => {
                instructions.push(Instruction::DropRole { role })
            }

            Command::Create(Creatable::Database(database)) => {
                instructions.push(Instruction::CreateDatabase {
                    database: database.name().to_string(),
                    buffer: database.serialize(),
                })
            }
            Command::Show(Showable::Database { name: db_opt }) => instructions.push(match db_opt {
                Some(database) => Instruction::ShowDatabase { database },
                None => Instruction::ShowDatabases,
            }),
            Command::Drop(Droppable::Database(database)) => {
                instructions.push(Instruction::DropDatabase { database })
            }

            Command::Create(Creatable::Table {
                database,
                table,
                metadata,
            }) => {
                instructions.push(Instruction::CreateTable {
                    database,
                    table,
                    buffer: metadata.serialize(),
                });
            }
            Command::Show(Showable::Table {
                database: db_name,
                table: table_name,
            }) => match (table_name, db_name) {
                (None, _) => instructions.push(Instruction::ShowTables),
                (Some(table), database) => {
                    instructions.push(Instruction::ShowTable { database, table })
                }
            },
            Command::Drop(Droppable::Table { database, table }) => {
                instructions.push(Instruction::DropTable { database, table })
            }

            Command::Select {
                database,
                table,
                columns,
                filter,
                join,
            } => {
                instructions.push(Instruction::Read {
                    database: database.clone(),
                    table: table.to_string(),
                });
                if let Some(join) = join {
                    instructions.push(Instruction::Push);
                    match join {
                        Joinable::Cross { database, table } => {
                            // <> [L]
                            instructions.push(Instruction::Read { database, table });
                            // <R> [L]
                            instructions.push(Instruction::Cross);
                            // <LxR> []
                        }
                        Joinable::Inner {
                            database,
                            table,
                            on,
                        } => {
                            // <> [L]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table,
                            });
                            // <R> [L]
                            instructions.push(Instruction::Cross);
                            // <LxR> []
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> []
                        }
                        Joinable::Left {
                            database,
                            table,
                            on,
                        } => {
                            // <> [L]
                            instructions.push(Instruction::Clone);
                            // <L> [L]
                            instructions.push(Instruction::Push);
                            // <> [L, L]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table: table.clone(),
                            });
                            // <R> [L, L]
                            instructions.push(Instruction::Antijoin {
                                expression: on.clone(),
                            });
                            // <LaR> [L]
                            instructions.push(Instruction::Swap);
                            // <L> [LaR]
                            instructions.push(Instruction::Push);
                            // <> [L, LaR]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table,
                            });
                            // <R> [L, LaR]
                            instructions.push(Instruction::Cross);
                            // <LxR> [LaR]
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> [LaR]
                            instructions.push(Instruction::Swap);
                            // <LaR> [s(LxR)]
                            instructions.push(Instruction::CopyColumns);
                            // <c(LaR)> [s(LxR)]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), c(LaR))> []
                        }
                        Joinable::Right {
                            database,
                            table,
                            on,
                        } => {
                            // <> [L]
                            instructions.push(Instruction::Clone);
                            // <L> [L]
                            instructions.push(Instruction::Push);
                            // <> [L, L]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table: table.clone(),
                            });
                            // <R> [L, L]
                            instructions.push(Instruction::Swap);
                            // <L> [R, L]
                            instructions.push(Instruction::Antijoin {
                                expression: on.clone(),
                            });
                            // <RaL> [L]
                            instructions.push(Instruction::Swap);
                            // <L> [RaL]
                            instructions.push(Instruction::Push);
                            // <> [L, RaL]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table: table.clone(),
                            });
                            // <R> [L, RaL]
                            instructions.push(Instruction::Cross);
                            // <LxR> [RaL]
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> [RaL]
                            instructions.push(Instruction::Swap);
                            // <RaL> [s(LxR)]
                            instructions.push(Instruction::CopyColumns);
                            // <c(RaL)> [s(LxR)]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), c(RaL))> []
                        }
                        Joinable::Outer {
                            database,
                            table,
                            on,
                        } => {
                            // <> [L]
                            instructions.push(Instruction::Clone);
                            // <L> [L]
                            instructions.push(Instruction::Push);
                            // <> [L, L]
                            instructions.push(Instruction::Clone);
                            // <L> [L, L]
                            instructions.push(Instruction::Push);
                            // <> [L, L, L]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table: table.clone(),
                            });
                            // <R> [L, L, L]
                            instructions.push(Instruction::Cross);
                            // <LxR> [L, L]
                            instructions.push(Instruction::Select {
                                expression: on.clone(),
                            });
                            // <s(LxR)> [L, L]
                            instructions.push(Instruction::Swap);
                            // <L> [s(LxR), L]
                            instructions.push(Instruction::Push);
                            // <> [L, s(LxR), L]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table: table.clone(),
                            });
                            // <R> [L, s(LxR), L]
                            instructions.push(Instruction::Antijoin {
                                expression: on.clone(),
                            });
                            // <LaR> [s(LxR), L]
                            instructions.push(Instruction::CopyColumns);
                            // <c(LaR)> [s(LxR), L]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), c(LaR))> [L]
                            instructions.push(Instruction::Swap);
                            // <L> [u(s(LxR), c(LaR))]
                            instructions.push(Instruction::Push);
                            // <> [L, u(s(LxR), c(LaR))]
                            instructions.push(Instruction::Read {
                                database: database.clone(),
                                table,
                            });
                            // <R> [L, u(s(LxR), c(LaR))]
                            instructions.push(Instruction::Swap);
                            // <L> [R, u(s(LxR), c(LaR))]
                            instructions.push(Instruction::Antijoin { expression: on });
                            // <RaL> [u(s(LxR), c(LaR))]
                            instructions.push(Instruction::CopyColumns);
                            // <c(RaL)> [u(s(LxR), c(LaR))]
                            instructions.push(Instruction::Union);
                            // <u(u(s(LxR), c(LaR)),c(RaL))> []
                        }
                    }
                }

                if let Some(filter) = filter {
                    instructions.push(Instruction::Select { expression: filter });
                }

                if let Some(columns) = columns {
                    instructions.push(Instruction::Project { columns });
                }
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
                instructions.push(Instruction::Delete { database, table })
            }

            Command::Insert {
                database,
                table,
                columns: _,
                values,
            } => {
                // TODO: Support partial-tuple insertions.
                // let fields = match columns {
                //     Some(columns) if columns.len() != values.len() => {
                //         return Err(Error::ColumnCountMismatch {
                //             columns: columns.len(),
                //             values: values.len(),
                //         });
                //     }
                //     Some(columns) => columns
                //         .into_iter()
                //         .enumerate()
                //         .map(|(index, col)| Ok(Field::create(col, values[index].clone().into())))
                //         .collect::<Result<Vec<_>, _>>()?,
                //
                //     None => values
                //         .iter()
                //         .map(|y| {
                //             let data_type = match y {
                //                 DataValue::Integer(_) => DataType::Integer,
                //                 DataValue::String(s) => DataType::Char(s.len() as u64),
                //             };
                //             Field::create("".to_string(), data_type)
                //         })
                //         .collect(),
                // };

                instructions.push(Instruction::Put {
                    database: database.clone(),
                    table: table.to_string(),
                    values,
                });
                instructions.push(Instruction::Write { database, table });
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
                instructions.push(Instruction::Write { database, table });
            }

            Command::Alter(alterable) => match alterable {
                Alterable::Role(role, alteration) => match alteration {
                    RoleAlteration::RenameRole { name } => {
                        instructions.push(Instruction::RenameRole { role, name })
                    }
                    RoleAlteration::ChangePassword { password } => {
                        instructions.push(Instruction::ChangeRolePassword { role, password })
                    }
                },
                Alterable::Table {
                    database,
                    table,
                    alteration,
                } => match alteration {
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
                    TableAlteration::AlterColumn { column, field } => {
                        instructions.push(Instruction::AlterTableField {
                            database,
                            table,
                            field: column,
                            metadata: field,
                        });
                    }
                    TableAlteration::DropColumn(column) => {
                        instructions.push(Instruction::Read {
                            database: database.clone(),
                            table: table.clone(),
                        });
                        instructions.push(Instruction::DropColumn {
                            database: database.clone(),
                            table: table.clone(),
                            column,
                        });
                        instructions.push(Instruction::Write { database, table });
                    }
                },
            },
        }
    }

    Ok(instructions)
}
