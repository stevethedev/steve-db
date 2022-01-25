use crate::index::Index;
use crate::serdes::{BufBuilder, BufReader, Deserializable, Error, Serializable};

#[derive(Default, Debug, PartialEq)]
pub struct Serial<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    inner: Vec<(TKey, TValue)>,
}

impl<TKey, TValue> Serializable for Serial<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn serialize_len(&self) -> usize {
        self.inner.serialize_len()
    }

    fn serialize(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self.serialize_len()];
        self.serialize_into(&mut buffer).expect("Exact size");
        buffer
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        Ok(BufBuilder::using(target).put(&self.inner)?.cursor())
    }
}

impl<TKey, TValue> Deserializable for Serial<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn deserialize_from(&mut self, buffer: &[u8]) -> Result<(), Error> {
        BufReader::using(buffer).read_into(&mut self.inner)?;
        Ok(())
    }

    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            inner: BufReader::using(buffer).read()?,
        })
    }
}

impl<TKey, TValue> Index<TKey, TValue> for Serial<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn insert(&mut self, key: TKey, value: TValue) {
        self.inner.push((key, value));
        self.inner.sort_by(|a, b| a.0.cmp(&b.0));
    }

    fn update(&mut self, cursor: usize, value: TValue) {
        if let Some(x) = self.inner.get_mut(cursor) {
            x.1 = value;
        }
    }

    /// Pushes the deleted element to the back of the list, and then removes it.
    fn delete(&mut self, key: TKey) -> Option<(TKey, TValue)> {
        self.inner.sort_by(|a, b| {
            if a.0 == key {
                std::cmp::Ordering::Greater
            } else if b.0 == key {
                std::cmp::Ordering::Less
            } else {
                a.0.cmp(&b.0)
            }
        });
        let found = self.inner.last()?;
        if found.0 == key {
            self.inner.pop()
        } else {
            None
        }
    }

    fn get(&self, key: TKey) -> Option<&TValue> {
        self.inner
            .iter()
            .find_map(|(i_key, value)| if key == *i_key { Some(value) } else { None })
    }

    fn get_list(&self) -> Vec<TValue> {
        self.inner
            .iter()
            .map(|(_, value)| value.clone())
            .collect::<Vec<TValue>>()
    }

    fn get_key_list(&self) -> Vec<TKey> {
        self.inner
            .iter()
            .map(|(key, _)| key.clone())
            .collect::<Vec<TKey>>()
    }

    fn get_by_cursor(&self, cursor: usize) -> Option<&TValue> {
        let (_, value) = self.inner.get(cursor)?;
        Some(value)
    }

    fn get_next_key(&self, cursor: Option<TKey>) -> Option<TKey> {
        match cursor {
            None => self.inner.get(0).map(|(key, _)| key.clone()),
            Some(_) if self.inner.is_empty() => None,
            Some(current) => self.inner.iter().find_map(|(candidate, _)| {
                if *candidate > current {
                    Some((*candidate).clone())
                } else {
                    None
                }
            }),
        }
    }

    fn delete_by_cursor(&mut self, cursor: usize) -> Option<(TKey, TValue)> {
        let (key, _) = self.inner.get(cursor)?.clone();
        self.delete(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_next_key() {
        let mut serial = Serial::default();

        serial.insert(1, String::from("first"));
        serial.insert(0, String::from("second"));
        serial.insert(3, String::from("third"));
        serial.insert(-5, String::from("fourth"));

        assert_eq!(serial.get_next_key(Some(0)), Some(1));
        assert_eq!(serial.get_next_key(Some(1)), Some(3));
        assert_eq!(serial.get_next_key(Some(2)), Some(3));
        assert_eq!(serial.get_next_key(Some(3)), None);
    }

    #[test]
    fn get_by_cursor() {
        let mut serial = Serial::default();

        serial.insert(1, String::from("first"));
        serial.insert(0, String::from("second"));
        serial.insert(3, String::from("third"));
        serial.insert(-5, String::from("fourth"));

        assert_eq!(serial.get_by_cursor(0), Some(&String::from("fourth")));
        assert_eq!(serial.get_by_cursor(1), Some(&String::from("second")));
        assert_eq!(serial.get_by_cursor(2), Some(&String::from("first")));
        assert_eq!(serial.get_by_cursor(3), Some(&String::from("third")));
    }
}
