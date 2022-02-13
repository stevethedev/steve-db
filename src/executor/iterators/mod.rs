mod antijoin;
mod cartesian;
mod convert;
mod delete;
mod difference;
mod intersect;
mod overwrite;
mod project;
mod read;
mod select;
mod simple;
mod union;

pub use self::{
    antijoin::RecordIterator as AntijoinRecordIterator,
    cartesian::RecordIterator as CartesianRecordIterator,
    convert::RecordIterator as ConvertRecordIterator,
    delete::RecordIterator as DeleteRecordIterator,
    difference::RecordIterator as DifferenceRecordIterator,
    intersect::RecordIterator as IntersectRecordIterator,
    overwrite::RecordIterator as OverwriteRecordIterator,
    project::RecordIterator as ProjectRecordIterator, read::RecordIterator as ReadRecordIterator,
    select::RecordIterator as SelectRecordIterator, simple::RecordIterator as SimpleRecordIterator,
    union::RecordIterator as UnionRecordIterator,
};

use crate::data::{PrimaryKey, QueryField, Record};

/// The `RecordIterator` trait provides the interface for retrieving records
/// from some table.
pub trait RecordIterator: Clone + Iterator<Item = (Option<PrimaryKey>, Record)> {
    fn fields(&self) -> &[QueryField];

    fn restart(&mut self);
}

#[derive(Clone, PartialEq)]
pub enum UniversalRecordIterator {
    Convert(ConvertRecordIterator),
    Cartesian(CartesianRecordIterator),
    Difference(DifferenceRecordIterator),
    Intersect(IntersectRecordIterator),
    Simple(SimpleRecordIterator),
    Union(UnionRecordIterator),
    Read(ReadRecordIterator),
    Select(SelectRecordIterator),
    Antijoin(AntijoinRecordIterator),
    Project(ProjectRecordIterator),
    Delete(DeleteRecordIterator),
    Overwrite(OverwriteRecordIterator),
}

#[cfg(test)]
impl std::fmt::Debug for UniversalRecordIterator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cartesian(c) => write!(f, "{:?}", c),
            Self::Difference(d) => write!(f, "{:?}", d),
            Self::Intersect(i) => write!(f, "{:?}", i),
            Self::Simple(s) => write!(f, "{:?}", s),
            Self::Union(u) => write!(f, "{:?}", u),
            Self::Read(r) => write!(f, "{:?}", r),
            Self::Select(s) => write!(f, "{:?}", s),
            Self::Antijoin(a) => write!(f, "{:?}", a),
            Self::Project(a) => write!(f, "{:?}", a),
            Self::Delete(d) => write!(f, "{:?}", d),
            Self::Overwrite(o) => write!(f, "{:?}", o),
            Self::Convert(o) => write!(f, "{:?}", o),
        }
    }
}

impl RecordIterator for UniversalRecordIterator {
    fn fields(&self) -> &[QueryField] {
        match self {
            Self::Cartesian(c) => c.fields(),
            Self::Difference(d) => d.fields(),
            Self::Intersect(i) => i.fields(),
            Self::Simple(s) => s.fields(),
            Self::Union(u) => u.fields(),
            Self::Read(r) => r.fields(),
            Self::Select(s) => s.fields(),
            Self::Antijoin(a) => a.fields(),
            Self::Project(p) => p.fields(),
            Self::Delete(d) => d.fields(),
            Self::Overwrite(o) => o.fields(),
            Self::Convert(o) => o.fields(),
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
            Self::Project(p) => p.restart(),
            Self::Delete(d) => d.restart(),
            Self::Overwrite(o) => o.restart(),
            Self::Convert(o) => o.restart(),
        }
    }
}

impl Iterator for UniversalRecordIterator {
    type Item = (Option<PrimaryKey>, Record);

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
            Self::Project(a) => a.next(),
            Self::Delete(d) => d.next(),
            Self::Overwrite(o) => o.next(),
            Self::Convert(o) => o.next(),
        }
    }
}
