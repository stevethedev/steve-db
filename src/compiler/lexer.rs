use crate::data::Identifier;
use std::iter::Peekable;
use std::str::Chars;

/// Meaningful grammar tokens
#[derive(PartialEq, Debug)]
pub enum Token {
    /// *
    Asterisk,

    /// (
    LeftParen,

    /// )
    RightParen,

    /// ,
    Comma,

    /// ;
    Semicolon,

    /// =
    Equal,

    /// <
    LessThan,

    /// <=
    LessThanEqual,

    /// >
    GreaterThan,

    /// >=
    GreaterThanEqual,

    /// <>
    NotEqual,

    /// Special keywords with specific meaning
    Reserved(Reserved),

    /// Identifiers for tables, columns, etc.
    Identifier(Identifier),

    /// Values for literals
    Literal(Literal),
}

#[derive(Debug, PartialEq)]
pub enum Literal {
    String(String),
    Integer(i64),
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::String(s) => write!(f, "{}", s),
            Self::Integer(i) => write!(f, "{}", i),
        }
    }
}

impl From<Literal> for Token {
    fn from(value: Literal) -> Self {
        Self::Literal(value)
    }
}

impl From<String> for Literal {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<&str> for Literal {
    fn from(s: &str) -> Self {
        s.to_string().into()
    }
}

impl From<i64> for Literal {
    fn from(i: i64) -> Self {
        Self::Integer(i)
    }
}

impl From<Identifier> for Token {
    fn from(value: Identifier) -> Self {
        Self::Identifier(value)
    }
}

#[derive(PartialEq, Debug)]
pub enum Reserved {
    Is,
    Not,
    Null,
    Type,
    Create,
    Alter,
    Drop,
    Rename,
    To,
    Databases,
    Database,
    Owner,
    Roles,
    Role,
    Password,
    Tables,
    Table,
    Primary,
    Key,
    Add,
    Column,
    Integer,
    Char,
    Insert,
    Into,
    Values,
    Select,
    From,
    Where,
    Join,
    On,
    Inner,
    Left,
    Right,
    Outer,
    Cross,
    Update,
    Set,
    Delete,
    Show,
    And,
    Or,
    Grant,
    Revoke,
    All,
    Superuser,
    CreateDB,
    ReadDB,
    UpdateDB,
    DeleteDB,
    CreateRole,
    ReadRole,
    UpdateRole,
    DeleteRole,
    CreateTable,
    ReadTable,
    UpdateTable,
    DeleteTable,
    CreateRecord,
    ReadRecord,
    UpdateRecord,
    DeleteRecord,
}

impl From<Reserved> for Token {
    fn from(value: Reserved) -> Self {
        Self::Reserved(value)
    }
}

impl std::fmt::Display for Reserved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", AsRef::<str>::as_ref(self))
    }
}

impl TryFrom<&str> for Reserved {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "is" => Ok(Self::Is),
            "not" => Ok(Self::Not),
            "null" => Ok(Self::Null),
            "type" => Ok(Self::Type),
            "and" => Ok(Self::And),
            "or" => Ok(Self::Or),
            "create" => Ok(Self::Create),
            "alter" => Ok(Self::Alter),
            "drop" => Ok(Self::Drop),
            "rename" => Ok(Self::Rename),
            "to" => Ok(Self::To),
            "databases" => Ok(Self::Databases),
            "database" => Ok(Self::Database),
            "owner" => Ok(Self::Owner),
            "roles" => Ok(Self::Roles),
            "role" => Ok(Self::Role),
            "password" => Ok(Self::Password),
            "tables" => Ok(Self::Tables),
            "table" => Ok(Self::Table),
            "primary" => Ok(Self::Primary),
            "key" => Ok(Self::Key),
            "add" => Ok(Self::Add),
            "column" => Ok(Self::Column),
            "integer" => Ok(Self::Integer),
            "char" => Ok(Self::Char),
            "insert" => Ok(Self::Insert),
            "into" => Ok(Self::Into),
            "values" => Ok(Self::Values),
            "select" => Ok(Self::Select),
            "from" => Ok(Self::From),
            "where" => Ok(Self::Where),
            "join" => Ok(Self::Join),
            "on" => Ok(Self::On),
            "inner" => Ok(Self::Inner),
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            "outer" => Ok(Self::Outer),
            "cross" => Ok(Self::Cross),
            "update" => Ok(Self::Update),
            "set" => Ok(Self::Set),
            "delete" => Ok(Self::Delete),
            "show" => Ok(Self::Show),
            "grant" => Ok(Self::Grant),
            "revoke" => Ok(Self::Revoke),
            "all" => Ok(Self::All),
            "superuser" => Ok(Self::Superuser),
            "createdb" => Ok(Self::CreateDB),
            "readdb" => Ok(Self::ReadDB),
            "updatedb" => Ok(Self::UpdateDB),
            "deletedb" => Ok(Self::DeleteDB),
            "createrole" => Ok(Self::CreateRole),
            "readrole" => Ok(Self::ReadRole),
            "updaterole" => Ok(Self::UpdateRole),
            "deleterole" => Ok(Self::DeleteRole),
            "createtable" => Ok(Self::CreateTable),
            "readtable" => Ok(Self::ReadTable),
            "updatetable" => Ok(Self::UpdateTable),
            "deletetable" => Ok(Self::DeleteTable),
            "createrecord" => Ok(Self::CreateRecord),
            "readrecord" => Ok(Self::ReadRecord),
            "updaterecord" => Ok(Self::UpdateRecord),
            "deleterecord" => Ok(Self::DeleteRecord),
            _ => Err(()),
        }
    }
}

impl AsRef<str> for Reserved {
    fn as_ref(&self) -> &str {
        match self {
            Self::Is => "IS",
            Self::Not => "NOT",
            Self::Null => "NULL",
            Self::Type => "TYPE",
            Self::Create => "CREATE",
            Self::Alter => "ALTER",
            Self::Drop => "DROP",
            Self::Rename => "RENAME",
            Self::To => "TO",
            Self::Databases => "DATABASES",
            Self::Database => "DATABASE",
            Self::Owner => "OWNER",
            Self::Roles => "ROLES",
            Self::Role => "ROLE",
            Self::Password => "PASSWORD",
            Self::Tables => "TABLES",
            Self::Table => "TABLE",
            Self::Primary => "PRIMARY",
            Self::Key => "KEY",
            Self::Add => "ADD",
            Self::Column => "COLUMN",
            Self::Integer => "INTEGER",
            Self::Char => "CHAR",
            Self::Insert => "INSERT",
            Self::Into => "INTO",
            Self::Values => "VALUES",
            Self::Select => "SELECT",
            Self::From => "FROM",
            Self::Where => "WHERE",
            Self::Join => "JOIN",
            Self::On => "ON",
            Self::Inner => "INNER",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
            Self::Outer => "OUTER",
            Self::Cross => "CROSS",
            Self::Update => "UPDATE",
            Self::Set => "SET",
            Self::Delete => "DELETE",
            Self::Show => "SHOW",
            Self::Grant => "GRANT",
            Self::Revoke => "REVOKE",
            Self::All => "ALL",
            Self::Superuser => "SUPERUSER",
            Self::CreateDB => "CREATEDB",
            Self::ReadDB => "READDB",
            Self::UpdateDB => "UPDATEDB",
            Self::DeleteDB => "DELETEDB",
            Self::CreateRole => "CREATEROLE",
            Self::ReadRole => "READROLE",
            Self::UpdateRole => "UPDATEROLE",
            Self::DeleteRole => "DELETEROLE",
            Self::CreateTable => "CREATETABLE",
            Self::ReadTable => "READTABLE",
            Self::UpdateTable => "UPDATETABLE",
            Self::DeleteTable => "DELETETABLE",
            Self::CreateRecord => "CREATERECORD",
            Self::ReadRecord => "READRECORD",
            Self::UpdateRecord => "UPDATERECORD",
            Self::DeleteRecord => "DELETERECORD",
            Self::And => "AND",
            Self::Or => "OR",
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum Error {
    InvalidCharacter(String),
}

pub fn lex(source: &str) -> Result<Vec<Token>, Error> {
    let mut chars = source.chars().peekable();
    let mut tokens = vec![];

    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        tokens.push(lex_next_token(&mut chars)?);
    }

    Ok(tokens)
}

fn lex_next_token(chars: &mut Peekable<Chars>) -> Result<Token, Error> {
    Ok(match chars.next() {
        Some('*') => Token::Asterisk,
        Some('(') => Token::LeftParen,
        Some(')') => Token::RightParen,
        Some(',') => Token::Comma,
        Some(';') => Token::Semicolon,
        Some('=') => Token::Equal,
        Some('<') => match chars.peek() {
            Some('>') => {
                chars.next();
                Token::NotEqual
            }
            Some('=') => {
                chars.next();
                Token::LessThanEqual
            }
            _ => Token::LessThan,
        },
        Some('>') => match chars.peek() {
            Some('=') => {
                chars.next();
                Token::GreaterThanEqual
            }
            _ => Token::GreaterThan,
        },
        Some('"') => lex_string(chars)?,
        Some(c) if c == '-' || c == '+' || c.is_numeric() => lex_number(chars, c)?,
        Some(c) if c.is_alphabetic() => lex_word(chars, c)?,
        Some(c) => {
            return Err(Error::InvalidCharacter(format!(
                "Charcode {}: {}",
                c,
                String::from(c)
            )))
        }
        None => return Err(Error::InvalidCharacter(String::from("<EOF>"))),
    })
}

fn lex_string(chars: &mut Peekable<Chars>) -> Result<Token, Error> {
    let mut token = vec![];

    while let Some(char) = chars.next() {
        match char {
            '\\' => {
                token.push(chars.next().ok_or_else(|| {
                    Error::InvalidCharacter(String::from("after escaped character"))
                })?);
            }
            '"' => {
                break;
            }
            c => {
                token.push(c);
            }
        }
    }

    let s: String = token.into_iter().collect();
    Ok(Literal::from(s).into())
}

fn lex_number(chars: &mut Peekable<Chars>, first: char) -> Result<Token, Error> {
    let mut token = vec![first];

    while let Some(digit) = chars.next_if(|&d| d.is_numeric() && d != ';') {
        token.push(digit);
    }

    let s_number: String = token.into_iter().collect();
    let i_number: i64 = s_number
        .parse()
        .map_err(|_| Error::InvalidCharacter(String::from("while parsing number")))?;
    Ok(Literal::from(i_number).into())
}

fn lex_word(chars: &mut Peekable<Chars>, first: char) -> Result<Token, Error> {
    let mut token = vec![first];

    while let Some(char) = chars.next_if(|&c| c.is_alphanumeric() || c == '_' || c == '.') {
        match char {
            '.' => {
                return match lex_next_token(chars)? {
                    Token::Identifier(Identifier::Simple(simple)) => {
                        Ok(Identifier::Compound(token.into_iter().collect(), simple).into())
                    }
                    c => Err(Error::InvalidCharacter(format!("split-word: {:?}", c))),
                }
            }
            '_' => token.push(char),
            c if c.is_alphanumeric() => token.push(char),
            c => return Err(Error::InvalidCharacter(format!("word: {:?}", c))),
        }
    }

    let word: String = token.into_iter().collect();
    match Reserved::try_from(word.as_str()) {
        Ok(reserved) => Ok(reserved.into()),
        _ => Ok(Identifier::Simple(word).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_word() {
        let input = String::from("create database foo;");
        let expected = vec![
            Reserved::Create.into(),
            Reserved::Database.into(),
            Identifier::Simple("foo".into()).into(),
            Token::Semicolon,
        ];
        let actual = lex(&input);
        assert_eq!(actual, Ok(expected));
    }

    #[test]
    fn lex_tokens() {
        let input_string =
            String::from("() , = < <= > >= <> CREATE \"Hello, world! \\\" foo bar\" 12345");
        let expected = vec![
            Token::LeftParen,
            Token::RightParen,
            Token::Comma,
            Token::Equal,
            Token::LessThan,
            Token::LessThanEqual,
            Token::GreaterThan,
            Token::GreaterThanEqual,
            Token::NotEqual,
            Token::Reserved(Reserved::Create),
            Token::Literal(Literal::from("Hello, world! \" foo bar")),
            Token::Literal(Literal::from(12345)),
        ];
        let actual = lex(&input_string);
        assert_eq!(actual, Ok(expected));
    }

    #[test]
    fn lex_select() {
        let input_string =
            String::from("SELECT * FROM table_a INNER JOIN table_b ON table_a.foo = table_b.bar WHERE table_b.baz = 7;");
        let expected = vec![
            Token::Reserved(Reserved::Select),
            Token::Asterisk,
            Token::Reserved(Reserved::From),
            Token::Identifier(Identifier::Simple(String::from("table_a"))),
            Token::Reserved(Reserved::Inner),
            Token::Reserved(Reserved::Join),
            Token::Identifier(Identifier::Simple(String::from("table_b"))),
            Token::Reserved(Reserved::On),
            Token::Identifier(Identifier::Compound(
                String::from("table_a"),
                String::from("foo"),
            )),
            Token::Equal,
            Token::Identifier(Identifier::Compound(
                String::from("table_b"),
                String::from("bar"),
            )),
            Token::Reserved(Reserved::Where),
            Token::Identifier(Identifier::Compound(
                String::from("table_b"),
                String::from("baz"),
            )),
            Token::Equal,
            Token::Literal(7.into()),
            Token::Semicolon,
        ];

        assert_eq!(lex(&input_string), Ok(expected));
    }
}
