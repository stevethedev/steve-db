use super::parser::{Command, Creatable, Showable};
use crate::data::{Database, Instruction};
use crate::serdes::Serializable;

pub fn generate(commands: Vec<Command>) -> Result<Vec<Instruction>, ()> {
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
            _ => unimplemented!(),
        }
    }

    Ok(instructions)
}
