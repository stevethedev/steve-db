use super::error::{Error, Result};
use super::table_builder::{Builder as TableBuilder, BuilderError as TableBuilderError};
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::parse_field::parse_field;
use crate::compiler::parser::parse_primary_key::parse_primary_key;
use crate::compiler::parser::util::{expect_identifier, expect_token, take_if_token};
use crate::compiler::Token;
use crate::data::Identifier;
use std::iter::Peekable;

pub fn parse_create_table<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let (database, table) = match expect_identifier(tokens, "table name")? {
        Identifier::Simple(table) => (None, table),
        Identifier::Compound(database, table) => (Some(database), table),
    };
    let mut table_builder = TableBuilder::start();

    // Table definition
    expect_token(tokens, Token::LeftParen)?;
    loop {
        // Define the primary-key
        if let Some(keys) = parse_primary_key(tokens)? {
            if table_builder.with_primary_key(keys).is_none() {
                return Err(Error::Validation(String::from(
                    "Only one primary-key may be defined for the table",
                )));
            }
        }
        // Define a column
        else {
            let (field_name, data_type) = parse_field(tokens)?;
            table_builder.with_field(field_name, data_type);
        }
        if !take_if_token(tokens, Token::Comma) {
            break;
        }
    }

    expect_token(tokens, Token::RightParen)?;
    expect_token(tokens, Token::Semicolon)?;

    let metadata = table_builder.build().map_err(|err| {
        Error::Validation(match err {
            TableBuilderError::Name => String::from("Invalid table name"),
            TableBuilderError::Fields => String::from("Invalid table fields"),
            TableBuilderError::PrimaryKey => String::from("Invalid table primary key"),
        })
    })?;
    Ok(Command::Create(Creatable::Table {
        database,
        table,
        metadata,
    }))
}
