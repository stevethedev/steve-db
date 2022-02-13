use super::RecordIterator as RecordIteratorTrait;
use crate::data::{PrimaryKey, QueryField, Record};
use crate::executor::iterators::UniversalRecordIterator;
use crate::storage::{StorageRequest, StorageWorkerSender};

/// The `UnionRecordIterator` combines two iterators in serial, so that
/// when the first iterator finishes processing, the last iterator can
/// begin returning results. This iterator returns `None` when the final
/// element is returned from the last iterator.
#[derive(Clone)]
pub struct RecordIterator {
    requester: StorageWorkerSender,
    database: String,
    table: String,
    source: Box<UniversalRecordIterator>,
}

impl PartialEq for RecordIterator {
    fn eq(&self, other: &Self) -> bool {
        // no need to check `requester`, since it shouldn't matter where we are reading from.
        self.table == other.table && self.source == other.source
    }
}

#[cfg(test)]
impl std::fmt::Debug for RecordIterator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "RecordIterator {{ requester: <<requester>>, table: {:?} }}",
            self.table
        )
    }
}

impl From<RecordIterator> for UniversalRecordIterator {
    fn from(value: RecordIterator) -> Self {
        Self::Delete(value)
    }
}

impl RecordIterator {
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

impl Iterator for RecordIterator {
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

impl RecordIteratorTrait for RecordIterator {
    fn fields(&self) -> &[QueryField] {
        self.source.fields()
    }

    fn restart(&mut self) {
        self.source.restart();
    }
}
