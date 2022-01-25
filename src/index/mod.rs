mod bintree;
mod bptree;
mod serial;

use crate::serdes::{Deserializable, Serializable};
pub use serial::Serial as SerialIndex;

pub trait Index<TKey, TValue>: Serializable + Deserializable
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn insert(&mut self, key: TKey, value: TValue);

    fn delete(&mut self, key: TKey) -> Option<(TKey, TValue)>;

    fn delete_by_cursor(&mut self, cursor: usize) -> Option<(TKey, TValue)>;

    fn get(&self, key: TKey) -> Option<&TValue>;

    fn get_list(&self) -> Vec<TValue>;

    fn get_key_list(&self) -> Vec<TKey>;

    fn get_by_cursor(&self, cursor: usize) -> Option<&TValue>;

    fn get_next_key(&self, cursor: Option<TKey>) -> Option<TKey>;

    fn update(&mut self, cursor: usize, value: TValue);
}
