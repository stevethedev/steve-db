use super::RecordIterator;
use crate::data::{Field, PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;
use crate::storage::{StorageRequest, StorageWorkerSender};
use std::fmt::{Debug, Formatter};

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone)]
pub struct DeleteRecordIterator {
    requester: StorageWorkerSender,
    database: String,
    table: String,
    source: Box<UniversalRecordIterator>,
}

impl PartialEq for DeleteRecordIterator {
    fn eq(&self, other: &Self) -> bool {
        // no need to check `requester`, since it shouldn't matter where we are reading from.
        self.table == other.table && self.source == other.source
    }
}

impl Debug for DeleteRecordIterator {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "DeleteRecordIterator {{ requester: <<requester>>, table: {:?} }}",
            self.table
        )
    }
}

impl From<DeleteRecordIterator> for UniversalRecordIterator {
    fn from(value: DeleteRecordIterator) -> Self {
        Self::Delete(value)
    }
}

impl DeleteRecordIterator {
    pub fn create(
        requester: StorageWorkerSender,
        database: String,
        table: String,
        source: UniversalRecordIterator,
    ) -> Self {
        Self {
            requester,
            database,
            table,
            source: Box::new(source),
        }
    }
}

impl Iterator for DeleteRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let (key_opt, record) = self.source.next()?;

        if let Some(key) = key_opt {
            self.requester
                .send(StorageRequest::DeleteKey {
                    database: self.database.to_string(),
                    table: self.table.to_string(),
                    key,
                })
                .recv()
                .ok()?
                .ok()?;
            self.restart();
        }

        Some((None, record))
    }
}

impl RecordIterator for DeleteRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.source.fields()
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
