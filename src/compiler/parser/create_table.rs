use super::error::{Error, Result};
use super::table_builder::{Builder as TableBuilder, BuilderError as TableBuilderError};
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{
    expect_literal_integer, expect_simple_identifier, expect_token, next_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::DataType;
use std::iter::Peekable;

pub fn parse_create_table<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a simple identifier for the table name")?;
    let mut table_builder = TableBuilder::start(name);

    // Table definition
    expect_token(tokens, Token::LeftParen)?;
    loop {
        // Define the primary-key
        if take_if_token(tokens, Reserved::Primary.into()) {
            expect_token(tokens, Reserved::Key.into())?;
            expect_token(tokens, Token::LeftParen)?;
            let mut keys = vec![];
            loop {
                let field_name = expect_simple_identifier(tokens, "column name")?;
                keys.push(field_name);
                if !take_if_token(tokens, Token::Comma) {
                    break;
                }
            }
            expect_token(tokens, Token::RightParen)?;
            if table_builder.with_primary_key(keys).is_none() {
                return Err(Error::Validation(String::from(
                    "Only one primary-key may be defined for the table",
                )));
            }
        }
        // Define a column
        else {
            let field_name =
                expect_simple_identifier(tokens, "a simple identifier for the field name")?;
            let data_type = match next_token(tokens)? {
                Token::Reserved(Reserved::Integer) => DataType::Integer,
                Token::Reserved(Reserved::Char) => {
                    expect_token(tokens, Token::LeftParen)?;
                    let size = expect_literal_integer(tokens, "a size for the CHAR type")?;
                    expect_token(tokens, Token::RightParen)?;

                    if size <= 0 {
                        return Err(Error::InvalidToken(format!(
                            "CHAR({}) has an invalid size",
                            size
                        )));
                    }
                    DataType::Char(size as u64)
                }
                other => {
                    return Err(Error::InvalidToken(format!(
                        "Expected a valid data-type, but found {:?}",
                        other
                    )))
                }
            };
            table_builder.with_field(field_name, data_type);
        }
        if !take_if_token(tokens, Token::Comma) {
            break;
        }
    }

    expect_token(tokens, Token::RightParen)?;
    expect_token(tokens, Token::Semicolon)?;

    let create_table = table_builder.build().map_err(|err| {
        Error::Validation(match err {
            TableBuilderError::Name => String::from("Invalid table name"),
            TableBuilderError::Fields => String::from("Invalid table fields"),
            TableBuilderError::PrimaryKey => String::from("Invalid table primary key"),
        })
    })?;
    Ok(Command::Create(Creatable::Table(create_table)))
}
