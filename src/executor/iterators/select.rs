use super::RecordIterator as RecordIteratorTrait;
use super::UniversalRecordIterator;
use crate::data::{Expression, PrimaryKey, QueryField, Record};
use crate::executor::algebra::check_filters;

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct RecordIterator {
    target: Box<UniversalRecordIterator>,
    expression: Expression,
}

impl RecordIterator {
    pub fn create(target: impl Into<UniversalRecordIterator>, expression: Expression) -> Self {
        Self {
            target: Box::new(target.into()),
            expression,
        }
    }
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Select(value)
    }
}

impl Iterator for RecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let fields = self.fields().to_vec();
        let target = &mut *self.target;
        for (record_idx, record) in target {
            let expression = &self.expression;
            if check_filters(&fields, &record, expression) {
                return Some((record_idx, record));
            }
        }

        None
    }
}

impl RecordIteratorTrait for RecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.target.fields()
    }

    fn restart(&mut self) {
        self.target.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier, Operand, SimpleExpression};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_select_operations() {
        let first = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
                (Some(vec![2]), vec![DataValue::Integer(2)]),
            ],
        );

        let select = RecordIterator::create(
            first,
            Expression::SimpleExpression(SimpleExpression::EqualTo(
                Operand::Identifier(Identifier::Simple("same_field".to_string())),
                Operand::DataValue(DataValue::Integer(2)),
            )),
        );

        let result = select.collect::<Vec<_>>();

        assert_eq!(result, vec![(Some(vec![2]), vec![DataValue::Integer(2)])]);
    }
}
