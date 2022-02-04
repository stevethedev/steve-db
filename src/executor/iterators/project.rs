use super::RecordIterator;
use super::UniversalRecordIterator;
use crate::data::{DataType, DataValue, Field, Identifier, PrimaryKey, QueryField, Record};

/// The `ProjectRecordIterator` accepts a record iterator and a list of fields,
/// and includes only the provided fields. If a provided field does not exist
/// in the underlying data, then those values are added as "null" values.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectRecordIterator {
    fields: Vec<QueryField>,
    reorder: Vec<Option<usize>>,
    source: Box<UniversalRecordIterator>,
}

impl From<ProjectRecordIterator> for UniversalRecordIterator {
    fn from(value: ProjectRecordIterator) -> Self {
        Self::Project(value)
    }
}

impl ProjectRecordIterator {
    pub fn create(
        source: impl Into<UniversalRecordIterator>,
        field_names: Vec<Identifier>,
    ) -> Self {
        let source = source.into();

        let source_fields = source.fields();
        let (fields, reorder) = field_names.into_iter().fold(
            (vec![], vec![]),
            |(mut fields, mut reorder), field_name| {
                match source_fields
                    .iter()
                    .enumerate()
                    .find(|&(_, field)| field.identifier() == &field_name)
                {
                    Some((order, field)) => {
                        fields.push(field.clone());
                        reorder.push(Some(order));
                    }
                    None => {
                        fields.push(QueryField::new(field_name, DataType::Null));
                        reorder.push(None);
                    }
                }

                (fields, reorder)
            },
        );

        Self {
            source: Box::new(source),
            fields,
            reorder,
        }
    }
}

impl Iterator for ProjectRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        self.source.next().map(|(record_idx, record)| {
            (
                record_idx,
                self.reorder
                    .iter()
                    .map(|idx| match idx {
                        Some(i) => record[*i].clone(),
                        None => DataValue::Null,
                    })
                    .collect(),
            )
        })
    }
}

impl RecordIterator for ProjectRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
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
    fn test_project_operations() {
        let source = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("exists".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
                (Some(vec![2]), vec![DataValue::Integer(2)]),
            ],
        );

        let project = ProjectRecordIterator::create(
            source,
            vec![
                Identifier::Simple("before".to_string()),
                Identifier::Simple("exists".to_string()),
                Identifier::Simple("after".to_string()),
            ],
        );

        let result = project.collect::<Vec<_>>();

        assert_eq!(
            result,
            vec![
                (
                    Some(vec![0]),
                    vec![DataValue::Null, DataValue::Integer(0), DataValue::Null]
                ),
                (
                    Some(vec![1]),
                    vec![DataValue::Null, DataValue::Integer(1), DataValue::Null]
                ),
                (
                    Some(vec![2]),
                    vec![DataValue::Null, DataValue::Integer(2), DataValue::Null]
                ),
            ]
        );
    }
}
