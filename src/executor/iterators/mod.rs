mod cartesian;
mod difference;
mod intersect;
mod simple;
mod union;

pub use cartesian::CartesianRecordIterator;
pub use difference::DifferenceRecordIterator;
pub use intersect::IntersectRecordIterator;
pub use simple::SimpleRecordIterator;
pub use union::UnionRecordIterator;

use crate::data::{DataType, DataValue, Field};
use crate::serdes::Serializable;

/// The `RecordIterator` trait provides the interface for retrieving records
/// from some table.
pub trait RecordIterator: Iterator<Item = Vec<u8>> {
    fn fields(&self) -> &[Field];

    fn restart(&mut self);
}

#[derive(Debug, PartialEq)]
pub enum UniversalRecordIterator {
    Cartesian(CartesianRecordIterator),
    Difference(DifferenceRecordIterator),
    Intersect(IntersectRecordIterator),
    Simple(SimpleRecordIterator),
    Union(UnionRecordIterator),
}

impl RecordIterator for UniversalRecordIterator {
    fn fields(&self) -> &[Field] {
        match self {
            Self::Cartesian(c) => c.fields(),
            Self::Difference(d) => d.fields(),
            Self::Intersect(i) => i.fields(),
            Self::Simple(s) => s.fields(),
            Self::Union(u) => u.fields(),
        }
    }

    fn restart(&mut self) {
        match self {
            Self::Cartesian(c) => c.restart(),
            Self::Difference(d) => d.restart(),
            Self::Intersect(i) => i.restart(),
            Self::Simple(s) => s.restart(),
            Self::Union(u) => u.restart(),
        }
    }
}

impl Iterator for UniversalRecordIterator {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Cartesian(c) => c.next(),
            Self::Difference(d) => d.next(),
            Self::Intersect(i) => i.next(),
            Self::Simple(s) => s.next(),
            Self::Union(u) => u.next(),
        }
    }
}
