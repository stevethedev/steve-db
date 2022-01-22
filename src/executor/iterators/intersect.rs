use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::Field;
use crate::executor::iterators::Record;
use crate::storage::{StorageReceiver, StorageRequest};

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Clone, PartialEq)]
pub struct IntersectRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator<TStorageRequester>>,
    right: Box<UniversalRecordIterator<TStorageRequester>>,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for IntersectRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "IntersectRecordIterator {{ fields: {:?}, left: {:?}, right: {:?} }}",
            self.fields, self.left, self.right
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>>
    for IntersectRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Intersect(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    IntersectRecordIterator<TStorageRequester>
{
    pub fn create(
        left: impl Into<UniversalRecordIterator<TStorageRequester>>,
        right: impl Into<UniversalRecordIterator<TStorageRequester>>,
    ) -> Option<Self> {
        let left = left.into();
        let right = right.into();

        if left.fields().len() != right.fields().len() {
            return None;
        }

        let fields = left
            .fields()
            .iter()
            .map(|first_field| {
                right
                    .fields()
                    .iter()
                    .find(|&last_field| first_field == last_field)
                    .map(|val| val.clone())
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            left: Box::new(left),
            right: Box::new(right),
            fields,
        })
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for IntersectRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(left) = self.left.next() {
            self.right.restart();
            while let Some(right) = self.right.next() {
                if left == right {
                    return Some(left);
                }
            }
        }

        None
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for IntersectRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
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
    fn test_intersect_operations() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(2)],
            ],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(3)],
                vec![DataValue::Integer(2)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(9)],
            ],
        );

        let intersect =
            IntersectRecordIterator::create(first, last).expect("Intersect should join");

        let result = intersect.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![vec![DataValue::Integer(1)], vec![DataValue::Integer(2)]]
        );
    }
}
