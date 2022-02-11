use super::error::Result;
use crate::compiler::parser::command::{Alterable, Command, DatabaseAlteration};
use crate::compiler::parser::util::{expect_simple_identifier, expect_token};
use crate::compiler::{Reserved, Token};
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let database = expect_simple_identifier(tokens, "database name")?;

    expect_token(tokens, &Reserved::Rename.into())?;
    expect_token(tokens, &Reserved::To.into())?;
    let name = expect_simple_identifier(tokens, "new database name")?;
    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Alter(Alterable::Database {
        database,
        alteration: DatabaseAlteration::RenameDatabase { name },
    }))
}
