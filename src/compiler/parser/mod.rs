mod alter_database;
mod alter_table;
mod command;
mod create_database;
mod create_role;
mod create_table;
mod delete_from;
mod error;
mod grant;
mod insert_into;
mod parse_alter_role;
mod parse_expression;
mod parse_field;
mod parse_primary_key;
mod select_from;
mod table_builder;
mod update_table;
mod util;

pub use self::command::{
    Alterable, Command, Creatable, DatabaseAlteration, Droppable, Joinable, PermissionSet,
    RoleAlteration, Showable, TableAlteration,
};
use self::{
    error::{Error, Result},
    insert_into::parse_insert,
    parse_alter_role::parse_alter_role,
    util::{expect_token, next_token},
};
use crate::compiler::parser::grant::parse_revoke;
use crate::compiler::parser::util::{expect_identifier, expect_reserved_token, expect_simple_identifier, take_if_token};
use crate::compiler::{Reserved, Token};
use crate::data::Identifier;
use std::iter::Peekable;

pub fn parse<T>(tokens: T) -> Result<Vec<Command>>
where
    T: IntoIterator<Item = Token>,
{
    let mut parsed_tokens = vec![];
    let mut token_iter = tokens.into_iter().peekable();

    while token_iter.peek().is_some() {
        parsed_tokens.push(parse_tree(&mut token_iter)?);
    }

    Ok(parsed_tokens)
}

fn parse_tree<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    match next_token(tokens)? {
        Token::Reserved(reserved) => match reserved {
            Reserved::Create => parse_create(tokens),
            Reserved::Drop => parse_drop(tokens),
            Reserved::Show => parse_show(tokens),
            Reserved::Insert => parse_insert(tokens),
            Reserved::Select => select_from::parse(tokens),
            Reserved::Update => update_table::parse(tokens),
            Reserved::Delete => delete_from::parse(tokens),
            Reserved::Alter => parse_alter(tokens),
            Reserved::Grant => grant::parse(tokens),
            Reserved::Revoke => parse_revoke(tokens),
            token => return Err(Error::InvalidToken(format!("Unexpected token: {}", token))),
        },
        token => return Err(Error::InvalidToken(format!("Unexpected token: {}", token))),
    }
}

fn parse_create<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    match next_token(tokens)? {
        Token::Reserved(Reserved::Database) => create_database::parse(tokens),
        Token::Reserved(Reserved::Role) => create_role::parse(tokens),
        Token::Reserved(Reserved::Table) => create_table::parse(tokens),
        token => Err(Error::InvalidToken(format!(
            "expected a DATABASE, ROLE, or TABLE, but found {}",
            token
        ))),
    }
}

fn parse_show<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let command = match expect_reserved_token(tokens)? {
        Reserved::Databases => Command::Show(Showable::Database { name: None }),
        Reserved::Database => {
            let db_name = expect_simple_identifier(tokens, "database name")?;
            Command::Show(Showable::Database {
                name: Some(db_name),
            })
        }
        Reserved::Tables => Command::Show(Showable::Table {
            database: None,
            table: None,
        }),
        Reserved::Table => {
            let (database_name, table_name) = match expect_identifier(tokens, "table name")? {
                Identifier::Simple(table_name) => (None, table_name),
                Identifier::Compound(db_name, table_name) => (Some(db_name), table_name),
            };
            Command::Show(Showable::Table {
                database: database_name,
                table: Some(table_name),
            })
        }
        Reserved::Roles => Command::Show(Showable::Role { name: None }),
        Reserved::Role => {
            let role_name = expect_simple_identifier(tokens, "role name")?;
            Command::Show(Showable::Role {
                name: Some(role_name),
            })
        }
        Reserved::Grants => parse_show_grants(tokens)?,
        token => {
            return Err(Error::InvalidToken(format!(
                "expected a DATABASE, ROLE, or TABLE, but found {}",
                token
            )))
        }
    };
    expect_token(tokens, &Token::Semicolon)?;
    Ok(command)
}

fn parse_show_grants<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    // SHOW GRANTS ON ROLES;

    // SHOW GRANTS ON DATABASES;
    // SHOW GRANTS ON DATABASE <dbname>;

    // SHOW GRANTS ON TABLES;
    // SHOW GRANTS ON TABLES IN DATABASE <dbname>;
    // SHOW GRANTS ON TABLE <dbname>.<tablename>;

    // SHOW GRANTS ON RECORDS;
    // SHOW GRANTS ON RECORDS IN DATABASE <dbname>;
    // SHOW GRANTS ON RECORDS IN TABLE <dbname>.<tablename>;
    unimplemented!()
    Ok(Command::ShowGrant)
}

fn parse_drop<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let command = match next_token(tokens)? {
        Token::Reserved(Reserved::Database) => Command::Drop(Droppable::Database(
            expect_simple_identifier(tokens, "database name")?,
        )),
        Token::Reserved(Reserved::Table) => {
            let (database, table) = match expect_identifier(tokens, "table name")? {
                Identifier::Simple(table) => (None, table),
                Identifier::Compound(database, table) => (Some(database), table),
            };
            Command::Drop(Droppable::Table { database, table })
        }
        Token::Reserved(Reserved::Role) => Command::Drop(Droppable::Role(
            expect_simple_identifier(tokens, "role name")?,
        )),
        token => {
            return Err(Error::InvalidToken(format!(
                "expected a DATABASE, ROLE, or TABLE, but found {}",
                token
            )))
        }
    };

    expect_token(tokens, &Token::Semicolon)?;

    Ok(command)
}

fn parse_alter<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    match expect_reserved_token(tokens)? {
        Reserved::Database => alter_database::parse(tokens),
        Reserved::Table => alter_table::parse(tokens),
        Reserved::Role => parse_alter_role(tokens),
        _ => {
            return Err(Error::InvalidToken(format!(
                "Expected {}, {}, or {}",
                Reserved::Database,
                Reserved::Table,
                Reserved::Role
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::lexer::{Literal, Reserved};
    use crate::compiler::parser::command::Creatable;
    use crate::crypto::password_hash;
    use crate::data::{DataType, Database, Field, Identifier, Role, Table};

    #[test]
    fn create_database() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Database),
            Token::Identifier(Identifier::Simple(String::from("dbname"))),
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Database(Database::create(
            String::from("dbname"),
            None,
        )));

        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_database_role() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Database),
            Token::Identifier(Identifier::Simple(String::from("dbname"))),
            Token::Reserved(Reserved::Owner),
            Token::Identifier(Identifier::Simple(String::from("role_name"))),
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Database(Database::create(
            String::from("dbname"),
            Some(String::from("role_name")),
        )));

        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_role() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Role),
            Token::Identifier(Identifier::Simple(String::from("dbrole"))),
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Role {
            role: Role::create(String::from("dbrole"), String::from("")),
        });

        let actual = parse(tokens).expect("Parsed commands");

        assert_eq!(actual, vec![expected]);
    }

    #[test]
    fn create_role_password() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Role),
            Token::Identifier(Identifier::Simple(String::from("dbrole"))),
            Token::Reserved(Reserved::Password),
            Token::Literal(Literal::from("pass")),
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Role {
            role: Role::create(String::from("dbrole"), String::from("pass")),
        });

        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_table() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Table),
            Token::Identifier(Identifier::Simple("table_name".into())),
            Token::LeftParen,
            Token::Identifier(Identifier::Simple("column_name".into())),
            Token::Reserved(Reserved::Integer),
            Token::RightParen,
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Table {
            database: None,
            table: "table_name".to_string(),
            metadata: Table::create(
                vec![Field::create("column_name".into(), DataType::Integer)],
                vec![],
            ),
        });
        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_table_compound_name() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Table),
            Token::Identifier(Identifier::Compound("db_name".into(), "table_name".into())),
            Token::LeftParen,
            Token::Identifier(Identifier::Simple("column_name".into())),
            Token::Reserved(Reserved::Integer),
            Token::RightParen,
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Table {
            database: Some("db_name".to_string()),
            table: "table_name".to_string(),
            metadata: Table::create(
                vec![Field::create("column_name".into(), DataType::Integer)],
                vec![],
            ),
        });
        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_table_mult_columns() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Table),
            Token::Identifier(Identifier::Simple("table_name".into())),
            Token::LeftParen,
            Token::Identifier(Identifier::Simple("column_name".into())),
            Token::Reserved(Reserved::Integer),
            Token::Comma,
            Token::Identifier(Identifier::Simple("colname_2".into())),
            Token::Reserved(Reserved::Char),
            Token::LeftParen,
            Token::Literal(Literal::Integer(300)),
            Token::RightParen,
            Token::RightParen,
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Table {
            database: None,
            table: "table_name".to_string(),
            metadata: Table::create(
                vec![
                    Field::create("column_name".into(), DataType::Integer),
                    Field::create("colname_2".into(), DataType::Char(300)),
                ],
                vec![],
            ),
        });
        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }

    #[test]
    fn create_primary_key() {
        let tokens = vec![
            Token::Reserved(Reserved::Create),
            Token::Reserved(Reserved::Table),
            Token::Identifier(Identifier::Simple("table_name".into())),
            Token::LeftParen,
            Token::Identifier(Identifier::Simple("column_name".into())),
            Token::Reserved(Reserved::Integer),
            Token::Comma,
            Token::Identifier(Identifier::Simple("colname_2".into())),
            Token::Reserved(Reserved::Integer),
            Token::Comma,
            Token::Reserved(Reserved::Primary),
            Token::Reserved(Reserved::Key),
            Token::LeftParen,
            Identifier::Simple("column_name".into()).into(),
            Token::Comma,
            Identifier::Simple("colname_2".into()).into(),
            Token::RightParen,
            Token::RightParen,
            Token::Semicolon,
        ];
        let expected = Command::Create(Creatable::Table {
            database: None,
            table: "table_name".to_string(),
            metadata: Table::create(
                vec![
                    Field::create("column_name".into(), DataType::Integer),
                    Field::create("colname_2".into(), DataType::Integer),
                ],
                vec![0, 1],
            ),
        });
        let actual = parse(tokens);

        assert_eq!(actual, Ok(vec![expected]));
    }
}
