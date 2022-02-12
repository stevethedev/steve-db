use super::RecordIterator;
use crate::data::{PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;

/// Converts some designated fields from one data type to another.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct ConvertRecordIterator {
    source: Box<UniversalRecordIterator>,
    fields: Vec<QueryField>,
}

impl From<ConvertRecordIterator> for UniversalRecordIterator {
    fn from(value: ConvertRecordIterator) -> Self {
        Self::Convert(value)
    }
}

impl ConvertRecordIterator {
    pub fn create(source: UniversalRecordIterator, fields: Vec<QueryField>) -> Self {
        Self {
            source: Box::from(source),
            fields,
        }
    }
}

impl Iterator for ConvertRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let (pkey, record) = self.source.next()?;
        let fields = self.fields();
        let record = record
            .into_iter()
            .enumerate()
            .map(|(idx, value)| fields[idx].data_type().convert(value))
            .collect();
        Some((pkey, record))
    }
}

impl RecordIterator for ConvertRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.source.restart();
    }
}
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//     use crate::data::DataType;
//     use crate::serdes::Serializable;
//
//     #[test]
//     fn test_iteration() {
//         let simple = ReadRecordIterator::create(
//             vec![Field::create("same_field".to_string(), DataType::Integer)],
//             vec![0i64.serialize(), 1i64.serialize()],
//         );
//         let result = simple.collect::<Vec<_>>();
//
//         assert_eq!(result, vec![0i64.serialize(), 1i64.serialize()]);
//     }
// }
