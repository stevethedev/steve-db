use super::RecordIterator;
use crate::data::{Field, PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone, Debug, PartialEq)]
pub struct SimpleRecordIterator {
    cursor: usize,
    fields: Vec<QueryField>,
    records: Vec<(Option<PrimaryKey>, Record)>,
}

impl From<SimpleRecordIterator> for UniversalRecordIterator {
    fn from(value: SimpleRecordIterator) -> Self {
        UniversalRecordIterator::Simple(value)
    }
}

impl SimpleRecordIterator {
    pub fn create(fields: Vec<QueryField>, records: Vec<(Option<PrimaryKey>, Record)>) -> Self {
        Self {
            cursor: 0,
            fields,
            records,
        }
    }
}

impl Iterator for SimpleRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let found = self.records.get(self.cursor);
        if found.is_some() {
            self.cursor += 1;
        }
        found.cloned()
    }
}

impl RecordIterator for SimpleRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.cursor = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};

    #[test]
    fn test_iteration() {
        let simple = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("same_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
            ],
        );
        let result = simple.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)])
            ]
        );
    }
}
