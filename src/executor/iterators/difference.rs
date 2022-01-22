use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::{Record, UniversalRecordIterator};
use crate::storage::{StorageReceiver, StorageRequest};

/// The `DifferenceRecordIterator` combines two so that only the records
/// that appear in one or the other is returned.
#[derive(Clone, PartialEq)]
pub struct DifferenceRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator<TStorageRequester>>,
    right: Box<UniversalRecordIterator<TStorageRequester>>,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for DifferenceRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "DifferenceRecordIterator {{ fields: {:?}, left: {:?}, right: {:?} }}",
            self.fields, self.left, self.right
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>>
    for DifferenceRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Difference(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    DifferenceRecordIterator<TStorageRequester>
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

fn find_next<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>(
    needle: &mut UniversalRecordIterator<TStorageRequester>,
    haystack: &mut UniversalRecordIterator<TStorageRequester>,
) -> Option<Record> {
    'outer: while let Some(needle_value) = needle.next() {
        haystack.restart();
        while let Some(haystack_value) = haystack.next() {
            if needle_value == haystack_value {
                continue 'outer;
            }
        }
        return Some(needle_value);
    }

    None
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for DifferenceRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        find_next(&mut self.left, &mut self.right)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for DifferenceRecordIterator<TStorageRequester>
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
    fn test_difference_operations() {
        let left = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(0)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(2)],
            ],
        );
        let right = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                vec![DataValue::Integer(3)],
                vec![DataValue::Integer(2)],
                vec![DataValue::Integer(1)],
                vec![DataValue::Integer(9)],
            ],
        );

        let lr_intersect = DifferenceRecordIterator::create(left.clone(), right.clone())
            .expect("Intersect should join");
        let rl_intersect = DifferenceRecordIterator::create(right.clone(), left.clone())
            .expect("Intersect should join");

        assert_eq!(
            lr_intersect.collect::<Vec<_>>(),
            vec![vec![DataValue::Integer(0)],]
        );

        assert_eq!(
            rl_intersect.collect::<Vec<_>>(),
            vec![vec![DataValue::Integer(3)], vec![DataValue::Integer(9)],]
        )
    }
}
