use super::RecordIterator;
use crate::data::{deserialize_field_values, Field, PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;
use crate::storage::StorageRequest::{ReadFirstRecord, ReadRecord};
use crate::storage::{StorageReceiver, StorageRequest, StorageResponse, StorageWorkerSender};
use std::fmt::{Debug, Formatter};

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
pub struct ReadRecordIterator {
    requester: StorageWorkerSender,
    receiver: StorageReceiver,
    database: String,
    table: String,
    fields: Vec<QueryField>,
    cur_key: Option<PrimaryKey>,
}

impl Clone for ReadRecordIterator {
    fn clone(&self) -> Self {
        Self {
            database: self.database.clone(),
            requester: self.requester.clone(),
            receiver: self.requester.send(match &self.cur_key {
                Some(key) => ReadRecord {
                    database: self.database.clone(),
                    table: self.table.clone(),
                    key: key.clone(),
                },
                None => ReadFirstRecord {
                    database: self.database.clone(),
                    table: self.table.clone(),
                },
            }),
            table: self.table.clone(),
            fields: self.fields.clone(),
            cur_key: self.cur_key.clone(),
        }
    }
}

impl PartialEq for ReadRecordIterator {
    fn eq(&self, other: &Self) -> bool {
        // no need to check `requester`, since it shouldn't matter where we are reading from.
        self.table == other.table && self.fields == other.fields && self.cur_key == other.cur_key
    }
}

impl Debug for ReadRecordIterator {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ReadRecordIterator {{ receiver: <<receiver>>, requester: <<requester>>, table: {:?}, fields: {:?} }}", self.table, self.fields)
    }
}

impl From<ReadRecordIterator> for UniversalRecordIterator {
    fn from(value: ReadRecordIterator) -> Self {
        Self::Read(value)
    }
}

impl ReadRecordIterator {
    pub fn create(
        requester: StorageWorkerSender,
        database: String,
        table: String,
        fields: Vec<QueryField>,
    ) -> Self {
        // Prepare to start receiving records.
        let receiver = requester.send(StorageRequest::ReadFirstRecord {
            database: database.clone(),
            table: table.clone(),
        });
        Self {
            requester,
            receiver,
            database,
            table,
            fields,
            cur_key: None,
        }
    }
}

impl Iterator for ReadRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

    fn next(&mut self) -> Option<Self::Item> {
        // Grab the queued record.
        let (key, bytes) = self
            .receiver
            .recv()
            .ok()?
            .ok()
            .and_then(|response| match response {
                StorageResponse::Record { key, bytes } => Some((key, bytes)),
                _ => None,
            })?;

        self.cur_key = Some(key.clone());

        // Queue the next record. We'll retrieve it if we need it.
        self.receiver = self.requester.send(StorageRequest::ReadNextRecord {
            database: self.database.clone(),
            table: self.table.clone(),
            key: key.clone(),
        });

        deserialize_field_values(self.fields(), &bytes).map(|data_values| (Some(key), data_values))
    }
}

impl RecordIterator for ReadRecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.fields.as_slice()
    }

    fn restart(&mut self) {
        self.cur_key = None;
        self.receiver = self.requester.send(StorageRequest::ReadFirstRecord {
            database: self.database.clone(),
            table: self.table.clone(),
        });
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
