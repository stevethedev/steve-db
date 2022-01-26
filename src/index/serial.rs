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
    // fn update(&mut self, cursor: usize, value: TValue) {
    //     if let Some(x) = self.inner.get_mut(cursor) {
    //         x.1 = value;
    //     }
    // }

    /// Pushes the deleted element to the back of the list, and then removes it.
    fn delete(&mut self, key: &TKey) -> Option<(TKey, TValue)> {
        self.inner.sort_by(|a, b| {
            if a.0 == *key {
                std::cmp::Ordering::Greater
            } else if b.0 == *key {
                std::cmp::Ordering::Less
            } else {
                a.0.cmp(&b.0)
            }
        });
        let found = self.inner.last()?;
        if found.0 == *key {
            self.inner.pop()
        } else {
            None
        }
    }

    fn has(&self, key: &TKey) -> bool {
        self.get(key).is_some()
    }

    fn get(&self, key: &TKey) -> Option<TValue> {
        self.inner.iter().find_map(|(i_key, value)| {
            if key == i_key {
                Some(value.clone())
            } else {
                None
            }
        })
    }

    fn set(&mut self, key: TKey, value: TValue) -> Option<(&TKey, &TValue)> {
        if let Some(mut found) = self.inner.iter_mut().find(|(i_key, _)| i_key == &key) {
            found.1 = value;
        } else {
            self.inner.push((key.clone(), value));
            self.inner.sort_by(|(k1, _), (k2, _)| k1.cmp(k2));
        }

        self.inner.iter().find_map(|(i_key, i_value)| {
            if key == *i_key {
                Some((i_key, i_value))
            } else {
                None
            }
        })
    }

    fn get_first(&self) -> Option<(TKey, TValue)> {
        self.inner.first().map(Clone::clone)
    }

    fn get_next(&self, key: &TKey) -> Option<(TKey, TValue)> {
        let index =
            self.inner
                .iter()
                .enumerate()
                .find_map(|(i, (i_key, _))| if i_key == key { Some(i) } else { None })?;
        self.inner.get(index + 1).cloned()
    }

    fn rekey(&mut self, from_key: &TKey, to_key: TKey) -> Option<TKey> {
        if from_key == &to_key {
            return Some(to_key);
        }
        let (_, value) = self.delete(from_key)?;
        self.set(to_key, value).map(|(key, _)| key).cloned()
    }

    // fn get_list(&self) -> Vec<TValue> {
    //     self.inner
    //         .iter()
    //         .map(|(_, value)| value.clone())
    //         .collect::<Vec<TValue>>()
    // }
    //
    // fn get_key_list(&self) -> Vec<TKey> {
    //     self.inner
    //         .iter()
    //         .map(|(key, _)| key.clone())
    //         .collect::<Vec<TKey>>()
    // }
    //
    // fn get_by_cursor(&self, cursor: usize) -> Option<&TValue> {
    //     let (_, value) = self.inner.get(cursor)?;
    //     Some(value)
    // }
    //
    // fn get_next_key(&self, cursor: Option<TKey>) -> Option<TKey> {
    //     match cursor {
    //         None => self.inner.get(0).map(|(key, _)| key.clone()),
    //         Some(_) if self.inner.is_empty() => None,
    //         Some(current) => self.inner.iter().find_map(|(candidate, _)| {
    //             if *candidate > current {
    //                 Some((*candidate).clone())
    //             } else {
    //                 None
    //             }
    //         }),
    //     }
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_insert_retrieve() {
        let mut serial = Serial::<Vec<u8>, (usize, usize)>::default();

        let key = vec![0, 1, 2, 3];
        let value = (10, 30);

        assert_eq!(serial.get(&key), None);
        assert_eq!(serial.set(key.clone(), value), Some((&key, &value)));
        assert_eq!(serial.get(&key), Some(value));
    }

    #[test]
    fn test_get_next_key() {
        let mut serial = Serial::default();

        serial.set(vec![0, 0, 0, 1], String::from("first"));
        serial.set(vec![0, 0, 0, 0], String::from("second"));
        serial.set(vec![0, 0, 0, 3], String::from("third"));
        serial.set(vec![0, 0, 0, -5], String::from("fourth"));

        let first = serial.get_first().expect("first");
        assert_eq!(first, (vec![0, 0, 0, -5], String::from("fourth")));

        let second = serial.get_next(&first.0).expect("second");
        assert_eq!(second, (vec![0, 0, 0, 0], String::from("second")));

        let third = serial.get_next(&second.0).expect("third");
        assert_eq!(third, (vec![0, 0, 0, 1], String::from("first")));

        let fourth = serial.get_next(&third.0).expect("fourth");
        assert_eq!(fourth, (vec![0, 0, 0, 3], String::from("third")));

        assert_eq!(serial.get_next(&fourth.0), None);
    }
}
