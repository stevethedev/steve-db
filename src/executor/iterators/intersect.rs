use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::Field;

/// The `IntersectRecordIterator` combines two so that only the records
/// that appear in both iterators are returned.
#[derive(Debug, PartialEq)]
pub struct IntersectRecordIterator {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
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

impl Iterator for IntersectRecordIterator {
    type Item = Vec<u8>;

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
    use crate::data::DataType;
    use crate::executor::iterators::SimpleRecordIterator;
    use crate::serdes::Serializable;

    #[test]
    fn test_intersect_operations() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize(), 2i64.serialize()],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                3i64.serialize(),
                2i64.serialize(),
                1i64.serialize(),
                9i64.serialize(),
            ],
        );

        let intersect =
            IntersectRecordIterator::create(first, last).expect("Intersect should join");

        let result = intersect.collect::<Vec<_>>();

        assert_eq!(result, vec![1i64.serialize(), 2i64.serialize()]);
    }
}
