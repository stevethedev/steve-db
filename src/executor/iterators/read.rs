use super::RecordIterator;
use crate::data::{deserialize_field_values, Field};
use crate::executor::iterators::{Record, UniversalRecordIterator};
use crate::storage::{StorageRequest, StorageResponse, StorageWorkerSender};
use std::fmt::{Debug, Formatter};

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone)]
pub struct ReadRecordIterator {
    cursor: usize,
    requester: StorageWorkerSender,
    table: String,
    fields: Vec<Field>,
}

impl PartialEq for ReadRecordIterator {
    fn eq(&self, other: &Self) -> bool {
        // no need to check `requester`, since it shouldn't matter where we are reading from.
        self.cursor == other.cursor && self.table == other.table && self.fields == other.fields
    }
}

impl Debug for ReadRecordIterator {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ReadRecordIterator {{ cursor: {:?}, requester: <<requester>>, table: {:?}, fields: {:?} }}", self.cursor, self.table, self.fields)
    }
}

impl From<ReadRecordIterator> for UniversalRecordIterator {
    fn from(value: ReadRecordIterator) -> Self {
        Self::Read(value)
    }
}

impl ReadRecordIterator {
    pub fn create(
        storage_requester: StorageWorkerSender,
        table: String,
        fields: Vec<Field>,
    ) -> Self {
        Self {
            cursor: 0,
            requester: storage_requester,
            table,
            fields,
        }
    }
}

impl Iterator for ReadRecordIterator {
    type Item = (Option<usize>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        let storage_response = self
            .requester
            .send(StorageRequest::ReadRecord {
                table: self.table.to_string(),
                cursor: self.cursor,
            })
            .recv()
            .ok()?
            .ok()?;

        self.cursor += 1;

        match storage_response {
            StorageResponse::Bytes(bytes) => {
                deserialize_field_values(self.fields(), &bytes).map(|x| (Some(self.cursor - 1), x))
            }
            StorageResponse::Empty => None,
        }
    }
}

impl RecordIterator for ReadRecordIterator {
    fn restart(&mut self) {
        self.cursor = 0;
    }

    fn fields(&self) -> &[Field] {
        self.fields.as_slice()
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
