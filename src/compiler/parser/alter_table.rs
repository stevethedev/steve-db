use super::error::{Error, Result};
use super::table_builder::{Builder as TableBuilder, BuilderError as TableBuilderError};
use crate::compiler::parser::command::{Alterable, Command, Creatable, TableAlteration};
use crate::compiler::parser::parse_field::parse_field;
use crate::compiler::parser::util::{
    expect_literal_integer, expect_reserved_token, expect_simple_identifier, expect_token,
    next_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::{DataType, Field};
use std::iter::Peekable;

pub fn parse_alter_table<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a simple identifier for the table name")?;

    let alteration = match expect_reserved_token(tokens)? {
        Reserved::Rename => parse_rename(tokens)?,
        Reserved::Add => parse_add(tokens)?,
        _ => unimplemented!(),
    };

    Ok(Command::Alter(Alterable::Table(name, alteration)))
}

fn parse_rename<T>(tokens: &mut Peekable<T>) -> Result<TableAlteration>
where
    T: Iterator<Item = Token>,
{
    Ok(match expect_reserved_token(tokens)? {
        Reserved::To => {
            let name = expect_simple_identifier(tokens, "table's new name")?;
            expect_token(tokens, Token::Semicolon)?;
            TableAlteration::RenameTable { name }
        }
        Reserved::Column => {
            let from = expect_simple_identifier(tokens, "column's old name")?;
            take_if_token(tokens, Reserved::To.into());
            let to = expect_simple_identifier(tokens, "column's new name")?;
            expect_token(tokens, Token::Semicolon)?;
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
    Ok(match expect_reserved_token(tokens)? {
        Reserved::Column => {
            let (field_name, data_type) = parse_field(tokens)?;
            expect_token(tokens, Token::Semicolon);
            TableAlteration::AddColumn(Field::create(field_name, data_type))
        }
        Reserved::Primary => unimplemented!(),
        _ => {
            return Err(Error::Validation(String::from(
                "ADD token followed by invalid token",
            )));
        }
    })
}
