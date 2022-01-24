use super::error::Result;
use crate::compiler::lexer::{Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{expect_simple_identifier, expect_token, take_if_token};
use crate::compiler::Command;
use std::iter::Peekable;

pub fn parse_delete<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, Reserved::From.into())?;

    let table = expect_simple_identifier(tokens, "table name")?;

    let filter = if take_if_token(tokens, Token::Reserved(Reserved::Where)) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    Ok(Command::Delete { table, filter })
}
