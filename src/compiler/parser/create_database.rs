use super::error::Result;
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{expect_simple_identifier, expect_token, take_if_token};
use crate::compiler::{Reserved, Token};
use crate::data::Database;
use std::iter::Peekable;

pub fn parse_create_database<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a database name")?;
    let owner = if take_if_token(tokens, Reserved::Owner.into()) {
        Some(expect_simple_identifier(tokens, "an owner name")?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    let create_db = Database::create(name, owner);

    Ok(Command::Create(Creatable::from(create_db)))
}
