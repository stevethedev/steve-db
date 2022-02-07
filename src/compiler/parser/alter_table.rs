use super::error::{Error, Result};
use crate::compiler::parser::command::{Alterable, Command, TableAlteration};
use crate::compiler::parser::parse_field::{parse_data_type, parse_field};
use crate::compiler::parser::parse_primary_key::parse_primary_key;
use crate::compiler::parser::util::{
    expect_identifier, expect_reserved_token, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::{Field, Identifier};
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };

    let alteration = match expect_reserved_token(tokens)? {
        Reserved::Rename => parse_rename(tokens)?,
        Reserved::Add => parse_add(tokens)?,
        Reserved::Drop => parse_drop(tokens)?,
        Reserved::Alter => {
            expect_token(tokens, &Reserved::Column.into())?;
            parse_column(tokens)?
        }
        t => {
            return Err(Error::InvalidToken(format!(
                "Expected {}, {}, {}, or {}, but found {}",
                Reserved::Rename,
                Reserved::Add,
                Reserved::Drop,
                Reserved::Alter,
                t
            )))
        }
    };

    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Alter(Alterable::Table {
        database,
        table,
        alteration,
    }))
}

fn parse_column<T>(tokens: &mut Peekable<T>) -> Result<TableAlteration>
where
    T: Iterator<Item = Token>,
{
    let column = expect_simple_identifier(tokens, "column name")?;
    expect_token(tokens, &Reserved::Type.into())?;
    let data_type = parse_data_type(tokens)?;
    Ok(TableAlteration::AlterColumn { column, data_type })
}

fn parse_rename<T>(tokens: &mut Peekable<T>) -> Result<TableAlteration>
where
    T: Iterator<Item = Token>,
{
    Ok(match expect_reserved_token(tokens)? {
        Reserved::To => {
            let name = expect_simple_identifier(tokens, "table's new name")?;
            TableAlteration::RenameTable { name }
        }
        Reserved::Column => {
            let from = expect_simple_identifier(tokens, "column's old name")?;
            take_if_token(tokens, &Reserved::To.into());
            let to = expect_simple_identifier(tokens, "column's new name")?;
            TableAlteration::RenameColumn { from, to }
        }
        _ => {
            return Err(Error::Validation(String::from(
                "RENAME token followed by invalid tokens",
            )))
        }
    })
}

fn parse_add<T>(tokens: &mut Peekable<T>) -> Result<TableAlteration>
where
    T: Iterator<Item = Token>,
{
    if let Some(keys) = parse_primary_key(tokens)? {
        return Ok(TableAlteration::SetPrimaryKey(keys));
    }

    Ok(match expect_reserved_token(tokens)? {
        Reserved::Column => {
            let (field_name, data_type) = parse_field(tokens)?;
            TableAlteration::AddColumn(Field::create(field_name, data_type))
        }
        _ => {
            return Err(Error::Validation(String::from(
                "ADD token followed by invalid token",
            )));
        }
    })
}

fn parse_drop<T>(tokens: &mut Peekable<T>) -> Result<TableAlteration>
where
    T: Iterator<Item = Token>,
{
    Ok(match expect_reserved_token(tokens)? {
        Reserved::Primary => {
            expect_token(tokens, &Reserved::Key.into())?;
            TableAlteration::SetPrimaryKey(vec![])
        }
        Reserved::Column => {
            TableAlteration::DropColumn(expect_simple_identifier(tokens, "column name")?)
        }
        token => return Err(Error::InvalidToken(format!("{:?}", token))),
    })
}
