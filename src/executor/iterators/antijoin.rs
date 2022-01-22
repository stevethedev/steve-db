use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{
    deserialize_field_values, ComplexExpression, DataValue, Expression, Field, Operand,
    SimpleExpression,
};
use crate::executor::algebra::check_filters;
use crate::executor::iterators::Record;
use crate::storage::{StorageReceiver, StorageRequest};

/// The `AntijoinRecordIterator` takes all of the `left` records at the intersection
/// of `left` and `right` for which no record matches `expression`.
#[derive(Clone, PartialEq)]
pub struct AntijoinRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    left: Box<UniversalRecordIterator<TStorageRequester>>,
    right: Box<UniversalRecordIterator<TStorageRequester>>,
    expression: Expression,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for AntijoinRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "AntijoinRecordIterator {{ left: {:?}, right: {:?}, expression: {:?} }}",
            self.left, self.right, self.expression
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    AntijoinRecordIterator<TStorageRequester>
{
    pub fn create(
        left: impl Into<UniversalRecordIterator<TStorageRequester>>,
        right: impl Into<UniversalRecordIterator<TStorageRequester>>,
        expression: Expression,
    ) -> Self {
        Self {
            left: Box::new(left.into()),
            right: Box::new(right.into()),
            expression,
        }
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>> for AntijoinRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Antijoin(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for AntijoinRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        let fields = {
            let mut fields = self.left.fields().to_vec();
            fields.append(&mut self.right.fields().to_vec());
            fields
        };

        'outer: while let Some(left) = self.left.next() {
            self.right.restart();
            while let Some(right) = self.right.next() {
                let records = {
                    let mut records = left.to_vec();
                    records.append(&mut right.to_vec());
                    records
                };
                if check_filters(&fields, &records, &self.expression) {
                    continue 'outer;
                }
            }
            return Some(left);
        }

        None
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for AntijoinRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
    }

    fn fields(&self) -> &[Field] {
        self.left.fields()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataType;
    use crate::executor::iterators::SimpleRecordIterator;
    use crate::serdes::Serializable;

    #[test]
    fn test_select_opreations() {
        let left = SimpleRecordIterator::create(
            vec![Field::create("left".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(2)],
            ],
        );
        let right = SimpleRecordIterator::create(
            vec![Field::create("right".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(2)],
                vec![DataValue::Integer(3)],
            ],
        );

        let antijoin = AntijoinRecordIterator::create(
            left,
            right,
            Expression::SimpleExpression(SimpleExpression::EqualTo(
                Operand::Identifier("left".to_string()),
                Operand::Identifier("right".to_string()),
            )),
        );

        let result = antijoin.collect::<Vec<_>>();

        assert_eq!(result, vec![vec![DataValue::Integer(1)]]);
    }
}
