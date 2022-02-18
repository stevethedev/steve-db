use super::error::{Error, Result};
use crate::compiler::lexer::{Literal, Reserved, Token};
use crate::compiler::parser::util::{expect_token, next_token, take_if_token};
use crate::data::{ComplexExpression, DataValue, Expression, Operand, SimpleExpression};
use std::iter::Peekable;

pub fn parse_expression<T>(tokens: &mut Peekable<T>) -> Result<Expression>
where
    T: Iterator<Item = Token>,
{
    let expression = if take_if_token(tokens, &Token::LeftParen) {
        // Handle parenthesized conditions.
        let mut expr = parse_expression(tokens)?;
        expect_token(tokens, &Token::RightParen)?;

        if take_if_token(tokens, &Reserved::And.into()) {
            let right = parse_expression(tokens)?;
            expr = Expression::ComplexExpression(ComplexExpression::And(
                Box::new(expr),
                Box::new(right),
            ));
        } else if take_if_token(tokens, &Reserved::Or.into()) {
            let right = parse_expression(tokens)?;
            expr = Expression::ComplexExpression(ComplexExpression::Or(
                Box::new(expr),
                Box::new(right),
            ));
        } else {
            // There's no AND or OR, so continue on our way.
        }

        Some(expr)
    } else if take_if_token(tokens, &Reserved::Not.into()) {
        // Handle the "NOT" keyword.
        let expr = parse_expression(tokens)?;
        Some(Expression::ComplexExpression(ComplexExpression::Not(
            Box::new(expr),
        )))
    } else {
        // Handle everything else.
        let left = match next_token(tokens)? {
            Token::Identifier(ident) => Operand::Identifier(ident),
            Token::Literal(Literal::String(str)) => Operand::DataValue(DataValue::String(str)),
            Token::Literal(Literal::Integer(int)) => Operand::DataValue(DataValue::Integer(int)),
            _ => {
                return Err(Error::InvalidToken(String::from(
                    "Expected an identifier or literal value",
                )))
            }
        };

        let operation = next_token(tokens)?;

        if operation == Token::Reserved(Reserved::Is) {
            let is_not = take_if_token(tokens, &Reserved::Not.into());
            expect_token(tokens, &Reserved::Null.into())?;

            let expr = Expression::SimpleExpression(SimpleExpression::IsNull(left));

            Some(if is_not {
                Expression::ComplexExpression(ComplexExpression::Not(Box::new(expr)))
            } else {
                expr
            })
        } else {
            match operation {
                Token::LessThan
                | Token::GreaterThanEqual
                | Token::GreaterThan
                | Token::LessThanEqual
                | Token::Equal
                | Token::NotEqual => {}
                _ => return Err(Error::InvalidToken(String::from("Expected an operator"))),
            };

            let right = match next_token(tokens)? {
                Token::Identifier(ident) => Operand::Identifier(ident),
                Token::Literal(Literal::String(str)) => Operand::DataValue(DataValue::String(str)),
                Token::Literal(Literal::Integer(int)) => {
                    Operand::DataValue(DataValue::Integer(int))
                }
                _ => {
                    return Err(Error::InvalidToken(String::from(
                        "Expected an identifier or literal value",
                    )))
                }
            };

            Some(Expression::SimpleExpression(match operation {
                Token::LessThan => SimpleExpression::LessThan(left, right),
                Token::GreaterThanEqual => SimpleExpression::GreaterEqualTo(left, right),
                Token::GreaterThan => SimpleExpression::GreaterThan(left, right),
                Token::LessThanEqual => SimpleExpression::LessEqualTo(left, right),
                Token::Equal => SimpleExpression::EqualTo(left, right),
                Token::NotEqual => SimpleExpression::NotEqualTo(left, right),
                _ => return Err(Error::InvalidToken(String::from("Expected an operator"))),
            }))
        }
    };

    expression.ok_or(Error::Incomplete)
}
