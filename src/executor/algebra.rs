use crate::data::{
    ComplexExpression, DataValue, Expression, Operand, QueryField, SimpleExpression,
};

pub fn check_filters(fields: &[QueryField], target: &[DataValue], expr: &Expression) -> bool {
    match expr {
        Expression::SimpleExpression(simple) => check_simple_expression(fields, target, simple),
        Expression::ComplexExpression(complex) => check_complex_expression(fields, target, complex),
    }
}

fn check_complex_expression(
    fields: &[QueryField],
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
        ComplexExpression::Not(expr) => !check_filters(fields, target, expr),
    }
}

fn check_simple_expression(
    fields: &[QueryField],
    target: &[DataValue],
    expr: &SimpleExpression,
) -> bool {
    match expr {
        SimpleExpression::LessThan(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left < right
        }
        SimpleExpression::LessEqualTo(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left <= right
        }
        SimpleExpression::GreaterThan(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left > right
        }
        SimpleExpression::GreaterEqualTo(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left >= right
        }
        SimpleExpression::EqualTo(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left == right
        }
        SimpleExpression::NotEqualTo(left, right) => {
            let left = replace_operand(fields, target, left);
            let right = replace_operand(fields, target, right);
            !left.is_null() && !right.is_null() && left != right
        }
        SimpleExpression::IsNull(operand) => replace_operand(fields, target, operand).is_null(),
    }
}

fn replace_operand<'a>(
    fields: &[QueryField],
    target: &'a [DataValue],
    operand: &'a Operand,
) -> &'a DataValue {
    match operand {
        // TODO: In comparisons, null columns should throw an error.
        Operand::Identifier(ident) => fields
            .iter()
            .enumerate()
            .find(|f| f.1.identifier() == ident)
            .and_then(|(index, _)| target.get(index))
            .unwrap_or(&DataValue::Null),
        Operand::DataValue(dv) => dv,
    }
}
