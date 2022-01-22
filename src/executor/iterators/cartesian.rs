use super::{Record, RecordIterator, UniversalRecordIterator};
use crate::data::{DataValue, Field};
use crate::storage::{StorageReceiver, StorageRequest};
use std::fmt::Formatter;

/// Converts two `RecordIterators` into a single iterator, which performs the
/// Cartesian Product (Cross-Join) on two iterators.
#[derive(Clone, PartialEq)]
pub struct CartesianRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator<TStorageRequester>>,
    right: Box<UniversalRecordIterator<TStorageRequester>>,
    cur_lhs: Option<Record>,
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for CartesianRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "CartesianRecordIterator {{ fields: {:?}, left: {:?}, right: {:?}, cur_lhs: {:?} }}",
            self.fields, self.left, self.right, self.cur_lhs
        )
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    Into<UniversalRecordIterator<TStorageRequester>>
    for CartesianRecordIterator<TStorageRequester>
{
    fn into(self) -> UniversalRecordIterator<TStorageRequester> {
        UniversalRecordIterator::Cartesian(self)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver>
    CartesianRecordIterator<TStorageRequester>
{
    pub fn create(
        left: impl Into<UniversalRecordIterator<TStorageRequester>>,
        right: impl Into<UniversalRecordIterator<TStorageRequester>>,
    ) -> Self {
        let mut left = left.into();
        let right = right.into();

        let mut fields = left.fields().to_vec();
        fields.append(&mut right.fields().to_vec());
        let cur_lhs = left.next();

        Self {
            fields,
            left: Box::new(left),
            right: Box::new(right),
            cur_lhs,
        }
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for CartesianRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        let rhs = match self.right.next() {
            Some(value) => Some(value),
            None => {
                self.cur_lhs = self.left.next();
                self.right.restart();
                self.right.next()
            }
        }?;

        let mut lhs = self.cur_lhs.clone()?;

        lhs.extend(rhs);

        Some(lhs)
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for CartesianRecordIterator<TStorageRequester>
{
    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
        self.cur_lhs = self.left.next();
    }

    fn fields(&self) -> &[Field] {
        self.fields.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataType;
    use crate::executor::iterators::SimpleRecordIterator;
    use crate::serdes::Serializable;

    #[test]
    fn test_cartesian_products() {
        let left = SimpleRecordIterator::create(
            vec![Field::create("left_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]],
        );
        let right = SimpleRecordIterator::create(
            vec![Field::create("right_field".to_string(), DataType::Integer)],
            vec![vec![DataValue::Integer(5)], vec![DataValue::Integer(6)]],
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                Field::create("left_field".to_string(), DataType::Integer),
                Field::create("right_field".to_string(), DataType::Integer)
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                vec![DataValue::Integer(0i64), DataValue::Integer(5i64)],
                vec![DataValue::Integer(0i64), DataValue::Integer(6i64)],
                vec![DataValue::Integer(1i64), DataValue::Integer(5i64)],
                vec![DataValue::Integer(1i64), DataValue::Integer(6i64)],
            ]
        );
    }

    #[test]
    fn test_combining_cartesian_products() {
        let left = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![Field::create("llf".to_string(), DataType::Integer)],
                vec![vec![DataValue::Integer(0)], vec![DataValue::Integer(1)]],
            ),
            SimpleRecordIterator::create(
                vec![Field::create("lrf".to_string(), DataType::Integer)],
                vec![vec![DataValue::Integer(2)], vec![DataValue::Integer(3)]],
            ),
        );
        let right = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![Field::create("rlf".to_string(), DataType::Integer)],
                vec![vec![DataValue::Integer(4)], vec![DataValue::Integer(5)]],
            ),
            SimpleRecordIterator::create(
                vec![Field::create("rrf".to_string(), DataType::Integer)],
                vec![vec![DataValue::Integer(6)], vec![DataValue::Integer(7)]],
            ),
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                Field::create("llf".to_string(), DataType::Integer),
                Field::create("lrf".to_string(), DataType::Integer),
                Field::create("rlf".to_string(), DataType::Integer),
                Field::create("rrf".to_string(), DataType::Integer),
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(2),
                    DataValue::Integer(4),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(2),
                    DataValue::Integer(4),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(2),
                    DataValue::Integer(5),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(2),
                    DataValue::Integer(5),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(3),
                    DataValue::Integer(4),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(3),
                    DataValue::Integer(4),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(3),
                    DataValue::Integer(5),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(0),
                    DataValue::Integer(3),
                    DataValue::Integer(5),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(2),
                    DataValue::Integer(4),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(2),
                    DataValue::Integer(4),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(2),
                    DataValue::Integer(5),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(2),
                    DataValue::Integer(5),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(3),
                    DataValue::Integer(4),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(3),
                    DataValue::Integer(4),
                    DataValue::Integer(7)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(3),
                    DataValue::Integer(5),
                    DataValue::Integer(6)
                ],
                vec![
                    DataValue::Integer(1),
                    DataValue::Integer(3),
                    DataValue::Integer(5),
                    DataValue::Integer(7)
                ],
            ]
        );
    }
}
