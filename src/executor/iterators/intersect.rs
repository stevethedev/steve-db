use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::Field;
use crate::executor::iterators::Record;

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Clone, PartialEq)]
pub struct IntersectRecordIterator {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
}

impl std::fmt::Debug for IntersectRecordIterator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "IntersectRecordIterator {{ fields: {:?}, left: {:?}, right: {:?} }}",
            self.fields, self.left, self.right
        )
    }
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
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        for left in self.left.by_ref() {
            self.right.restart();
            for right in self.right.by_ref() {
                if left == right {
                    return Some(left);
                }
            }
        }

        None
    }
}

impl RecordIterator for IntersectRecordIterator {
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
