use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::UniversalRecordIterator;
use std::fmt::Formatter;

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Debug, PartialEq)]
pub struct SimpleRecordIterator {
    cursor: usize,
    fields: Vec<Field>,
    records: Vec<Vec<u8>>,
}

impl Into<UniversalRecordIterator> for SimpleRecordIterator {
    fn into(self) -> UniversalRecordIterator {
        UniversalRecordIterator::Simple(self)
    }
}

impl SimpleRecordIterator {
    pub fn create(fields: Vec<Field>, records: Vec<Vec<u8>>) -> Self {
        Self {
            cursor: 0,
            fields,
            records,
        }
    }
}

impl Iterator for SimpleRecordIterator {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        self.records.get(self.cursor).map(|value| {
            self.cursor += 1;
            value.to_vec()
        })
    }
}

impl RecordIterator for SimpleRecordIterator {
    fn restart(&mut self) {
        self.cursor = 0;
    }

    fn fields(&self) -> &[Field] {
        self.fields.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataType;
    use crate::serdes::Serializable;

    #[test]
    fn test_iteration() {
        let simple = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize()],
        );
        let result = simple.collect::<Vec<_>>();

        assert_eq!(result, vec![0i64.serialize(), 1i64.serialize()]);
    }
}
