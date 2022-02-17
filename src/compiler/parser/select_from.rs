use super::error::Result;
use crate::compiler::lexer::{Reserved, Token};
use crate::compiler::parser::parse_expression::parse_expression;
use crate::compiler::parser::util::{expect_identifier, expect_token, take_if_token};
use crate::compiler::parser::Joinable;
use crate::compiler::Command;
use crate::data::{Expression, Identifier};
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let select = parse_internal(tokens)?;
    expect_token(tokens, &Token::Semicolon)?;

    Ok(select)
}

pub fn parse_internal<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let columns = if take_if_token(tokens, &Token::Asterisk) {
        None
    } else {
        let mut columns = vec![];
        loop {
            columns.push(expect_identifier(tokens, "column name")?);
            if !take_if_token(tokens, &Token::Comma) {
                break;
            }
        }
        Some(columns)
    };

    expect_token(tokens, &Reserved::From.into())?;

    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    let mut joins = vec![];
    loop {
        let join = if take_if_token(tokens, &Reserved::Inner.into()) {
            let (database, table, on) = parse_joins(tokens)?;
            Some(Joinable::Inner {
                database,
                table,
                on,
            })
        } else if take_if_token(tokens, &Reserved::Left.into()) {
            let (database, table, on) = parse_joins(tokens)?;
            Some(Joinable::Left {
                database,
                table,
                on,
            })
        } else if take_if_token(tokens, &Reserved::Right.into()) {
            let (database, table, on) = parse_joins(tokens)?;
            Some(Joinable::Right {
                database,
                table,
                on,
            })
        } else if take_if_token(tokens, &Reserved::Outer.into()) {
            let (database, table, on) = parse_joins(tokens)?;
            Some(Joinable::Outer {
                database,
                table,
                on,
            })
        } else if take_if_token(tokens, &Reserved::Cross.into()) {
            expect_token(tokens, &Reserved::Join.into())?;
            let (database, table) = match expect_identifier(tokens, "join table")? {
                Identifier::Simple(table) => (None, table),
                Identifier::Compound(database, table) => (Some(database), table),
            };
            Some(Joinable::Cross { database, table })
        } else {
            None
        };

        match join {
            Some(joinable) => joins.push(joinable),
            None => break,
        };
    }

    let filter = if take_if_token(tokens, &Reserved::Where.into()) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    // TODO: Include the database on this stack.
    // let columns = columns.clone();

    let select = Command::Select {
        database,
        table,
        columns,
        joins,
        filter,
    };

    Ok(if take_if_token(tokens, &Reserved::Union.into()) {
        expect_token(tokens, &Reserved::Select.into())?;
        let second = parse_internal(tokens)?;
        Command::Union(Box::new(select), Box::new(second))
    } else if take_if_token(tokens, &Reserved::Intersect.into()) {
        expect_token(tokens, &Reserved::Select.into())?;
        let second = parse_internal(tokens)?;
        Command::Intersect(Box::new(select), Box::new(second))
    } else if take_if_token(tokens, &Reserved::Difference.into()) {
        expect_token(tokens, &Reserved::Select.into())?;
        let second = parse_internal(tokens)?;
        Command::Difference(Box::new(select), Box::new(second))
    } else {
        select
    })
}

fn parse_joins<T>(tokens: &mut Peekable<T>) -> Result<(Option<String>, String, Expression)>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &Reserved::Join.into())?;
    let (database, table) = match expect_identifier(tokens, "join table")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };
    expect_token(tokens, &Reserved::On.into())?;

    Ok((database, table, parse_expression(tokens)?))
}
