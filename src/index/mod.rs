mod bintree;
mod bptree;
mod serial;

use crate::serdes::{Deserializable, Serializable};
pub use serial::Serial as SerialIndex;

pub trait Index<TKey, TValue>: Serializable + Deserializable + Default
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn has(&self, key: &TKey) -> bool;
    fn get(&self, key: &TKey) -> Option<TValue>;
    fn set(&mut self, key: TKey, value: TValue) -> Option<(&TKey, &TValue)>;
    fn delete(&mut self, key: &TKey) -> Option<(TKey, TValue)>;
    fn get_first(&self) -> Option<(TKey, TValue)>;
    fn get_next(&self, key: &TKey) -> Option<(TKey, TValue)>;
    fn rekey(&mut self, from_key: &TKey, to_key: TKey) -> Option<TKey>;
}
