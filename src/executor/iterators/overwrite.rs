use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{DataValue, Field, Identifier, PrimaryKey, QueryField, Record};

/// The `OverwriteRecordIterator` changes the provided values in all of the
/// upstream records.
#[derive(Clone, Debug, PartialEq)]
pub struct OverwriteRecordIterator {
    source: Box<UniversalRecordIterator>,
    values: Vec<Option<DataValue>>,
}

impl OverwriteRecordIterator {
    pub fn create(
        source: impl Into<UniversalRecordIterator>,
        field_names: Vec<Identifier>,
        values: Vec<DataValue>,
    ) -> Option<Self> {
        let source = source.into();
        let source_fields = source.fields();

        // Reorder the values to match the source fields.
        let values = source_fields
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

        Some(Self {
            source: Box::new(source),
            values,
        })
    }
}

impl From<OverwriteRecordIterator> for UniversalRecordIterator {
    fn from(value: OverwriteRecordIterator) -> Self {
        Self::Overwrite(value)
    }
}

impl Iterator for OverwriteRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let values = &self.values;
        self.source.next().map(|(record_idx, record)| {
            let record = record
                .into_iter()
                .zip(values)
                .map(|(record_value, overwrite_value)| {
                    if let Some(value) = overwrite_value {
                        value.clone()
                    } else {
                        record_value
                    }
                })
                .collect();

            (record_idx, record)
        })
    }
}

impl RecordIterator for OverwriteRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.source.fields()
    }

    fn restart(&mut self) {
        self.source.restart()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_overwrite_opreations() {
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

        let select = OverwriteRecordIterator::create(
            first,
            vec![Identifier::Simple("change_field".to_string())],
            vec![DataValue::Integer(5)],
        )
        .expect("Overwrite columns should open");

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
