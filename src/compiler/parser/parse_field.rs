use super::error::{Error, Result};
use super::table_builder::{Builder as TableBuilder, BuilderError as TableBuilderError};
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{
    expect_literal_integer, expect_simple_identifier, expect_token, next_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::DataType;
use std::iter::Peekable;

pub fn parse_field<T>(tokens: &mut Peekable<T>) -> Result<(String, DataType)>
where
    T: Iterator<Item = Token>,
{
    Ok((
        expect_simple_identifier(tokens, "a simple identifier for the field name")?,
        match next_token(tokens)? {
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
        },
    ))
}
