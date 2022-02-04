use super::{RecordIterator, UniversalRecordIterator};
use crate::data::{Field, PrimaryKey, QueryField, Record};

/// Converts two `RecordIterators` into a single iterator, which performs the
/// Cartesian Product (Cross-Join) on two iterators.
#[derive(Clone, Debug, PartialEq)]
pub struct CartesianRecordIterator {
    fields: Vec<QueryField>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
    cur_lhs: Option<Record>,
}

impl From<CartesianRecordIterator> for UniversalRecordIterator {
    fn from(value: CartesianRecordIterator) -> Self {
        Self::Cartesian(value)
    }
}

impl CartesianRecordIterator {
    pub fn create(
        left: impl Into<UniversalRecordIterator>,
        right: impl Into<UniversalRecordIterator>,
    ) -> Self {
        let mut left = left.into();
        let right = right.into();

        let mut fields = left.fields().to_vec();
        fields.append(&mut right.fields().to_vec());
        let cur_lhs = left.next().map(|(_, record)| record);

        Self {
            fields,
            left: Box::new(left),
            right: Box::new(right),
            cur_lhs,
        }
    }
}

impl Iterator for CartesianRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let (_, rhs) = match self.right.next() {
            Some(value) => Some(value),
            None => {
                self.cur_lhs = self.left.next().map(|(_, x)| x);
                self.right.restart();
                self.right.next()
            }
        }?;

        let mut lhs = self.cur_lhs.clone()?;

        lhs.extend(rhs);

        Some((None, lhs))
    }
}

impl RecordIterator for CartesianRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
        self.cur_lhs = self.left.next().map(|(_, x)| x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, DataValue, Identifier};
    use crate::executor::iterators::SimpleRecordIterator;

    #[test]
    fn test_cartesian_products() {
        let left = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("left_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(0)]),
                (Some(vec![1]), vec![DataValue::Integer(1)]),
            ],
        );
        let right = SimpleRecordIterator::create(
            vec![QueryField::new(
                Identifier::Simple("right_field".to_string()),
                DataType::Integer,
            )],
            vec![
                (Some(vec![0]), vec![DataValue::Integer(5)]),
                (Some(vec![1]), vec![DataValue::Integer(6)]),
            ],
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                QueryField::new(
                    Identifier::Simple("left_field".to_string()),
                    DataType::Integer
                ),
                QueryField::new(
                    Identifier::Simple("right_field".to_string()),
                    DataType::Integer
                )
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                (
                    None,
                    vec![DataValue::Integer(0i64), DataValue::Integer(5i64)]
                ),
                (
                    None,
                    vec![DataValue::Integer(0i64), DataValue::Integer(6i64)]
                ),
                (
                    None,
                    vec![DataValue::Integer(1i64), DataValue::Integer(5i64)]
                ),
                (
                    None,
                    vec![DataValue::Integer(1i64), DataValue::Integer(6i64)]
                ),
            ]
        );
    }

    #[test]
    fn test_combining_cartesian_products() {
        let left = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![QueryField::new(
                    Identifier::Simple("llf".to_string()),
                    DataType::Integer,
                )],
                vec![
                    (Some(vec![0]), vec![DataValue::Integer(0)]),
                    (Some(vec![1]), vec![DataValue::Integer(1)]),
                ],
            ),
            SimpleRecordIterator::create(
                vec![QueryField::new(
                    Identifier::Simple("lrf".to_string()),
                    DataType::Integer,
                )],
                vec![
                    (Some(vec![2]), vec![DataValue::Integer(2)]),
                    (Some(vec![3]), vec![DataValue::Integer(3)]),
                ],
            ),
        );
        let right = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![QueryField::new(
                    Identifier::Simple("rlf".to_string()),
                    DataType::Integer,
                )],
                vec![
                    (Some(vec![4]), vec![DataValue::Integer(4)]),
                    (Some(vec![5]), vec![DataValue::Integer(5)]),
                ],
            ),
            SimpleRecordIterator::create(
                vec![QueryField::new(
                    Identifier::Simple("rrf".to_string()),
                    DataType::Integer,
                )],
                vec![
                    (Some(vec![6]), vec![DataValue::Integer(6)]),
                    (Some(vec![7]), vec![DataValue::Integer(7)]),
                ],
            ),
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                QueryField::new(Identifier::Simple("llf".to_string()), DataType::Integer),
                QueryField::new(Identifier::Simple("lrf".to_string()), DataType::Integer),
                QueryField::new(Identifier::Simple("rlf".to_string()), DataType::Integer),
                QueryField::new(Identifier::Simple("rrf".to_string()), DataType::Integer),
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(2),
                        DataValue::Integer(4),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(2),
                        DataValue::Integer(4),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(2),
                        DataValue::Integer(5),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(2),
                        DataValue::Integer(5),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(3),
                        DataValue::Integer(4),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(3),
                        DataValue::Integer(4),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(3),
                        DataValue::Integer(5),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(0),
                        DataValue::Integer(3),
                        DataValue::Integer(5),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(2),
                        DataValue::Integer(4),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(2),
                        DataValue::Integer(4),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(2),
                        DataValue::Integer(5),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(2),
                        DataValue::Integer(5),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(3),
                        DataValue::Integer(4),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(3),
                        DataValue::Integer(4),
                        DataValue::Integer(7)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(3),
                        DataValue::Integer(5),
                        DataValue::Integer(6)
                    ]
                ),
                (
                    None,
                    vec![
                        DataValue::Integer(1),
                        DataValue::Integer(3),
                        DataValue::Integer(5),
                        DataValue::Integer(7)
                    ]
                ),
            ]
        );
    }
}
