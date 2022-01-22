use super::error::{Error, Result};
use crate::compiler::lexer::{Identifier, Literal, Reserved, Token};
use crate::compiler::parser::util::{
    expect_identifier, expect_literal, expect_simple_identifier, expect_token, next_token,
    take_if_token,
};
use crate::compiler::parser::Joinable;
use crate::compiler::Command;
use crate::data::{ComplexExpression, DataValue, Expression, Operand, SimpleExpression};
use std::iter::Peekable;

pub fn parse_select<T>(tokens: &mut Peekable<T>) -> Result<Command>
where
    T: Iterator<Item = Token>,
{
    let columns = if take_if_token(tokens, Token::Asterisk) {
        None
    } else {
        let mut columns = vec![];
        loop {
            columns.push(expect_simple_identifier(tokens, "column name")?);
            if !take_if_token(tokens, Token::Comma) {
                break;
            }
        }
        Some(columns)
    };

    expect_token(tokens, Reserved::From.into())?;

    let table = expect_simple_identifier(tokens, "table name")?;

    let join = if take_if_token(tokens, Reserved::Inner.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Inner { table, on })
    } else if take_if_token(tokens, Reserved::Left.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Left { table, on })
    } else if take_if_token(tokens, Reserved::Right.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Right { table, on })
    } else if take_if_token(tokens, Reserved::Outer.into()) {
        let (table, on) = parse_joins(tokens)?;
        Some(Joinable::Outer { table, on })
    } else if take_if_token(tokens, Reserved::Cross.into()) {
        expect_token(tokens, Reserved::Join.into())?;
        let table = expect_simple_identifier(tokens, "join table")?;
        Some(Joinable::Cross { table })
    } else {
        None
    };

    let filter = if take_if_token(tokens, Reserved::Where.into()) {
        Some(parse_expression(tokens)?)
    } else {
        None
    };

    expect_token(tokens, Token::Semicolon)?;

    Ok(Command::Select {
        table,
        columns,
        join,
        filter,
    })
}

fn parse_joins<T>(tokens: &mut Peekable<T>) -> Result<(String, Expression)>
where
    T: Iterator<Item = Token>,
{
    expect_token(tokens, Reserved::Join.into())?;
    let table = expect_simple_identifier(tokens, "join table")?;
    expect_token(tokens, Reserved::On.into())?;

    Ok((table, parse_expression(tokens)?))
}

fn parse_expression<T>(tokens: &mut Peekable<T>) -> Result<Expression>
where
    T: Iterator<Item = Token>,
{
    let mut expression = None;

    if take_if_token(tokens, Token::LeftParen) {
        let mut expr = parse_expression(tokens)?;
        expect_token(tokens, Token::RightParen)?;

        if take_if_token(tokens, Reserved::And.into()) {
            let right = parse_expression(tokens)?;
            expr = Expression::ComplexExpression(ComplexExpression::And(
                Box::new(expr),
                Box::new(right),
            ));
        } else if take_if_token(tokens, Reserved::Or.into()) {
            let right = parse_expression(tokens)?;
            expr = Expression::ComplexExpression(ComplexExpression::Or(
                Box::new(expr),
                Box::new(right),
            ));
        }

        expression = Some(expr);
    } else {
        let left = match next_token(tokens)? {
            Token::Identifier(Identifier::Simple(ident)) => Operand::Identifier(ident),
            Token::Literal(Literal::String(str)) => Operand::DataValue(DataValue::String(str)),
            Token::Literal(Literal::Integer(int)) => Operand::DataValue(DataValue::Integer(int)),
            _ => {
                return Err(Error::InvalidToken(String::from(
                    "Expected an identifier or literal value",
                )))
            }
        };

        let oper = next_token(tokens)?;

        match oper {
            Token::LessThan
            | Token::GreaterThanEqual
            | Token::GreaterThan
            | Token::LessThanEqual
            | Token::Equal
            | Token::NotEqual => {}
            _ => return Err(Error::InvalidToken(String::from("Expected an operator"))),
        };

        let right = match next_token(tokens)? {
            Token::Identifier(Identifier::Simple(ident)) => Operand::Identifier(ident),
            Token::Literal(Literal::String(str)) => Operand::DataValue(DataValue::String(str)),
            Token::Literal(Literal::Integer(int)) => Operand::DataValue(DataValue::Integer(int)),
            _ => {
                return Err(Error::InvalidToken(String::from(
                    "Expected an identifier or literal value",
                )))
            }
        };

        expression = Some(Expression::SimpleExpression(match oper {
            Token::LessThan => SimpleExpression::LessThan(left, right),
            Token::GreaterThanEqual => SimpleExpression::GreaterEqualTo(left, right),
            Token::GreaterThan => SimpleExpression::GreaterThan(left, right),
            Token::LessThanEqual => SimpleExpression::LessEqualTo(left, right),
            Token::Equal => SimpleExpression::EqualTo(left, right),
            Token::NotEqual => SimpleExpression::NotEqualTo(left, right),
            _ => return Err(Error::InvalidToken(String::from("Expected an operator"))),
        }));
    }

    expression.ok_or(Error::Incomplete)
}
