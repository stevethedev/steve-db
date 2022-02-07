use super::error::Result;
use crate::compiler::lexer::{Literal, Reserved, Token};
use crate::compiler::parser::util::{
    expect_identifier, expect_literal, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::Command;
use crate::data::{DataValue, Identifier};
use std::iter::Peekable;

pub fn parse_insert<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &Reserved::Into.into())?;

    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    let columns = if take_if_token(tokens, &Token::LeftParen) {
        let mut columns = vec![];

        loop {
            columns.push(expect_simple_identifier(tokens, "column name")?);
            if !take_if_token(tokens, &Token::Comma) {
                break;
            }
        }

        expect_token(tokens, &Token::RightParen)?;

        Some(columns)
    } else {
        None
    };

    expect_token(tokens, &Reserved::Values.into())?;

    expect_token(tokens, &Token::LeftParen)?;
    let mut values = vec![];
    loop {
        if take_if_token(tokens, &Reserved::Null.into()) {
            values.push(DataValue::Null);
        } else {
            values.push(match expect_literal(tokens, "an insertable value")? {
                Literal::Integer(int) => DataValue::Integer(int),
                Literal::String(str) => DataValue::String(str),
            });
        }
        if !take_if_token(tokens, &Token::Comma) {
            break;
        }
    }
    expect_token(tokens, &Token::RightParen)?;
    // iterate
    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Insert {
        database,
        table,
        columns,
        values,
    })
}
