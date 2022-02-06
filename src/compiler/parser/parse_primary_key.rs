use super::error::Result;
use crate::compiler::parser::util::{expect_simple_identifier, expect_token, take_if_token};
use crate::compiler::{Reserved, Token};
use std::iter::Peekable;

pub fn parse_primary_key<T>(tokens: &mut Peekable<T>) -> Result<Option<Vec<String>>>
where
    T: Iterator<Item = Token>,
{
    Ok(if take_if_token(tokens, &Reserved::Primary.into()) {
        expect_token(tokens, &Reserved::Key.into())?;
        expect_token(tokens, &Token::LeftParen)?;
        let mut keys = vec![];
        loop {
            let field_name = expect_simple_identifier(tokens, "column name")?;
            keys.push(field_name);
            if !take_if_token(tokens, &Token::Comma) {
                break;
            }
        }
        expect_token(tokens, &Token::RightParen)?;
        Some(keys)
    } else {
        None
    })
}
