use super::parser::{Command, Creatable, Showable};
use crate::compiler::lexer::Identifier;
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
            Command::Select { table } => instructions.push(Instruction::Read { table }),

            Command::Insert {
                table,
                columns,
                values,
            } => {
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

                let values =
                    vec![serialize_field_values(&fields, &values)
                        .ok_or(Error::SerializationError)?];

                instructions.push(Instruction::Put { fields, values });
                instructions.push(Instruction::Write { table });
            }
            _ => unimplemented!(),
        }
    }

    Ok(instructions)
}
