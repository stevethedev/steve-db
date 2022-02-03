use super::error::Result;
use crate::compiler::lexer::{Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{expect_identifier, expect_token, take_if_token};
use crate::compiler::Command;
use crate::data::Identifier;
use std::iter::Peekable;

pub fn parse_delete<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, Reserved::From.into())?;

    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    let filter = if take_if_token(tokens, Token::Reserved(Reserved::Where)) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    Ok(Command::Delete {
        database,
        table,
        filter,
    })
}
