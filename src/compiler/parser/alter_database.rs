use super::error::{Error, Result};
use crate::compiler::parser::command::{Alterable, Command, DatabaseAlteration, TableAlteration};
use crate::compiler::parser::parse_field::{parse_data_type, parse_field};
use crate::compiler::parser::parse_primary_key::parse_primary_key;
use crate::compiler::parser::util::{
    expect_identifier, expect_reserved_token, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::{Reserved, Token};
use crate::data::{Field, Identifier};
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let database = expect_simple_identifier(tokens, "database name")?;

    expect_token(tokens, &Reserved::Rename.into())?;
    expect_token(tokens, &Reserved::To.into())?;
    let name = expect_simple_identifier(tokens, "new database name")?;
    expect_token(tokens, &Token::Semicolon)?;

    Ok(Command::Alter(Alterable::Database {
        database,
        alteration: DatabaseAlteration::RenameDatabase { name },
    }))
}
