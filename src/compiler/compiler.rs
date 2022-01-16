use crate::data::Instruction;

pub fn compile(source: String) -> Result<Vec<Instruction>, String> {
    let tokens = super::lex(source).map_err(|err| format!("Lexing error: {:?}", err))?;
    let commands = super::parse(tokens).map_err(|err| format!("Parsing error: {:?}", err))?;
    let instructions =
        super::generate(commands).map_err(|err| format!("Generating error: {:?}", err))?;

    Ok(instructions)
}
