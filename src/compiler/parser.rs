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

    /// Generally, these are instructions.
    Word(String),

    /// Compound word expressions.
    CompoundWord(String, String),

    /// Quoted string value.
    String(String),

    /// An integer value.
    Integer(String),
}

#[derive(PartialEq, Debug)]
pub enum Error {
    InvalidCharacter,
}

fn parse(source: String) -> Result<Vec<Token>, Error> {
    let mut chars = source.chars().peekable();
    let mut tokens = vec![];

    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        tokens.push(parse_next_token(&mut chars)?);
    }

    Ok(tokens)
}

fn parse_next_token(chars: &mut Peekable<Chars>) -> Result<Token, Error> {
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
        Some('"') => parse_string(chars)?,
        Some(c) if c == '-' || c == '+' || c.is_numeric() => parse_number(chars, c)?,
        Some(c) if c.is_alphabetic() => parse_word(chars, c)?,
        _ => return Err(Error::InvalidCharacter),
    })
}

fn parse_string(chars: &mut Peekable<Chars>) -> Result<Token, Error> {
    let mut token = vec![];

    while let Some(char) = chars.next() {
        match char {
            '\\' => token.push(chars.next().ok_or(Error::InvalidCharacter)?),
            '"' => {
                break;
            }
            c => token.push(c),
        }
    }

    Ok(Token::String(token.into_iter().collect()))
}

fn parse_number(chars: &mut Peekable<Chars>, first: char) -> Result<Token, Error> {
    let mut token = vec![first];

    while let Some(digit) = chars.next() {
        match digit {
            c if c.is_whitespace() => break,
            c if c.is_numeric() => token.push(c),
            ';' => {
                chars.next_back();
                break;
            }
            _ => return Err(Error::InvalidCharacter),
        }
    }

    Ok(Token::Integer(token.into_iter().collect()))
}

fn parse_word(chars: &mut Peekable<Chars>, first: char) -> Result<Token, Error> {
    let mut token = vec![first];

    while let Some(digit) = chars.next() {
        match digit {
            c if c.is_whitespace() => break,
            '.' => {
                if let Token::Word(word) = parse_next_token(chars)? {
                    return Ok(Token::CompoundWord(token.into_iter().collect(), word));
                }
                return Err(Error::InvalidCharacter);
            }
            '_' => token.push(digit),
            c if c.is_alphanumeric() => token.push(digit),
            _ => return Err(Error::InvalidCharacter),
        }
    }

    Ok(Token::Word(token.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tokens() {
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
            Token::Word(String::from("CREATE")),
            Token::String(String::from("Hello, world! \" foo bar")),
            Token::Integer(String::from("12345")),
        ];
        let actual = parse(input_string);
        assert_eq!(actual, Ok(expected));
    }

    #[test]
    fn parse_select() {
        let input_string =
            String::from("SELECT * FROM table_a INNER JOIN table_b ON table_a.foo = table_b.bar WHERE table_b.baz = 7;");
        let expected = vec![
            Token::Word(String::from("SELECT")),
            Token::Asterisk,
            Token::Word(String::from("FROM")),
            Token::Word(String::from("table_a")),
            Token::Word(String::from("INNER")),
            Token::Word(String::from("JOIN")),
            Token::Word(String::from("table_b")),
            Token::Word(String::from("ON")),
            Token::CompoundWord(String::from("table_a"), String::from("foo")),
            Token::Equal,
            Token::CompoundWord(String::from("table_b"), String::from("bar")),
            Token::Word(String::from("WHERE")),
            Token::CompoundWord(String::from("table_b"), String::from("baz")),
            Token::Equal,
            Token::Integer(String::from("7")),
        ];

        assert_eq!(parse(input_string), Ok(expected));
    }
}
