use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::{Record, UniversalRecordIterator};
use crate::storage::{StorageReceiver, StorageRequest};
use std::fmt::Formatter;

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone, PartialEq)]
pub struct UnionRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    fields: Vec<Field>,
    first: Box<UniversalRecordIterator<TStorageRequester>>,
    last: Box<UniversalRecordIterator<TStorageRequester>>,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for UnionRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "UnionRecordIterator {{ fields: {:?}, first: {:?}, last: {:?} }}",
            self.fields, self.first, self.last
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>> for UnionRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Union(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    UnionRecordIterator<TStorageRequester>
{
    /// The specification calls for unions to only work if the fields are the same.
    /// If creation fails, then the constructor terminates and returns `None`.
    pub fn create(
        first: impl Into<UniversalRecordIterator<TStorageRequester>>,
        last: impl Into<UniversalRecordIterator<TStorageRequester>>,
    ) -> Option<Self> {
        let first = first.into();
        let last = last.into();

        if first.fields().len() != last.fields().len() {
            return None;
        }

        let fields = first
            .fields()
            .iter()
            .map(|first_field| {
                last.fields()
                    .iter()
                    .find(|&last_field| first_field == last_field)
                    .map(|val| val.clone())
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            fields,
            first: Box::new(first),
            last: Box::new(last),
        })
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for UnionRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        self.first.next().or_else(|| self.last.next())
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for UnionRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.first.restart();
        self.last.restart();
    }

    fn fields(&self) -> &[Field] {
        self.fields.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue};
    use crate::executor::iterators::SimpleRecordIterator;
    use crate::serdes::Serializable;

    #[test]
    fn test_union_operations() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(2)], vec![DataValue::Integer(3)]],
        );

        let union = UnionRecordIterator::create(first, last).expect("Union should join");

        let result = union.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(2)],
                vec![DataValue::Integer(3)],
            ]
        );
    }

    #[test]
    fn test_union_fails_if_fields_differ() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("diff_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(2)], vec![DataValue::Integer(3)]],
        );

        let union = UnionRecordIterator::create(first, last);
        assert!(union.is_none());
    }
}
