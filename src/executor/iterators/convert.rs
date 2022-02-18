use super::RecordIterator as RecordIteratorTrait;
use crate::data::{PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;

/// Converts some designated fields from one data type to another.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct RecordIterator {
    source: Box<UniversalRecordIterator>,
    fields: Vec<QueryField>,
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Convert(value)
    }
}

impl RecordIterator {
    pub fn create(source: UniversalRecordIterator, fields: Vec<QueryField>) -> Self {
        Self {
            source: Box::from(source),
            fields,
        }
    }
}

impl Iterator for RecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let (pkey, record) = self.source.next()?;
        let fields = self.fields();
        let converted_record = record
            .into_iter()
            .enumerate()
            .map(|(idx, value)| fields[idx].data_type().convert(value))
            .collect();
        Some((pkey, converted_record))
    }
}

impl RecordIteratorTrait for RecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.source.restart();
    }
}
