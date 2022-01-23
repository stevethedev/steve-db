mod generator;
mod lexer;
mod parser;

pub use crate::data::Instruction;
use generator::generate;
use lexer::{lex, Identifier, Literal, Reserved, Token};
use parser::parse;
pub use parser::{Command, Creatable};

pub fn compile(source: String) -> Result<Vec<Instruction>, String> {
    let tokens = lex(source).map_err(|err| format!("Lexing error: {:?}", err))?;
    let commands = parse(tokens).map_err(|err| format!("Parsing error: {:?}", err))?;
    let instructions = generate(commands).map_err(|err| format!("Generating error: {:?}", err))?;

    Ok(instructions)
}
