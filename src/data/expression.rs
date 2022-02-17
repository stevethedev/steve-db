use crate::data::{DataValue, Identifier};

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Operand {
    Identifier(Identifier),
    DataValue(DataValue),
}

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Expression {
    SimpleExpression(Simple),
    ComplexExpression(Complex),
}

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Simple {
    LessThan(Operand, Operand),
    LessEqualTo(Operand, Operand),
    GreaterThan(Operand, Operand),
    GreaterEqualTo(Operand, Operand),
    EqualTo(Operand, Operand),
    NotEqualTo(Operand, Operand),
    IsNull(Operand),
}

#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum Complex {
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
    Not(Box<Expression>),
}
