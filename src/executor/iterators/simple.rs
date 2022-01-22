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
pub struct SimpleRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    cursor: usize,
    fields: Vec<Field>,
    records: Vec<Record>,
    _marker: std::marker::PhantomData<TStorageRequester>,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for SimpleRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "SimpleRecordIterator {{ cursor: {:?}, fields: {:?}, records: {:?} }}",
            self.cursor, self.fields, self.records
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>> for SimpleRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Simple(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    SimpleRecordIterator<TStorageRequester>
{
    pub fn create(fields: Vec<Field>, records: Vec<Record>) -> Self {
        Self {
            cursor: 0,
            fields,
            records,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for SimpleRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        self.records.get(self.cursor).map(|value| {
            self.cursor += 1;
            value.to_vec()
        })
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for SimpleRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.cursor = 0;
    }

    fn fields(&self) -> &[Field] {
        self.fields.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue};
    use crate::serdes::Serializable;

    #[test]
    fn test_iteration() {
        let simple = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]],
        );
        let result = simple.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]]
        );
    }
}
