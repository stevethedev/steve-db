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

    fn for_each(&self, f: impl Fn((&TKey, &TValue))) {
        let mut pair = self.get_first();

        while let Some((key, value)) = pair {
            f((&key, &value));
            pair = self.get_next(&key);
        }
    }

    fn map<T>(&self, f: impl Fn((&TKey, &TValue)) -> T) -> Vec<T> {
        let mut result = vec![];

        let mut pair = self.get_first();
        while let Some((key, value)) = pair.as_ref() {
            result.push(f((key, value)));
            pair = self.get_next(key);
        }

        result
    }

    fn find_map<T>(&self, f: impl Fn((&TKey, &TValue)) -> Option<T>) -> Option<T> {
        let mut pair = self.get_first();
        while let Some((key, value)) = pair.as_ref() {
            if let Some(x) = f((key, value)) {
                return Some(x);
            }
            pair = self.get_next(key);
        }

        None
    }

    fn filter_map<T>(&self, f: impl Fn((&TKey, &TValue)) -> Option<T>) -> Vec<T> {
        let mut result = vec![];

        let mut pair = self.get_first();
        while let Some((key, value)) = pair.as_ref() {
            if let Some(x) = f((key, value)) {
                result.push(x);
            }
            pair = self.get_next(key);
        }

        result
    }
}
