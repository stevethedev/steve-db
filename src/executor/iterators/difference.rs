use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::UniversalRecordIterator;

/// The `DifferenceRecordIterator` combines two so that only the records
/// that appear in one or the other is returned.
#[derive(Debug, PartialEq)]
pub struct DifferenceRecordIterator {
    fields: Vec<Field>,
    is_on_right: bool,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
}

impl Into<UniversalRecordIterator> for DifferenceRecordIterator {
    fn into(self) -> UniversalRecordIterator {
        UniversalRecordIterator::Difference(self)
    }
}

impl DifferenceRecordIterator {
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
            is_on_right: false,
        })
    }
}

fn find_next(
    needle: &mut UniversalRecordIterator,
    haystack: &mut UniversalRecordIterator,
) -> Option<Vec<u8>> {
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

impl Iterator for DifferenceRecordIterator {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_on_right {
            find_next(&mut self.right, &mut self.left)
        } else {
            match find_next(&mut self.left, &mut self.right) {
                Some(value) => Some(value),
                None => {
                    self.is_on_right = true;
                    self.right.restart();
                    self.next()
                }
            }
        }
    }
}

impl RecordIterator for DifferenceRecordIterator {
    fn restart(&mut self) {
        self.is_on_right = false;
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
    fn test_difference_operations() {
        let left = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize(), 2i64.serialize()],
        );
        let right = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                3i64.serialize(),
                2i64.serialize(),
                1i64.serialize(),
                9i64.serialize(),
            ],
        );

        let intersect =
            DifferenceRecordIterator::create(left, right).expect("Intersect should join");

        let result = intersect.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![0i64.serialize(), 3i64.serialize(), 9i64.serialize()]
        );
    }
}
