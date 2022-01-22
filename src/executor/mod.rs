mod algebra;
mod iterators;
mod processor;
mod vm;

use iterators::{
    CartesianRecordIterator, DifferenceRecordIterator, IntersectRecordIterator,
    SimpleRecordIterator, UnionRecordIterator, UniversalRecordIterator,
};
use processor::Processor;
pub use vm::run;
