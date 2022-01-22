use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{
    deserialize_field_values, ComplexExpression, DataValue, Expression, Field, Operand,
    SimpleExpression,
};
use crate::executor::algebra::check_filters;
use crate::executor::iterators::Record;
use crate::storage::{StorageReceiver, StorageRequest};

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Clone, PartialEq)]
pub struct SelectRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    target: Box<UniversalRecordIterator<TStorageRequester>>,
    expression: Expression,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for SelectRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "SelectRecordIterator {{ target: {:?}, expression: {:?} }}",
            self.target, self.expression
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    SelectRecordIterator<TStorageRequester>
{
    pub fn create(
        target: impl Into<UniversalRecordIterator<TStorageRequester>>,
        expression: Expression,
    ) -> Option<Self> {
        Some(Self {
            target: Box::new(target.into()),
            expression,
        })
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>> for SelectRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Select(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for SelectRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        let fields = self.fields().to_vec();
        let target = &mut *self.target;
        while let Some(record) = target.next() {
            let expression = &self.expression;
            if check_filters(&fields, &record, expression) {
                return Some(record);
            }
        }

        None
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for SelectRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.target.restart()
    }

    fn fields(&self) -> &[Field] {
        self.target.fields()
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
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(2)],
            ],
        );

        let select = SelectRecordIterator::create(
            first,
            Expression::SimpleExpression(SimpleExpression::EqualTo(
                Operand::Identifier("same_field".to_string()),
                Operand::DataValue(DataValue::Integer(2)),
            )),
        )
        .expect("Intersect should join");

        let result = select.collect::<Vec<_>>();

        assert_eq!(result, vec![vec![DataValue::Integer(2)]]);
    }
}
