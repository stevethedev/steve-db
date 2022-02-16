use super::{Command, Error, Reserved, Result, Token};
use crate::compiler::parser::command::ShowGrant;
use crate::compiler::parser::util::{
    expect_reserved_token, expect_token, take_if_identifier, take_if_token,
};
use crate::data::Identifier;
use std::iter::Peekable;

pub fn parse<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, &Reserved::On.into())?;

    Ok(Command::ShowGrant(match expect_reserved_token(tokens)? {
        // SHOW GRANTS ON ROLES;
        Reserved::Roles => ShowGrant::AllRoles,

        // SHOW GRANTS ON DATABASES;
        Reserved::Databases => ShowGrant::AllDatabases,

        // SHOW GRANTS ON DATABASE [dbname];
        Reserved::Database => ShowGrant::Database {
            database: parse_db_name(tokens)?,
        },

        Reserved::Tables => {
            if take_if_token(tokens, &Reserved::In.into()) {
                // SHOW GRANTS ON TABLES IN DATABASE [dbname];
                expect_token(tokens, &Reserved::Database.into())?;
                ShowGrant::Tables {
                    database: parse_db_name(tokens)?,
                }
            } else {
                // SHOW GRANTS ON TABLES;
                ShowGrant::AllTables
            }
        }

        Reserved::Table => {
            // SHOW GRANTS ON TABLE [<dbname>.]<tablename>;
            let (database, table) = parse_table_name(tokens)?;
            ShowGrant::Table { database, table }
        }

        Reserved::Records => {
            if take_if_token(tokens, &Reserved::In.into()) {
                match expect_reserved_token(tokens)? {
                    // SHOW GRANTS ON RECORDS IN DATABASE [dbname];
                    Reserved::Database => ShowGrant::Records {
                        database: parse_db_name(tokens)?,
                        table: None,
                    },

                    // SHOW GRANTS ON RECORDS IN TABLE [<dbname>.]<tablename>;
                    Reserved::Table => {
                        let (database, table) = parse_table_name(tokens)?;
                        ShowGrant::Records {
                            database,
                            table: Some(table),
                        }
                    }

                    token => {
                        return Err(Error::InvalidToken(format!("Unexpected token {}", token)))
                    }
                }
            } else {
                // SHOW GRANTS ON RECORDS;
                ShowGrant::AllRecords
            }
        }

        token => {
            return Err(Error::InvalidToken(format!("Unexpected token {}", token)));
        }
    }))
}

fn parse_db_name<T>(tokens: &mut Peekable<T>) -> Result<Option<String>>
where
    T: Iterator<Item = Token>,
{
    Ok(match take_if_identifier(tokens) {
        Some(Identifier::Simple(name)) => Some(name),
        Some(Identifier::Compound(_, _)) => {
            return Err(Error::InvalidToken(String::from(
                "Expected a simple identifier for the database name",
            )))
        }
        None => None,
    })
}

fn parse_table_name<T>(tokens: &mut Peekable<T>) -> Result<(Option<String>, String)>
where
    T: Iterator<Item = Token>,
{
    Ok(match take_if_identifier(tokens) {
        Some(Identifier::Simple(name)) => (None, name),
        Some(Identifier::Compound(dbname, tablename)) => (Some(dbname), tablename),
        None => {
            return Err(Error::InvalidToken(String::from(
                "Expected an identifier for the table name",
            )))
        }
    })
}
