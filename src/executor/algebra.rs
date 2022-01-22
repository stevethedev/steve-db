use crate::data::{ComplexExpression, DataValue, Expression, Field, Operand, SimpleExpression};

pub fn check_filters(fields: &[Field], target: &[DataValue], expr: &Expression) -> bool {
    match expr {
        Expression::SimpleExpression(simple) => check_simple_expression(fields, &target, simple),
        Expression::ComplexExpression(complex) => {
            check_complex_expression(fields, &target, complex)
        }
    }
}

fn check_complex_expression(
    fields: &[Field],
    target: &[DataValue],
    expr: &ComplexExpression,
) -> bool {
    match expr {
        ComplexExpression::And(left, right) => {
            check_filters(fields, target, left) && check_filters(fields, target, right)
        }
        ComplexExpression::Or(left, right) => {
            check_filters(fields, target, left) || check_filters(fields, target, right)
        }
    }
}

fn check_simple_expression(
    fields: &[Field],
    target: &[DataValue],
    expr: &SimpleExpression,
) -> bool {
    match expr {
        SimpleExpression::LessThan(left, right) => {
            replace_operand(fields, target, &left) < replace_operand(fields, target, &right)
        }
        SimpleExpression::LessEqualTo(left, right) => {
            replace_operand(fields, target, &left) <= replace_operand(fields, target, &right)
        }
        SimpleExpression::GreaterThan(left, right) => {
            replace_operand(fields, target, &left) > replace_operand(fields, target, &right)
        }
        SimpleExpression::GreaterEqualTo(left, right) => {
            replace_operand(fields, target, &left) >= replace_operand(fields, target, &right)
        }
        SimpleExpression::EqualTo(left, right) => {
            replace_operand(fields, target, &left) == replace_operand(fields, target, &right)
        }
        SimpleExpression::NotEqualTo(left, right) => {
            replace_operand(fields, target, &left) != replace_operand(fields, target, &right)
        }
    }
}

fn replace_operand<'a>(
    fields: &[Field],
    target: &'a [DataValue],
    operand: &'a Operand,
) -> Option<&'a DataValue> {
    match operand {
        Operand::Identifier(ident) => {
            let index = fields.iter().enumerate().find(|f| f.1.name() == ident)?.0;
            target.get(index)
        }
        Operand::DataValue(dv) => Some(&dv),
        Operand::Null => None,
    }
}
