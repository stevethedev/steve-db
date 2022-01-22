use super::parser::{Command, Creatable, Showable};
use crate::compiler::lexer::Identifier;
use crate::compiler::parser::Joinable;
use crate::data::{serialize_field_values, DataType, DataValue, Database, Field, Instruction};
use crate::serdes::Serializable;

#[derive(Debug, PartialEq)]
pub enum Error {
    SerializationError,
    InvalidIdentifier,
    ColumnCountMismatch { columns: usize, values: usize },
}

pub fn generate(commands: Vec<Command>) -> Result<Vec<Instruction>, Error> {
    let mut instructions = vec![];

    for command in commands {
        // Every command should leave behind an empty stack and one value on the accumulator.
        match command {
            Command::Create(Creatable::Database(database)) => instructions.push(
                Instruction::CreateDatabase(database.name().to_string(), database.serialize()),
            ),
            Command::Show(Showable::Database) => instructions.push(Instruction::ShowDatabases),

            Command::Create(Creatable::Table(table)) => {
                instructions.push(Instruction::CreateTable(
                    table.name().to_string(),
                    table.serialize(),
                ));
            }
            Command::Show(Showable::Table) => instructions.push(Instruction::ShowTables),
            Command::Select {
                table,
                columns,
                filter,
                join,
            } => {
                instructions.push(Instruction::Read {
                    table: table.to_string(),
                });
                if let Some(join) = join {
                    instructions.push(Instruction::Push);
                    match join {
                        Joinable::Cross { table } => {
                            // <> [L]
                            instructions.push(Instruction::Read { table });
                            // <R> [L]
                            instructions.push(Instruction::Cross);
                            // <LxR> []
                        }
                        Joinable::Inner { table, on } => {
                            // <> [L]
                            instructions.push(Instruction::Read { table });
                            // <R> [L]
                            instructions.push(Instruction::Cross);
                            // <LxR> []
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> []
                        }
                        Joinable::Left { table, on } => {
                            // <> [L]
                            instructions.push(Instruction::Clone);
                            // <L> [L]
                            instructions.push(Instruction::Push);
                            // <> [L, L]
                            instructions.push(Instruction::Read {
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
                            instructions.push(Instruction::Read { table });
                            // <R> [L, LaR]
                            instructions.push(Instruction::Cross);
                            // <LxR> [LaR]
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> [LaR]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), LaR)> []
                        }
                        Joinable::Right { table, on } => {
                            // <> [L]
                            instructions.push(Instruction::Clone);
                            // <L> [L]
                            instructions.push(Instruction::Push);
                            // <> [L, L]
                            instructions.push(Instruction::Read {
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
                                table: table.clone(),
                            });
                            // <R> [L, RaL]
                            instructions.push(Instruction::Cross);
                            // <LxR> [RaL]
                            instructions.push(Instruction::Select { expression: on });
                            // <s(LxR)> [RaL]
                            instructions.push(Instruction::Swap);
                            // <RaL> [s(LxR)]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), RaL)> []
                        }
                        Joinable::Outer { table, on } => {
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
                                table: table.clone(),
                            });
                            // <R> [L, s(LxR), L]
                            instructions.push(Instruction::Antijoin {
                                expression: on.clone(),
                            });
                            // <LaR> [s(LxR), L]
                            instructions.push(Instruction::Union);
                            // <u(s(LxR), LaR)> [L]
                            instructions.push(Instruction::Swap);
                            // <L> [u(s(LxR), LaR)]
                            instructions.push(Instruction::Push);
                            // <> [L, u(s(LxR), LaR)]
                            instructions.push(Instruction::Read { table });
                            // <R> [L, u(s(LxR), LaR)]
                            instructions.push(Instruction::Swap);
                            // <L> [R, u(s(LxR), LaR)]
                            instructions.push(Instruction::Antijoin { expression: on });
                            // <RaL> [u(s(LxR), LaR)]
                            instructions.push(Instruction::Union);
                            // <u(u(s(LxR), LaR),RaL)> []
                        }
                        _ => unimplemented!(),
                    }
                }

                if let Some(filter) = filter {
                    instructions.push(Instruction::Select { expression: filter });
                }

                if let Some(columns) = columns {
                    instructions.push(Instruction::Project { columns });
                }
            }

            Command::Insert {
                table,
                columns,
                values,
            } => {
                // TODO: Support partial-tuple insertions.
                let fields = match columns {
                    Some(columns) if columns.len() != values.len() => {
                        return Err(Error::ColumnCountMismatch {
                            columns: columns.len(),
                            values: values.len(),
                        });
                    }
                    Some(columns) => columns
                        .into_iter()
                        .enumerate()
                        .map(|(index, col)| Ok(Field::create(col, values[index].clone().into())))
                        .collect::<Result<Vec<_>, _>>()?,

                    None => values
                        .iter()
                        .map(|y| {
                            let data_type = match y {
                                DataValue::Integer(_) => DataType::Integer,
                                DataValue::String(s) => DataType::Char(s.len() as u64),
                            };
                            Field::create("".to_string(), data_type)
                        })
                        .collect(),
                };

                instructions.push(Instruction::Put {
                    table: table.to_string(),
                    values,
                });
                instructions.push(Instruction::Write { table });
            }
            _ => unimplemented!(),
        }
    }

    Ok(instructions)
}
