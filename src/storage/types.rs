use crate::data::Field;
use std::slice::Iter;

#[derive(PartialEq, Debug)]
pub enum Error {
    WriteError,
    ReadError,
}

pub type Result<T> = std::result::Result<T, Error>;

/// The `StorageManager` trait ensures that the storage providers have been implemented.
pub trait StorageManager: TableManager + DatabaseManager {}

/// The `DatabaseManager` trait defines the interface for managing databases in storage.
pub trait DatabaseManager {
    /// Writes the given bytes to the database's metadata storage.
    fn write_database_md(&mut self, database: &str, buffer: Vec<u8>) -> Result<()>;

    /// Reads bytes from the database's metadata storage. If such storage does not exist,
    /// then returns `Error::ReadError`.
    fn read_database_md(&mut self, database: &str) -> Result<Vec<u8>>;
    fn list_database_names(&mut self) -> Result<Vec<String>>;
}

/// The `TableManager` trait defines the interface for managing tables in storage.
pub trait TableManager {
    // type TRecordIterator: Iterator<Item = Vec<u8>>;

    /// Writes table metadata into the table's metadata storage.
    fn write_table_md(&mut self, table: &str, buffer: Vec<u8>) -> Result<()>;

    /// Reads table metadata from storage. If such storage does not exist, then
    /// returns `Error::ReadError`.
    fn read_table_md(&mut self, table: &str) -> Result<Vec<u8>>;

    fn list_table_names(&mut self) -> Result<Vec<String>>;

    // fn row_iter(&mut self, table: &str) -> Self::TRecordIterator;
}

/// The `RecordIterator` trait provides the interface for retrieving records
/// from some table.
pub trait RecordIterator: Iterator<Item = Vec<u8>> {
    fn fields(&self) -> &[Field];

    fn restart(&mut self);
}

/// Converts two `RecordIterators` into a single iterator, which performs the
/// Cartesian Product (Cross-Join) on two iterators.
pub struct CartesianRecordIterator<L, R>
where
    L: RecordIterator,
    R: RecordIterator,
{
    fields: Vec<Field>,
    left: L,
    right: R,
    cur_lhs: Option<Vec<u8>>,
}

impl<L, R> CartesianRecordIterator<L, R>
where
    L: RecordIterator,
    R: RecordIterator,
{
    fn create(mut left: L, right: R) -> Self {
        let mut fields = left.fields().to_vec();
        fields.append(&mut right.fields().to_vec());
        let cur_lhs = left.next();

        Self {
            fields,
            left,
            right,
            cur_lhs,
        }
    }
}

impl<L, R> Iterator for CartesianRecordIterator<L, R>
where
    L: RecordIterator,
    R: RecordIterator,
{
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

impl<L, R> RecordIterator for CartesianRecordIterator<L, R>
where
    L: RecordIterator,
    R: RecordIterator,
{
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

    struct TestRecordIterator {
        index: usize,
        fields: Vec<Field>,
        values: Vec<u8>,
    }

    impl TestRecordIterator {
        fn create(fields: Vec<Field>, values: Vec<u8>) -> Self {
            Self {
                index: 0,
                values,
                fields,
            }
        }
    }

    impl Iterator for TestRecordIterator {
        type Item = Vec<u8>;

        fn next(&mut self) -> Option<Self::Item> {
            self.values.get(self.index).map(|val| {
                self.index += 1;
                vec![*val]
            })
        }
    }

    impl RecordIterator for TestRecordIterator {
        fn fields(&self) -> &[Field] {
            self.fields.as_slice()
        }

        fn restart(&mut self) {
            self.index = 0;
        }
    }

    #[test]
    fn test_cartesian_products() {
        let left = TestRecordIterator::create(
            vec![Field::create("left_field".to_string(), DataType::Integer)],
            vec![0, 1],
        );
        let right = TestRecordIterator::create(
            vec![Field::create("right_field".to_string(), DataType::Integer)],
            vec![5, 6],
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
            vec![vec![0, 5], vec![0, 6], vec![1, 5], vec![1, 6]]
        );
    }

    #[test]
    fn test_combining_cartesian_products() {
        let left = CartesianRecordIterator::create(
            TestRecordIterator::create(
                vec![Field::create("llf".to_string(), DataType::Integer)],
                vec![0, 1],
            ),
            TestRecordIterator::create(
                vec![Field::create("lrf".to_string(), DataType::Integer)],
                vec![2, 3],
            ),
        );
        let right = CartesianRecordIterator::create(
            TestRecordIterator::create(
                vec![Field::create("rlf".to_string(), DataType::Integer)],
                vec![4, 5],
            ),
            TestRecordIterator::create(
                vec![Field::create("rrf".to_string(), DataType::Integer)],
                vec![6, 7],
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
                vec![0, 2, 4, 6],
                vec![0, 2, 4, 7],
                vec![0, 2, 5, 6],
                vec![0, 2, 5, 7],
                vec![0, 3, 4, 6],
                vec![0, 3, 4, 7],
                vec![0, 3, 5, 6],
                vec![0, 3, 5, 7],
                vec![1, 2, 4, 6],
                vec![1, 2, 4, 7],
                vec![1, 2, 5, 6],
                vec![1, 2, 5, 7],
                vec![1, 3, 4, 6],
                vec![1, 3, 4, 7],
                vec![1, 3, 5, 6],
                vec![1, 3, 5, 7],
            ]
        );
    }
}
