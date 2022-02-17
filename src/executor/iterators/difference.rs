use super::RecordIterator as RecordIteratorTrait;
use crate::data::{PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;

/// The `RecordIterator` combines two so that only the records
/// that appear in one or the other is returned.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct RecordIterator {
    fields: Vec<QueryField>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Difference(value)
    }
}

impl RecordIterator {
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
                    .find(|&last_field| {
                        first_field.identifier().simple_eq(last_field.identifier())
                            && (first_field.data_type() == last_field.data_type())
                    })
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

fn find_next(
    needle: &mut UniversalRecordIterator,
    haystack: &mut UniversalRecordIterator,
) -> Option<(Option<PrimaryKey>, Record)> {
    'outer: for (_, needle_value) in needle {
        haystack.restart();
        for (_, haystack_value) in haystack.by_ref() {
            if needle_value == haystack_value {
                continue 'outer;
            }
        }
        return Some((None, needle_value));
    }

    None
}

impl Iterator for RecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        find_next(&mut self.left, &mut self.right)
    }
}

impl RecordIteratorTrait for RecordIterator {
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
    fn test_difference_operations() {
        let left = SimpleRecordIterator::create(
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
        let right = SimpleRecordIterator::create(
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

        let lr_intersect =
            RecordIterator::create(left.clone(), right.clone()).expect("Intersect should join");
        let rl_intersect = RecordIterator::create(right, left).expect("Intersect should join");

        assert_eq!(
            lr_intersect.collect::<Vec<_>>(),
            vec![(None, vec![DataValue::Integer(0)]),]
        );

        assert_eq!(
            rl_intersect.collect::<Vec<_>>(),
            vec![
                (None, vec![DataValue::Integer(3)]),
                (None, vec![DataValue::Integer(9)]),
            ]
        );
    }
}
