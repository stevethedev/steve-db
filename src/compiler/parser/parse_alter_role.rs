use super::error::Result;
use crate::compiler::parser::command::{Alterable, Command};
use crate::compiler::parser::error::Error;
use crate::compiler::parser::util::{
    expect_literal_string, expect_reserved_token, expect_simple_identifier, expect_token,
};
use crate::compiler::parser::RoleAlteration;
use crate::compiler::{Reserved, Token};
use std::iter::Peekable;

pub fn parse_alter_role<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let name = expect_simple_identifier(tokens, "a simple identifier for the table name")?;

    let alteration = match expect_reserved_token(tokens)? {
        Reserved::Rename => parse_rename(tokens)?,
        Reserved::Password => parse_password(tokens)?,
        _ => {
            return Err(Error::InvalidToken(format!(
                "Expected token {} or {}",
                Reserved::Rename,
                Reserved::Password
            )))
        }
    };

    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Alter(Alterable::Role(name, alteration)))
}

fn parse_rename<T>(tokens: &mut Peekable<T>) -> Result<RoleAlteration>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &Reserved::To.into())?;
    let name = expect_simple_identifier(tokens, "role name")?;
    Ok(RoleAlteration::RenameRole { name })
}

fn parse_password<T>(tokens: &mut Peekable<T>) -> Result<RoleAlteration>
where
    T: Iterator<Item = Token>,
{
    let password = expect_literal_string(tokens, "password")?;
    Ok(RoleAlteration::ChangePassword { password })
}
