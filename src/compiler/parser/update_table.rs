use super::error::{Error, Result};
use crate::compiler::lexer::{Literal, Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{
    expect_identifier, expect_literal, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::Command;
use crate::data::{DataValue, Identifier};
use std::iter::Peekable;

pub fn parse_update<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    expect_token(tokens, Reserved::Set.into())?;

    let mut columns = vec![];
    let mut values = vec![];
    loop {
        columns.push(expect_simple_identifier(tokens, "column name")?);
        expect_token(tokens, Token::Equal)?;
        values.push(match expect_literal(tokens, "column value")? {
            Literal::String(str) => DataValue::String(str),
            Literal::Integer(int) => DataValue::Integer(int),
        });

        if !take_if_token(tokens, Token::Comma) {
            break;
        }
    }

    let filter = if take_if_token(tokens, Token::Reserved(Reserved::Where)) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    let num_cols = columns.len();
    for i in 0..num_cols {
        let column = &columns[i];
        for other in &columns[(i + 1)..num_cols] {
            if column == other {
                return Err(Error::Validation(format!(
                    "The field {} is updated more than once",
                    column
                )));
            }
        }
    }

    if values.len() != columns.len() {
        // This should literally never happen.
        return Err(Error::Validation(format!(
            "Provided {} columns and {} values",
            columns.len(),
            values.len()
        )));
    }

    Ok(Command::Update {
        database,
        table,
        columns,
        values,
        filter,
    })
}
