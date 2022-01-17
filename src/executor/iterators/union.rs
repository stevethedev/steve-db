use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::UniversalRecordIterator;
use std::fmt::Formatter;

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Debug, PartialEq)]
pub struct UnionRecordIterator {
    fields: Vec<Field>,
    first: Box<UniversalRecordIterator>,
    last: Box<UniversalRecordIterator>,
}

impl Into<UniversalRecordIterator> for UnionRecordIterator {
    fn into(self) -> UniversalRecordIterator {
        UniversalRecordIterator::Union(self)
    }
}

impl UnionRecordIterator {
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
                last.fields()
                    .iter()
                    .find(|&last_field| first_field == last_field)
                    .map(|val| val.clone())
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            fields,
            first: Box::new(first),
            last: Box::new(last),
        })
    }
}

impl Iterator for UnionRecordIterator {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        self.first.next().or_else(|| self.last.next())
    }
}

impl RecordIterator for UnionRecordIterator {
    fn restart(&mut self) {
        self.first.restart();
        self.last.restart();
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
    fn test_union_operations() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize()],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![2i64.serialize(), 3i64.serialize()],
        );

        let union = UnionRecordIterator::create(first, last).expect("Union should join");

        let result = union.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                0i64.serialize(),
                1i64.serialize(),
                2i64.serialize(),
                3i64.serialize()
            ]
        );
    }

    #[test]
    fn test_union_fails_if_fields_differ() {
        let first = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize()],
        );
        let last = SimpleRecordIterator::create(
            vec![Field::create("diff_field".to_string(), DataType::Integer)],
            vec![2i64.serialize(), 3i64.serialize()],
        );

        let union = UnionRecordIterator::create(first, last);
        assert!(union.is_none());
    }
}
