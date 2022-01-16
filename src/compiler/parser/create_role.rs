use super::error::Result;
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{
    expect_literal_string, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::Role;
use std::iter::Peekable;

pub fn parse_create_role<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a role name")?;
    let password = if take_if_token(tokens, Reserved::Password.into()) {
        Some(expect_literal_string(tokens, "password string")?)
    } else {
        None
    };
    expect_token(tokens, Token::Semicolon)?;

    let create_role = Role::create(name, password);

    return Ok(Command::Create(Creatable::Role(create_role)));
}
