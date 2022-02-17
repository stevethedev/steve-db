use super::error::{Error, Result};
use crate::compiler::parser::command::Command;
use crate::compiler::parser::util::{
    expect_identifier, expect_reserved_token, expect_simple_identifier, expect_token, take_if_token,
};
use crate::compiler::parser::PermissionSet;
use crate::compiler::{Reserved, Token};
use crate::data::{Identifier, Permission};
use std::iter::Peekable;

#[derive(PartialEq, Default)]
#[cfg_attr(test, derive(Debug))]
pub struct WidePermissions {
    pub role: Permission,
    pub db: Permission,
    pub table: Permission,
    pub record: Permission,
}

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    // Permissions to apply
    let permissions = if take_if_token(tokens, &Reserved::All.into()) {
        grant_all(tokens)?
    } else if take_if_token(tokens, &Reserved::Superuser.into()) {
        PermissionSet::Superuser
    } else {
        grant_itemized(tokens)?
    };

    let role = parse_user(tokens, Reserved::To)?;

    expect_token(tokens, &Token::Semicolon)?;

    // Return the value
    Ok(Command::AlterPermission {
        is_grant: true,
        role,
        permissions,
    })
}

pub fn parse_revoke<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    // Permissions to apply
    let permissions = if take_if_token(tokens, &Reserved::All.into()) {
        grant_all(tokens)?
    } else if take_if_token(tokens, &Reserved::Superuser.into()) {
        PermissionSet::Superuser
    } else {
        grant_itemized(tokens)?
    };

    let role = parse_user(tokens, Reserved::From)?;

    expect_token(tokens, &Token::Semicolon)?;

    // Return the value
    Ok(Command::AlterPermission {
        is_grant: false,
        role,
        permissions,
    })
}

enum Scope {
    All,
    Database(String),
    Table(Identifier),
}

fn parse_scope<T>(tokens: &mut Peekable<T>) -> Result<Scope>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &Reserved::On.into())?;

    // Permission scope
    Ok(match expect_reserved_token(tokens)? {
        Reserved::All => Scope::All,
        Reserved::Database => Scope::Database(expect_simple_identifier(tokens, "database name")?),
        Reserved::Table => Scope::Table(expect_identifier(tokens, "table name")?),
        token => {
            return Err(Error::InvalidToken(format!(
                "Expected permission scope, found {}",
                token
            )))
        }
    })
}

fn parse_user<T>(tokens: &mut Peekable<T>, prefix: Reserved) -> Result<String>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &prefix.into())?;

    // Permission user
    expect_simple_identifier(tokens, "role name")
}

fn grant_all<T>(tokens: &mut Peekable<T>) -> Result<PermissionSet>
where
    T: Iterator<Item = Token>,
{
    let role = Permission::full();
    let db = Permission::full();
    let table = Permission::full();
    let record = Permission::full();

    Ok(match parse_scope(tokens)? {
        Scope::All => PermissionSet::Root {
            role,
            db,
            table,
            record,
        },
        Scope::Database(name) => PermissionSet::Database {
            name,
            db,
            table,
            record,
        },
        Scope::Table(name) => PermissionSet::Table {
            name,
            table,
            record,
        },
    })
}

fn grant_itemized<T>(tokens: &mut Peekable<T>) -> Result<PermissionSet>
where
    T: Iterator<Item = Token>,
{
    let mut perms = WidePermissions::default();
    loop {
        match expect_reserved_token(tokens)? {
            Reserved::GrantRole => perms.role.set_grant(true),
            Reserved::GrantDB => perms.db.set_grant(true),
            Reserved::GrantTable => perms.table.set_grant(true),
            Reserved::GrantRecord => perms.record.set_grant(true),
            Reserved::CreateRole => perms.role.set_create(true),
            Reserved::ReadRole => perms.role.set_read(true),
            Reserved::UpdateRole => perms.role.set_update(true),
            Reserved::DeleteRole => perms.role.set_delete(true),
            Reserved::CreateDB => perms.db.set_create(true),
            Reserved::ReadDB => perms.db.set_read(true),
            Reserved::UpdateDB => perms.db.set_update(true),
            Reserved::DeleteDB => perms.db.set_delete(true),
            Reserved::CreateTable => perms.table.set_create(true),
            Reserved::ReadTable => perms.table.set_read(true),
            Reserved::UpdateTable => perms.table.set_update(true),
            Reserved::DeleteTable => perms.table.set_delete(true),
            Reserved::CreateRecord => perms.record.set_create(true),
            Reserved::ReadRecord => perms.record.set_read(true),
            Reserved::UpdateRecord => perms.record.set_update(true),
            Reserved::DeleteRecord => perms.record.set_delete(true),
            token => {
                return Err(Error::InvalidToken(format!(
                    "Expected permission token, found {}",
                    token
                )))
            }
        }
        if !take_if_token(tokens, &Token::Comma) {
            break;
        }
    }

    let WidePermissions {
        role,
        db,
        table,
        record,
    } = perms;

    Ok(match parse_scope(tokens)? {
        Scope::All => PermissionSet::Root {
            role,
            db,
            table,
            record,
        },
        Scope::Database(name) => {
            if role != Permission::empty() {
                return Err(Error::InvalidToken(
                    "Cannot set ROLE permissions on databases".to_string(),
                ));
            }
            PermissionSet::Database {
                name,
                db,
                table,
                record,
            }
        }
        Scope::Table(name) => {
            if role != Permission::empty() {
                return Err(Error::InvalidToken(
                    "Cannot set ROLE permissions on tables".to_string(),
                ));
            }

            if db != Permission::empty() {
                return Err(Error::InvalidToken(
                    "Cannot set DATABASE permissions on tables".to_string(),
                ));
            }

            PermissionSet::Table {
                name,
                table,
                record,
            }
        }
    })
}
