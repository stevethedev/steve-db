use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::{Record, UniversalRecordIterator};

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone, Debug, PartialEq)]
pub struct SimpleRecordIterator {
    cursor: usize,
    fields: Vec<Field>,
    records: Vec<(Option<usize>, Record)>,
}

impl From<SimpleRecordIterator> for UniversalRecordIterator {
    fn from(value: SimpleRecordIterator) -> Self {
        UniversalRecordIterator::Simple(value)
    }
}

impl SimpleRecordIterator {
    pub fn create(fields: Vec<Field>, records: Vec<(Option<usize>, Record)>) -> Self {
        Self {
            cursor: 0,
            fields,
            records,
        }
    }
}

impl Iterator for SimpleRecordIterator {
    type Item = (Option<usize>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        self.records.get(self.cursor).map(|(i, value)| {
            self.cursor += 1;
            (*i, value.to_vec())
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
    use crate::data::{DataType, DataValue};

    #[test]
    fn test_iteration() {
        let simple = SimpleRecordIterator::create(
            vec![Field::create("same_field".to_string(), DataType::Integer)],
            vec![
                (Some(0), vec![DataValue::Integer(0)]),
                (Some(1), vec![DataValue::Integer(1)]),
            ],
        );
        let result = simple.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (Some(0), vec![DataValue::Integer(0)]),
                (Some(1), vec![DataValue::Integer(1)])
            ]
        );
    }
}
