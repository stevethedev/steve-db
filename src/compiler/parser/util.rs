use super::error::{Error, Result};
use crate::compiler::lexer::Reserved;
use crate::compiler::{Literal, Token};
use crate::data::Identifier;
use std::iter::Peekable;

pub fn next_token<T>(tokens: &mut Peekable<T>) -> Result<Token>
where
    T: Iterator<Item = Token>,
{
    tokens.next().ok_or(Error::Incomplete)
}

pub fn expect_token<T>(tokens: &mut Peekable<T>, token: &Token) -> Result<Token>
where
    T: Iterator<Item = Token>,
{
    let next = next_token(tokens)?;
    if token == &next {
        Ok(next)
    } else {
        Err(Error::InvalidToken(format!(
            "Expected {}, but received {}",
            token, next
        )))
    }
}

pub fn expect_reserved_token<T>(tokens: &mut Peekable<T>) -> Result<Reserved>
where
    T: Iterator<Item = Token>,
{
    match next_token(tokens)? {
        Token::Reserved(reserved) => Ok(reserved),
        t => Err(Error::InvalidToken(format!(
            "Expected a reserved word, but got {}",
            t
        ))),
    }
}

pub fn take_if_token<T>(tokens: &mut Peekable<T>, token: &Token) -> bool
where
    T: Iterator<Item = Token>,
{
    tokens.next_if(|next| token == next).is_some()
}

pub fn take_if_identifier<T>(tokens: &mut Peekable<T>) -> Option<Identifier>
where
    T: Iterator<Item = Token>,
{
    tokens
        .next_if(|next| matches!(next, Token::Identifier(_)))
        .and_then(|x| match x {
            Token::Identifier(ident) => Some(ident),
            _ => None,
        })
}

pub fn expect_identifier<T>(tokens: &mut Peekable<T>, desc: &str) -> Result<Identifier>
where
    T: Iterator<Item = Token>,
{
    match next_token(tokens)? {
        Token::Identifier(ident) => Ok(ident),
        found => Err(Error::InvalidToken(format!(
            "Expected {}, but found {}",
            desc, found
        ))),
    }
}

pub fn expect_simple_identifier<T>(tokens: &mut Peekable<T>, desc: &str) -> Result<String>
where
    T: Iterator<Item = Token>,
{
    match expect_identifier(tokens, desc)? {
        Identifier::Simple(str) => Ok(str),
        found @ Identifier::Compound(..) => Err(Error::InvalidToken(format!(
            "Expected {}, but found {}",
            desc, found
        ))),
    }
}

pub fn expect_literal<T>(tokens: &mut Peekable<T>, desc: &str) -> Result<Literal>
where
    T: Iterator<Item = Token>,
{
    match next_token(tokens)? {
        Token::Literal(literal) => Ok(literal),
        found => Err(Error::InvalidToken(format!(
            "Expected {}, but found {}",
            desc, found
        ))),
    }
}

pub fn expect_literal_string<T>(tokens: &mut Peekable<T>, desc: &str) -> Result<String>
where
    T: Iterator<Item = Token>,
{
    match expect_literal(tokens, desc)? {
        Literal::String(string) => Ok(string),
        found @ Literal::Integer(_) => Err(Error::InvalidToken(format!(
            "Expected {}, but found {}",
            desc, found
        ))),
    }
}

pub fn expect_literal_integer<T>(tokens: &mut Peekable<T>, desc: &str) -> Result<i64>
where
    T: Iterator<Item = Token>,
{
    match expect_literal(tokens, desc)? {
        Literal::Integer(int) => Ok(int),
        found @ Literal::String(_) => Err(Error::InvalidToken(format!(
            "Expected {}, but found {}",
            desc, found
        ))),
    }
}
