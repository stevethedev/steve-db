use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{Expression, PrimaryKey, QueryField, Record};
use crate::executor::algebra::check_filters;

/// The `AntijoinRecordIterator` takes all of the `left` records at the intersection
/// of `left` and `right` for which no record matches `expression`.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct AntijoinRecordIterator {
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
    expression: Expression,
}

impl AntijoinRecordIterator {
    pub fn create(
        left: impl Into<UniversalRecordIterator>,
        right: impl Into<UniversalRecordIterator>,
        expression: Expression,
    ) -> Self {
        Self {
            left: Box::new(left.into()),
            right: Box::new(right.into()),
            expression,
        }
    }
}

impl From<AntijoinRecordIterator> for UniversalRecordIterator {
    fn from(value: AntijoinRecordIterator) -> Self {
        Self::Antijoin(value)
    }
}

impl Iterator for AntijoinRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let fields = {
            let mut fields = self.left.fields().to_vec();
            fields.append(&mut self.right.fields().to_vec());
            fields
        };

        'outer: for (_, left) in self.left.by_ref() {
            self.right.restart();
            for (_, right) in self.right.by_ref() {
                let records = {
                    let mut records = left.clone();
                    records.append(&mut right.clone());
                    records
                };
                if check_filters(&fields, &records, &self.expression) {
                    continue 'outer;
                }
            }
            return Some((None, left));
        }

        None
    }
}

impl RecordIterator for AntijoinRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.left.fields()
    }

    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier, Operand, SimpleExpression};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_select_operations() {
        let left = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("left".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
                (Some(vec![2]), vec![DataValue::Integer(2)]),
            ],
        );
        let right = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("right".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![3]), vec![DataValue::Integer(0)]),
                (Some(vec![4]), vec![DataValue::Integer(2)]),
                (Some(vec![5]), vec![DataValue::Integer(3)]),
            ],
        );

        let antijoin = AntijoinRecordIterator::create(
            left,
            right,
            Expression::SimpleExpression(SimpleExpression::EqualTo(
                Operand::Identifier(Identifier::Simple("left".to_string())),
                Operand::Identifier(Identifier::Simple("right".to_string())),
            )),
        );

        let result = antijoin.collect::<Vec<_>>();

        assert_eq!(result, vec![(None, vec![DataValue::Integer(1)])]);
    }
}
