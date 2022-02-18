use super::RecordIterator as RecordIteratorTrait;
use super::UniversalRecordIterator;
use crate::data::{DataValue, Identifier, PrimaryKey, QueryField, Record};

/// The `RecordIterator` changes the provided values in all of the
/// upstream records.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct RecordIterator {
    source: Box<UniversalRecordIterator>,
    values: Vec<Option<DataValue>>,
}

impl RecordIterator {
    pub fn create(
        source: UniversalRecordIterator,
        field_names: &[Identifier],
        values: &[DataValue],
    ) -> Self {
        let source_fields = source.fields();

        // Reorder the values to match the source fields.
        let processed_values = source_fields
            .iter()
            .map(|field| {
                field_names.iter().enumerate().find_map(|(index, name)| {
                    if field.identifier() == name {
                        values.get(index).map(Clone::clone)
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>();

        Self {
            source: Box::new(source),
            values: processed_values,
        }
    }
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Overwrite(value)
    }
}

impl Iterator for RecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let values = &self.values;
        self.source.next().map(|(record_idx, record)| {
            let processed_record = record
                .into_iter()
                .zip(values)
                .map(|(record_value, overwrite_value)| {
                    overwrite_value
                        .as_ref()
                        .map_or(record_value, std::clone::Clone::clone)
                })
                .collect();

            (record_idx, processed_record)
        })
    }
}

impl RecordIteratorTrait for RecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.source.fields()
    }

    fn restart(&mut self) {
        self.source.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_overwrite_operations() {
        let first = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("change_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
                (Some(vec![2]), vec![DataValue::Integer(2)]),
            ],
        );

        let select = RecordIterator::create(
            first.into(),
            &[Identifier::Simple("change_field".to_string())],
            &[DataValue::Integer(5)],
        );

        let result = select.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (Some(vec![0]), vec![DataValue::Integer(5)]),
                (Some(vec![1]), vec![DataValue::Integer(5)]),
                (Some(vec![2]), vec![DataValue::Integer(5)]),
            ]
        );
    }
}
