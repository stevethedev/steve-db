use super::RecordIterator as RecordIteratorTrait;
use crate::data::{PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;

/// The `RecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct RecordIterator {
    fields: Vec<QueryField>,
    first: Box<UniversalRecordIterator>,
    last: Box<UniversalRecordIterator>,
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Union(value)
    }
}

impl RecordIterator {
    /// The specification calls for unions to only work if the fields are the same.
    /// If creation fails, then the constructor terminates and returns `None`.
    pub fn create(
        first: impl Into<UniversalRecordIterator>,
        last: impl Into<UniversalRecordIterator>,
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
                let last_fields = last.fields();
                last_fields
                    .iter()
                    .find(|&last_field| {
                        // Find an exact match
                        first_field.identifier() == last_field.identifier()
                            && (first_field.data_type() == last_field.data_type())
                    })
                    .or_else(|| {
                        // Or else find a close-enough match
                        last_fields.iter().find(|&last_field| {
                            first_field.identifier().simple_eq(last_field.identifier())
                                && (first_field.data_type() == last_field.data_type())
                        })
                    })
                    .cloned()
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            fields,
            first: Box::new(first),
            last: Box::new(last),
        })
    }
}

impl Iterator for RecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        self.first
            .next()
            .or_else(|| self.last.next())
            .map(|(_, record)| (None, record))
    }
}

impl RecordIteratorTrait for RecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.first.restart();
        self.last.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_union_operations() {
        let first = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
            ],
        );
        let last = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![2]), vec![DataValue::Integer(2)]),
                (Some(vec![3]), vec![DataValue::Integer(3)]),
            ],
        );

        let union = RecordIterator::create(first, last).expect("Union should join");

        let result = union.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (None, vec![DataValue::Integer(0)]),
                (None, vec![DataValue::Integer(1)]),
                (None, vec![DataValue::Integer(2)]),
                (None, vec![DataValue::Integer(3)]),
            ]
        );
    }

    #[test]
    fn test_union_fails_if_fields_differ() {
        let first = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
            ],
        );
        let last = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("diff_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![3]), vec![DataValue::Integer(2)]),
                (Some(vec![4]), vec![DataValue::Integer(3)]),
            ],
        );

        let union = RecordIterator::create(first, last);
        assert!(union.is_none());
    }
}
