use super::error::Result;
use crate::compiler::lexer::{Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{
    expect_identifier, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::parser::Joinable;
use crate::compiler::Command;
use crate::data::{Expression, Identifier};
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
            columns.push(expect_identifier(tokens, "column name")?);
            if !take_if_token(tokens, Token::Comma) {
                break;
            }
        }
        Some(columns)
    };

    expect_token(tokens, Reserved::From.into())?;

    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    let join = if take_if_token(tokens, Reserved::Inner.into()) {
        let (database, table, on) = parse_joins(tokens)?;
        Some(Joinable::Inner {
            database,
            table,
            on,
        })
    } else if take_if_token(tokens, Reserved::Left.into()) {
        let (database, table, on) = parse_joins(tokens)?;
        Some(Joinable::Left {
            database,
            table,
            on,
        })
    } else if take_if_token(tokens, Reserved::Right.into()) {
        let (database, table, on) = parse_joins(tokens)?;
        Some(Joinable::Right {
            database,
            table,
            on,
        })
    } else if take_if_token(tokens, Reserved::Outer.into()) {
        let (database, table, on) = parse_joins(tokens)?;
        Some(Joinable::Outer {
            database,
            table,
            on,
        })
    } else if take_if_token(tokens, Reserved::Cross.into()) {
        expect_token(tokens, Reserved::Join.into())?;
        let (database, table) = match expect_identifier(tokens, "join table")? {
            Identifier::Simple(table) => (None, table),
            Identifier::Compound(database, table) => (Some(database), table),
        };
        Some(Joinable::Cross { database, table })
    } else {
        None
    };

    let filter = if take_if_token(tokens, Reserved::Where.into()) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    // TODO: Include the database on this stack.
    let columns = columns.map(|cols| cols.into_iter().map(|col_name| col_name).collect());

    Ok(Command::Select {
        database,
        table,
        columns,
        join,
        filter,
    })
}

fn parse_joins<T>(tokens: &mut Peekable<T>) -> Result<(Option<String>, String, Expression)>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, Reserved::Join.into())?;
    let (database, table) = match expect_identifier(tokens, "join table")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };
    expect_token(tokens, Reserved::On.into())?;

    Ok((database, table, parse_expression(tokens)?))
}
