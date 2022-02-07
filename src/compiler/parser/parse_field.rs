use super::error::{Error, Result};
use crate::compiler::parser::util::{
    expect_literal_integer, expect_simple_identifier, expect_token, next_token,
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
        parse_data_type(tokens)?,
    ))
}

pub fn parse_data_type<T>(tokens: &mut Peekable<T>) -> Result<DataType>
where
    T: Iterator<Item = Token>,
{
    Ok(match next_token(tokens)? {
        Token::Reserved(Reserved::Integer) => DataType::Integer,
        Token::Reserved(Reserved::Char) => {
            expect_token(tokens, &Token::LeftParen)?;
            let size = expect_literal_integer(tokens, "a size for the CHAR type")?;
            expect_token(tokens, &Token::RightParen)?;

            if size <= 0 {
                return Err(Error::InvalidToken(format!(
                    "CHAR({}) has an invalid size",
                    size
                )));
            }
            DataType::Char(
                u64::try_from(size)
                    .map_err(|err| Error::Validation(format!("Invalid field size: {}", err)))?,
            )
        }
        other => {
            return Err(Error::InvalidToken(format!(
                "Expected a valid data-type, but found {:?}",
                other
            )))
        }
    })
}
