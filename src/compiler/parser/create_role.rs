use super::error::Result;
use crate::compiler::parser::command::{Command, Creatable};
use crate::compiler::parser::util::{
    expect_literal_string, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::crypto::password_hash;
use crate::data::Role;
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a role name")?;
    let password = if take_if_token(tokens, &Reserved::Password.into()) {
        Some(expect_literal_string(tokens, "password string")?)
    } else {
        None
    };

    let role = Role::create(name, password_hash(&password.unwrap_or_default()));

    // TODO: Enable superuser creation
    // if take_if_token(tokens, Reserved::Superuser.into()) {
    //     role.set_is_superuser(true);
    // }

    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Create(Creatable::Role { role }))
}
