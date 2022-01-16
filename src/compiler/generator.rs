use super::parser::{Command, Creatable, Showable};
use crate::data::{Database, Instruction};

pub fn generate(commands: Vec<Command>) -> Result<Vec<Instruction>, ()> {
    let mut instructions = vec![];

    for command in commands {
        match command {
            Command::Create(Creatable::Database(database)) => {
                instructions.push(Instruction::CreateDatabase(database))
            }
            Command::Show(Showable::Database) => instructions.push(Instruction::ShowDatabases),

            Command::Create(Creatable::Table(table)) => {
                instructions.push(Instruction::CreateTable(table));
            }
            Command::Show(Showable::Table) => instructions.push(Instruction::ShowTables),
            _ => unimplemented!(),
        }
    }

    Ok(instructions)
}
