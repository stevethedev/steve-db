use crate::data::Identifier;
use std::iter::Peekable;
use std::str::Chars;

/// Meaningful grammar tokens
#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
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

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Asterisk => write!(f, "*"),
            Token::LeftParen => write!(f, "("),
            Token::RightParen => write!(f, ")"),
            Token::Comma => write!(f, ","),
            Token::Semicolon => write!(f, ";"),
            Token::Equal => write!(f, "="),
            Token::LessThan => write!(f, "<"),
            Token::LessThanEqual => write!(f, "<="),
            Token::GreaterThan => write!(f, ">"),
            Token::GreaterThanEqual => write!(f, ">="),
            Token::NotEqual => write!(f, "<>"),
            Token::Reserved(reserved) => write!(f, "{}", reserved),
            Token::Identifier(ident) => write!(f, "{}", ident),
            Token::Literal(literal) => write!(f, "{}", literal),
        }
    }
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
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

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Reserved {
    Add,
    All,
    Alter,
    And,
    Char,
    Column,
    Create,
    CreateDB,
    CreateRecord,
    CreateRole,
    CreateTable,
    Cross,
    Database,
    Databases,
    Delete,
    DeleteDB,
    DeleteRecord,
    DeleteRole,
    DeleteTable,
    Difference,
    Drop,
    From,
    Grant,
    Grants,
    GrantDB,
    GrantRecord,
    GrantRole,
    GrantTable,
    In,
    Inner,
    Insert,
    Integer,
    Intersect,
    Into,
    Is,
    Join,
    Key,
    Left,
    Not,
    Null,
    On,
    Or,
    Outer,
    Owner,
    Password,
    Primary,
    ReadDB,
    ReadRecord,
    ReadRole,
    ReadTable,
    Records,
    Rename,
    Revoke,
    Right,
    Role,
    Roles,
    Select,
    Set,
    Show,
    Superuser,
    Table,
    Tables,
    To,
    Type,
    Union,
    Update,
    UpdateDB,
    UpdateRecord,
    UpdateRole,
    UpdateTable,
    Values,
    Where,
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
            "add" => Ok(Self::Add),
            "all" => Ok(Self::All),
            "alter" => Ok(Self::Alter),
            "and" => Ok(Self::And),
            "char" => Ok(Self::Char),
            "column" => Ok(Self::Column),
            "create" => Ok(Self::Create),
            "createdb" => Ok(Self::CreateDB),
            "createrecord" => Ok(Self::CreateRecord),
            "createrole" => Ok(Self::CreateRole),
            "createtable" => Ok(Self::CreateTable),
            "cross" => Ok(Self::Cross),
            "database" => Ok(Self::Database),
            "databases" => Ok(Self::Databases),
            "delete" => Ok(Self::Delete),
            "deletedb" => Ok(Self::DeleteDB),
            "deleterecord" => Ok(Self::DeleteRecord),
            "deleterole" => Ok(Self::DeleteRole),
            "deletetable" => Ok(Self::DeleteTable),
            "difference" => Ok(Self::Difference),
            "drop" => Ok(Self::Drop),
            "from" => Ok(Self::From),
            "grant" => Ok(Self::Grant),
            "grants" => Ok(Self::Grants),
            "grantdb" => Ok(Self::GrantDB),
            "grantrecord" => Ok(Self::GrantRecord),
            "grantrole" => Ok(Self::GrantRole),
            "granttable" => Ok(Self::GrantTable),
            "in" => Ok(Self::In),
            "inner" => Ok(Self::Inner),
            "insert" => Ok(Self::Insert),
            "integer" => Ok(Self::Integer),
            "intersect" => Ok(Self::Intersect),
            "into" => Ok(Self::Into),
            "is" => Ok(Self::Is),
            "join" => Ok(Self::Join),
            "key" => Ok(Self::Key),
            "left" => Ok(Self::Left),
            "not" => Ok(Self::Not),
            "null" => Ok(Self::Null),
            "on" => Ok(Self::On),
            "or" => Ok(Self::Or),
            "outer" => Ok(Self::Outer),
            "owner" => Ok(Self::Owner),
            "password" => Ok(Self::Password),
            "primary" => Ok(Self::Primary),
            "readdb" => Ok(Self::ReadDB),
            "readrecord" => Ok(Self::ReadRecord),
            "readrole" => Ok(Self::ReadRole),
            "readtable" => Ok(Self::ReadTable),
            "records" => Ok(Self::Records),
            "rename" => Ok(Self::Rename),
            "revoke" => Ok(Self::Revoke),
            "right" => Ok(Self::Right),
            "role" => Ok(Self::Role),
            "roles" => Ok(Self::Roles),
            "select" => Ok(Self::Select),
            "set" => Ok(Self::Set),
            "show" => Ok(Self::Show),
            "superuser" => Ok(Self::Superuser),
            "table" => Ok(Self::Table),
            "tables" => Ok(Self::Tables),
            "to" => Ok(Self::To),
            "type" => Ok(Self::Type),
            "union" => Ok(Self::Union),
            "update" => Ok(Self::Update),
            "updatedb" => Ok(Self::UpdateDB),
            "updaterecord" => Ok(Self::UpdateRecord),
            "updaterole" => Ok(Self::UpdateRole),
            "updatetable" => Ok(Self::UpdateTable),
            "values" => Ok(Self::Values),
            "where" => Ok(Self::Where),
            _ => Err(()),
        }
    }
}

impl AsRef<str> for Reserved {
    fn as_ref(&self) -> &str {
        match self {
            Self::Add => "ADD",
            Self::All => "ALL",
            Self::Alter => "ALTER",
            Self::And => "AND",
            Self::Char => "CHAR",
            Self::Column => "COLUMN",
            Self::Create => "CREATE",
            Self::CreateDB => "CREATEDB",
            Self::CreateRecord => "CREATERECORD",
            Self::CreateRole => "CREATEROLE",
            Self::CreateTable => "CREATETABLE",
            Self::Cross => "CROSS",
            Self::Database => "DATABASE",
            Self::Databases => "DATABASES",
            Self::Delete => "DELETE",
            Self::DeleteDB => "DELETEDB",
            Self::DeleteRecord => "DELETERECORD",
            Self::DeleteRole => "DELETEROLE",
            Self::DeleteTable => "DELETETABLE",
            Self::Difference => "DIFFERENCE",
            Self::Drop => "DROP",
            Self::From => "FROM",
            Self::Grant => "GRANT",
            Self::Grants => "GRANTS",
            Self::GrantDB => "GRANTDB",
            Self::GrantRecord => "GRANTRECORD",
            Self::GrantRole => "GRANTROLE",
            Self::GrantTable => "GRANTTABLE",
            Self::In => "IN",
            Self::Inner => "INNER",
            Self::Insert => "INSERT",
            Self::Integer => "INTEGER",
            Self::Intersect => "INTERSECT",
            Self::Into => "INTO",
            Self::Is => "IS",
            Self::Join => "JOIN",
            Self::Key => "KEY",
            Self::Left => "LEFT",
            Self::Not => "NOT",
            Self::Null => "NULL",
            Self::On => "ON",
            Self::Or => "OR",
            Self::Outer => "OUTER",
            Self::Owner => "OWNER",
            Self::Password => "PASSWORD",
            Self::Primary => "PRIMARY",
            Self::ReadDB => "READDB",
            Self::ReadRecord => "READRECORD",
            Self::ReadRole => "READROLE",
            Self::ReadTable => "READTABLE",
            Self::Records => "RECORDS",
            Self::Rename => "RENAME",
            Self::Revoke => "REVOKE",
            Self::Right => "RIGHT",
            Self::Role => "ROLE",
            Self::Roles => "ROLES",
            Self::Select => "SELECT",
            Self::Set => "SET",
            Self::Show => "SHOW",
            Self::Superuser => "SUPERUSER",
            Self::Table => "TABLE",
            Self::Tables => "TABLES",
            Self::To => "TO",
            Self::Type => "TYPE",
            Self::Union => "UNION",
            Self::Update => "UPDATE",
            Self::UpdateDB => "UPDATEDB",
            Self::UpdateRecord => "UPDATERECORD",
            Self::UpdateRole => "UPDATEROLE",
            Self::UpdateTable => "UPDATETABLE",
            Self::Values => "VALUES",
            Self::Where => "WHERE",
        }
    }
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Error {
    InvalidCharacter(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCharacter(string) => write!(f, "Invalid character found - {}", string),
        }
    }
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
        Some('\'') => lex_string(chars)?,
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
            '\'' => {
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
                    Token::Identifier(Identifier::Simple(simple)) => Ok(Identifier::Compound(
                        token.into_iter().collect::<String>().to_lowercase(),
                        simple.to_lowercase(),
                    )
                    .into()),
                    c => Err(Error::InvalidCharacter(format!("split-word: {}", c))),
                }
            }
            '_' => token.push(char),
            c if c.is_alphanumeric() => token.push(char),
            c => return Err(Error::InvalidCharacter(format!("word: {}", c))),
        }
    }

    let word: String = token.into_iter().collect();
    match Reserved::try_from(word.as_str()) {
        Ok(reserved) => Ok(reserved.into()),
        _ => Ok(Identifier::Simple(word.to_lowercase()).into()),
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
            String::from("() , = < <= > >= <> CREATE 'Hello, world! \\' foo bar' 12345");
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
            Token::Literal(Literal::from("Hello, world! ' foo bar")),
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
