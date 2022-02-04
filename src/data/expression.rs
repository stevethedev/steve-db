use crate::data::{DataValue, Identifier};

#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Identifier(Identifier),
    DataValue(DataValue),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    SimpleExpression(SimpleExpression),
    ComplexExpression(ComplexExpression),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimpleExpression {
    LessThan(Operand, Operand),
    LessEqualTo(Operand, Operand),
    GreaterThan(Operand, Operand),
    GreaterEqualTo(Operand, Operand),
    EqualTo(Operand, Operand),
    NotEqualTo(Operand, Operand),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComplexExpression {
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
}
