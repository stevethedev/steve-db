use crate::data::{DataValue, Identifier};

#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Identifier(Identifier),
    DataValue(DataValue),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    SimpleExpression(Simple),
    ComplexExpression(Complex),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Simple {
    LessThan(Operand, Operand),
    LessEqualTo(Operand, Operand),
    GreaterThan(Operand, Operand),
    GreaterEqualTo(Operand, Operand),
    EqualTo(Operand, Operand),
    NotEqualTo(Operand, Operand),
    IsNull(Operand),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Complex {
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
    Not(Box<Expression>),
}
