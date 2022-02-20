use super::error::Result;
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{expect_simple_identifier, expect_token};
use crate::compiler::Token;
use crate::data::Database;
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let database = expect_simple_identifier(tokens, "a database name")?;

    expect_token(tokens, &Token::Semicolon)?;

    let metadata = Database::create();

    Ok(Command::Create(Creatable::Database { database, metadata }))
}
