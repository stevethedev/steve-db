use super::error::Result;
use crate::compiler::lexer::{Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{expect_simple_identifier, expect_token, take_if_token};
use crate::compiler::parser::Joinable;
use crate::compiler::Command;
use crate::data::Expression;
use std::iter::Peekable;

pub fn parse_select<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let columns = if take_if_token(tokens, Token::Asterisk) {
        None
    } else {
        let mut columns = vec![];
        loop {
            columns.push(expect_simple_identifier(tokens, "column name")?);
            if !take_if_token(tokens, Token::Comma) {
                break;
            }
        }
        Some(columns)
    };

    expect_token(tokens, Reserved::From.into())?;

    let table = expect_simple_identifier(tokens, "table name")?;

    let join = if take_if_token(tokens, Reserved::Inner.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Inner { table, on })
    } else if take_if_token(tokens, Reserved::Left.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Left { table, on })
    } else if take_if_token(tokens, Reserved::Right.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Right { table, on })
    } else if take_if_token(tokens, Reserved::Outer.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Outer { table, on })
    } else if take_if_token(tokens, Reserved::Cross.into()) {
        expect_token(tokens, Reserved::Join.into())?;
        let table = expect_simple_identifier(tokens, "join table")?;
        Some(Joinable::Cross { table })
    } else {
        None
    };

    let filter = if take_if_token(tokens, Reserved::Where.into()) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    Ok(Command::Select {
        table,
        columns,
        join,
        filter,
    })
}

fn parse_joins<T>(tokens: &mut Peekable<T>) -> Result<(String, Expression)>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, Reserved::Join.into())?;
    let table = expect_simple_identifier(tokens, "join table")?;
    expect_token(tokens, Reserved::On.into())?;

    Ok((table, parse_expression(tokens)?))
}
