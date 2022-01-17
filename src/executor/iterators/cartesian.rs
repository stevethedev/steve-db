use super::RecordIterator;
use crate::data::Field;
use crate::executor::iterators::UniversalRecordIterator;

/// Converts two `RecordIterators` into a single iterator, which performs the
/// Cartesian Product (Cross-Join) on two iterators.
#[derive(Debug, PartialEq)]
pub struct CartesianRecordIterator {
    fields: Vec<Field>,
    left: Box<UniversalRecordIterator>,
    right: Box<UniversalRecordIterator>,
    cur_lhs: Option<Vec<u8>>,
}

impl Into<UniversalRecordIterator> for CartesianRecordIterator {
    fn into(self) -> UniversalRecordIterator {
        UniversalRecordIterator::Cartesian(self)
    }
}

impl CartesianRecordIterator {
    fn create(
        left: impl Into<UniversalRecordIterator>,
        right: impl Into<UniversalRecordIterator>,
    ) -> Self {
        let mut left = left.into();
        let right = right.into();

        let mut fields = left.fields().to_vec();
        fields.append(&mut right.fields().to_vec());
        let cur_lhs = left.next();

        Self {
            fields,
            left: Box::new(left),
            right: Box::new(right),
            cur_lhs,
        }
    }
}

impl Iterator for CartesianRecordIterator {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        let rhs = match self.right.next() {
            Some(value) => Some(value),
            None => {
                self.cur_lhs = self.left.next();
                self.right.restart();
                self.right.next()
            }
        }?;

        let mut lhs = self.cur_lhs.clone()?;

        lhs.extend(rhs);

        Some(lhs)
    }
}

impl RecordIterator for CartesianRecordIterator {
    fn restart(&mut self) {
        self.left.restart();
        self.right.restart();
        self.cur_lhs = self.left.next();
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
    fn test_cartesian_products() {
        let left = SimpleRecordIterator::create(
            vec![Field::create("left_field".to_string(), DataType::Integer)],
            vec![0i64.serialize(), 1i64.serialize()],
        );
        let right = SimpleRecordIterator::create(
            vec![Field::create("right_field".to_string(), DataType::Integer)],
            vec![5i64.serialize(), 6i64.serialize()],
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                Field::create("left_field".to_string(), DataType::Integer),
                Field::create("right_field".to_string(), DataType::Integer)
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                [0i64, 5i64].serialize(),
                [0i64, 6i64].serialize(),
                [1i64, 5i64].serialize(),
                [1i64, 6i64].serialize()
            ]
        );
    }

    #[test]
    fn test_combining_cartesian_products() {
        let left = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![Field::create("llf".to_string(), DataType::Integer)],
                vec![0i64.serialize(), 1i64.serialize()],
            ),
            SimpleRecordIterator::create(
                vec![Field::create("lrf".to_string(), DataType::Integer)],
                vec![2i64.serialize(), 3i64.serialize()],
            ),
        );
        let right = CartesianRecordIterator::create(
            SimpleRecordIterator::create(
                vec![Field::create("rlf".to_string(), DataType::Integer)],
                vec![4i64.serialize(), 5i64.serialize()],
            ),
            SimpleRecordIterator::create(
                vec![Field::create("rrf".to_string(), DataType::Integer)],
                vec![6i64.serialize(), 7i64.serialize()],
            ),
        );

        let cartesian = CartesianRecordIterator::create(left, right);

        assert_eq!(
            cartesian.fields(),
            &vec![
                Field::create("llf".to_string(), DataType::Integer),
                Field::create("lrf".to_string(), DataType::Integer),
                Field::create("rlf".to_string(), DataType::Integer),
                Field::create("rrf".to_string(), DataType::Integer),
            ]
        );

        let product = cartesian.collect::<Vec<_>>();

        assert_eq!(
            product,
            vec![
                [0i64, 2i64, 4i64, 6i64].serialize(),
                [0i64, 2i64, 4i64, 7i64].serialize(),
                [0i64, 2i64, 5i64, 6i64].serialize(),
                [0i64, 2i64, 5i64, 7i64].serialize(),
                [0i64, 3i64, 4i64, 6i64].serialize(),
                [0i64, 3i64, 4i64, 7i64].serialize(),
                [0i64, 3i64, 5i64, 6i64].serialize(),
                [0i64, 3i64, 5i64, 7i64].serialize(),
                [1i64, 2i64, 4i64, 6i64].serialize(),
                [1i64, 2i64, 4i64, 7i64].serialize(),
                [1i64, 2i64, 5i64, 6i64].serialize(),
                [1i64, 2i64, 5i64, 7i64].serialize(),
                [1i64, 3i64, 4i64, 6i64].serialize(),
                [1i64, 3i64, 4i64, 7i64].serialize(),
                [1i64, 3i64, 5i64, 6i64].serialize(),
                [1i64, 3i64, 5i64, 7i64].serialize(),
            ]
        );
    }
}
