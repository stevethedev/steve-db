use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{PrimaryKey, QueryField, Record};

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct IntersectRecordIterator {
    fields: Vec<QueryField>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
}

impl From<IntersectRecordIterator> for UniversalRecordIterator {
    fn from(value: IntersectRecordIterator) -> Self {
        Self::Intersect(value)
    }
}

impl IntersectRecordIterator {
    pub fn create(
        left: impl Into<UniversalRecordIterator>,
        right: impl Into<UniversalRecordIterator>,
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
                    .cloned()
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            left: Box::new(left),
            right: Box::new(right),
            fields,
        })
    }
}

impl Iterator for IntersectRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        for (_, left) in self.left.by_ref() {
            self.right.restart();
            for (_, right) in self.right.by_ref() {
                if left == right {
                    return Some((None, left));
                }
            }
        }

        None
    }
}

impl RecordIterator for IntersectRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_intersect_operations() {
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
        let last = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![3]), vec![DataValue::Integer(3)]),
                (Some(vec![4]), vec![DataValue::Integer(2)]),
                (Some(vec![5]), vec![DataValue::Integer(1)]),
                (Some(vec![6]), vec![DataValue::Integer(9)]),
            ],
        );

        let intersect =
            IntersectRecordIterator::create(first, last).expect("Intersect should join");

        let result = intersect.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (None, vec![DataValue::Integer(1)]),
                (None, vec![DataValue::Integer(2)])
            ]
        );
    }
}
