mod antijoin;
mod cartesian;
mod difference;
mod intersect;
mod read;
mod select;
mod simple;
mod union;

pub use antijoin::AntijoinRecordIterator;
pub use cartesian::CartesianRecordIterator;
pub use difference::DifferenceRecordIterator;
pub use intersect::IntersectRecordIterator;
pub use read::ReadRecordIterator;
pub use select::SelectRecordIterator;
pub use simple::SimpleRecordIterator;
use std::fmt::{Debug, Formatter};
pub use union::UnionRecordIterator;

use crate::data::{DataType, DataValue, Field};
use crate::serdes::{Error, Serializable};
use crate::storage::{StorageReceiver, StorageRequest};

pub type Record = Vec<DataValue>;

/// The `RecordIterator` trait provides the interface for retrieving records
/// from some table.
pub trait RecordIterator: Clone + Iterator<Item = Record> {
    fn fields(&self) -> &[Field];

    fn restart(&mut self);
}

#[derive(Clone, PartialEq)]
pub enum UniversalRecordIterator<
    TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver,
> {
    Cartesian(CartesianRecordIterator<TStorageRequester>),
    Difference(DifferenceRecordIterator<TStorageRequester>),
    Intersect(IntersectRecordIterator<TStorageRequester>),
    Simple(SimpleRecordIterator<TStorageRequester>),
    Union(UnionRecordIterator<TStorageRequester>),
    Read(ReadRecordIterator<TStorageRequester>),
    Select(SelectRecordIterator<TStorageRequester>),
    Antijoin(AntijoinRecordIterator<TStorageRequester>),
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> std::fmt::Debug
    for UniversalRecordIterator<TStorageRequester>
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cartesian(c) => write!(f, "{:?}", c),
            Self::Difference(d) => write!(f, "{:?}", d),
            Self::Intersect(i) => write!(f, "{:?}", i),
            Self::Simple(s) => write!(f, "{:?}", s),
            Self::Union(u) => write!(f, "{:?}", u),
            Self::Read(r) => write!(f, "{:?}", r),
            Self::Select(s) => write!(f, "{:?}", s),
            Self::Antijoin(a) => write!(f, "{:?}", a),
        }
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> RecordIterator
    for UniversalRecordIterator<TStorageRequester>
{
    fn fields(&self) -> &[Field] {
        match self {
            Self::Cartesian(c) => c.fields(),
            Self::Difference(d) => d.fields(),
            Self::Intersect(i) => i.fields(),
            Self::Simple(s) => s.fields(),
            Self::Union(u) => u.fields(),
            Self::Read(r) => r.fields(),
            Self::Select(s) => s.fields(),
            Self::Antijoin(a) => a.fields(),
        }
    }

    fn restart(&mut self) {
        match self {
            Self::Cartesian(c) => c.restart(),
            Self::Difference(d) => d.restart(),
            Self::Intersect(i) => i.restart(),
            Self::Simple(s) => s.restart(),
            Self::Union(u) => u.restart(),
            Self::Read(r) => r.restart(),
            Self::Select(s) => s.restart(),
            Self::Antijoin(a) => a.restart(),
        }
    }
}

impl<TStorageRequester: 'static + Clone + Fn(StorageRequest) -> StorageReceiver> Iterator
    for UniversalRecordIterator<TStorageRequester>
{
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Cartesian(c) => c.next(),
            Self::Difference(d) => d.next(),
            Self::Intersect(i) => i.next(),
            Self::Simple(s) => s.next(),
            Self::Union(u) => u.next(),
            Self::Read(r) => r.next(),
            Self::Select(s) => s.next(),
            Self::Antijoin(a) => a.next(),
        }
    }
}
