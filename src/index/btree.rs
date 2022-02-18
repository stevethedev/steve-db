use super::{Error, Index, Result};
use crate::serdes::{self, BufBuilder, BufReader, Deserializable, Serializable};

const DB_TREE_T: &str = "DB_TREE_T";

pub fn get_btree_t_value() -> usize {
    std::env::var(DB_TREE_T)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(4)
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
struct BTreeNode<TKey, TValue> {
    t: usize,
    key: Vec<(TKey, TValue)>,
    c: Option<Vec<BTreeNode<TKey, TValue>>>,
}

impl<TKey, TValue> Serializable for BTreeNode<TKey, TValue>
where
    TKey: Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn serialize_len(&self) -> usize {
        self.t.serialize_len() + self.key.serialize_len() + self.c.serialize_len()
    }

    fn serialize_into(&self, target: &mut [u8]) -> serdes::Result<usize> {
        Ok(BufBuilder::using(target)
            .put(&self.t)?
            .put(&self.key)?
            .put(&self.c)?
            .cursor())
    }
}

impl<TKey, TValue> Deserializable for BTreeNode<TKey, TValue>
where
    TKey: Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn deserialize(buffer: &[u8]) -> serdes::Result<Self> {
        let mut reader = BufReader::using(buffer);
        Ok(Self {
            t: reader.read()?,
            key: reader.read()?,
            c: reader.read()?,
        })
    }
}

impl<TKey, TValue> BTreeNode<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn new(t: usize, leaf: bool) -> Self {
        Self {
            t,
            key: Vec::with_capacity(t * 2 - 1),
            c: if leaf {
                None
            } else {
                Some(Vec::with_capacity(t * 2))
            },
        }
    }

    fn n(&self) -> usize {
        self.key.len()
    }

    fn is_full(&self) -> bool {
        self.n() == 2 * self.t - 1
    }

    fn leaf(&self) -> bool {
        self.c.is_none()
    }

    fn left(&self) -> Option<&(TKey, TValue)> {
        match &self.c {
            Some(c) => c.get(0).and_then(Self::left),
            None => self.key.get(0),
        }
    }

    fn right(&self) -> Option<&(TKey, TValue)> {
        match &self.c {
            Some(c) => c.get(c.len() - 1).and_then(Self::right),
            None => self.key.get(self.n() - 1),
        }
    }

    fn delete_left(&mut self) -> Option<(TKey, TValue)> {
        let left_key = self.left().map(|(x, _)| x.clone())?;
        self.delete(&left_key)
    }

    fn delete_right(&mut self) -> Option<(TKey, TValue)> {
        let right_key = self.right().map(|(x, _)| x.clone())?;
        self.delete(&right_key)
    }

    fn delete(&mut self, key: &TKey) -> Option<(TKey, TValue)> {
        let key_index = self.find_key_index(key);
        let self_n = self.n();
        let result = match self.c.as_mut() {
            None => {
                if self.key.get(key_index)?.0 == *key {
                    Some(self.key.remove(key_index))
                } else {
                    None
                }
            }
            Some(c) if key_index < self.key.len() && self.key.get(key_index)?.0 == *key => {
                if c.get(key_index)?.n() >= self.t {
                    let right = c.get_mut(key_index)?.delete_right()?;
                    Some(std::mem::replace(self.key.get_mut(key_index)?, right))
                } else if c.get(key_index + 1)?.n() >= self.t {
                    let left = c.get_mut(key_index + 1)?.delete_left()?;
                    Some(std::mem::replace(self.key.get_mut(key_index)?, left))
                } else {
                    let rhs = c.remove(key_index + 1);
                    let mut rhs_key = rhs.key;
                    let rhs_c = rhs.c;

                    let target = c.get_mut(key_index)?;
                    target.key.append(&mut rhs_key);
                    if let Some(x) = target.c.as_mut() {
                        x.append(&mut rhs_c?);
                    }
                    Some(self.key.remove(key_index))
                }
            }
            Some(c) => {
                if c.get(key_index)?.leaf() {
                    let leaf = c.get(key_index)?;
                    let leaf_key_index = leaf.find_key_index(key);
                    if leaf.key.get(leaf_key_index)?.0 != *key {
                        return None;
                    }
                }
                if c.get(key_index)?.n() < self.t {
                    if key_index != 0 && c.get(key_index - 1)?.n() >= self.t {
                        let min_left = c.get_mut(key_index - 1)?.delete_right()?;
                        let top = std::mem::replace(self.key.get_mut(key_index)?, min_left);
                        c.get_mut(key_index)?.key.push(top);
                    } else if (key_index != self_n) && c.get(key_index + 1)?.n() >= self.t {
                        let min_right = c.get_mut(key_index + 1)?.delete_left()?;
                        let top = std::mem::replace(self.key.get_mut(key_index)?, min_right);
                        c.get_mut(key_index)?.key.push(top);
                    } else if key_index != 0 {
                        let my_key = self.key.remove(key_index);
                        let mut my_child = c.remove(key_index);
                        let receiver = c.get_mut(key_index)?;
                        receiver.key.push(my_key);
                        receiver.key.append(&mut my_child.key);
                        if let Some(rx_c) = receiver.c.as_mut() {
                            rx_c.append(&mut my_child.c?);
                        }
                    } else {
                        let my_key = self.key.remove(key_index);
                        let mut my_child = c.remove(key_index + 1);
                        let receiver = c.get_mut(key_index)?;
                        receiver.key.push(my_key);
                        receiver.key.append(&mut my_child.key);
                        if let Some(rx_c) = receiver.c.as_mut() {
                            rx_c.append(&mut my_child.c?);
                        }
                    }
                }

                if key_index == self_n && key_index > self.key.len() {
                    c.get_mut(key_index - 1)?.delete(key)
                } else {
                    c.get_mut(key_index)?.delete(key)
                }
            }
        };

        result
    }

    fn search(&self, k: &TKey) -> Option<&(TKey, TValue)> {
        let i = self.find_key_index(k);
        match self.key.get(i) {
            Some(candidate) if candidate.0 == *k => Some(candidate),
            _ => self
                .c
                .as_ref()
                .and_then(|c| c.get(i).and_then(|x| x.search(k))),
        }
    }

    fn next(&self, k: &TKey) -> Option<&(TKey, TValue)> {
        let key_index = self.find_key_index(k);
        let my_match = self.key.get(key_index);
        let is_exact = match my_match {
            Some((a, _)) => a == k,
            _ => false,
        };
        let next_key_index = key_index + if is_exact { 1 } else { 0 };

        if self.leaf() {
            self.key.get(next_key_index)
        } else {
            let found = self
                .c
                .as_ref()
                .and_then(|c| c.get(next_key_index))
                .and_then(|x| x.next(k));

            if is_exact {
                found
            } else {
                match found {
                    Some(_) => found,
                    None => self.key.get(key_index),
                }
            }
        }
    }

    fn find_key_index(&self, k: &TKey) -> usize {
        self.key
            .iter()
            .enumerate()
            .find_map(|(i, (key, _))| if key >= k { Some(i) } else { None })
            .unwrap_or_else(|| self.n())
    }

    fn split_child(&mut self, i: usize) -> Result<()> {
        let c = self
            .c
            .as_mut()
            .ok_or_else(|| Error::from("Index attempted to split the children of a leaf node"))?;
        let y = c
            .get_mut(i)
            .ok_or_else(|| Error::from("Index attempted to split a nonexistent child"))?;
        let (kv, z) = y.split();
        self.key.insert(i, kv);
        c.insert(i + 1, z);

        Ok(())
    }

    fn split(&mut self) -> ((TKey, TValue), Self) {
        let mut right = Self::new(self.t, self.leaf());
        right.key = self.key.split_off(self.t);
        right.c = self.c.as_mut().map(|x| x.split_off(self.t));

        (self.key.remove(self.t - 1), right)
    }

    fn insert_non_full(&mut self, k: (TKey, TValue)) -> Result<()> {
        let i = self.find_key_index(&k.0);

        if self.leaf() {
            self.key.insert(i, k);
        } else {
            let mut i = i;
            if self.is_child_full(i) {
                self.split_child(i)?;
                if k.0
                    > self
                        .entry(i)
                        .ok_or_else(|| Error::from("Matched entry should be defined"))?
                        .0
                {
                    i += 1;
                }
            }
            self.c
                .as_mut()
                .ok_or_else(|| Error::from("Internal nodes should have leaves"))?
                .get_mut(i)
                .ok_or_else(|| Error::from("Child node disappeared"))?
                .insert_non_full(k)?;
        }

        Ok(())
    }

    fn is_child_full(&self, index: usize) -> bool {
        self.c
            .as_ref()
            .and_then(|c| c.get(index).map(Self::is_full))
            .unwrap_or_default()
    }

    fn entry(&self, index: usize) -> Option<&(TKey, TValue)> {
        self.key.get(index)
    }
}

#[derive(PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    root: BTreeNode<TKey, TValue>,
}

impl<TKey, TValue> BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn new(t: usize) -> Self {
        let root = BTreeNode::new(t, true);
        Self { root }
    }

    fn search(&self, k: &TKey) -> Option<&(TKey, TValue)> {
        self.root.search(k)
    }

    fn insert(&mut self, k: (TKey, TValue)) -> Result<()> {
        if self.is_root_full() {
            let mut s = BTreeNode::new(self.root.t, false);
            std::mem::swap(&mut self.root, &mut s);
            self.root
                .c
                .as_mut()
                .ok_or_else(|| Error::from("Old root node disappeared"))?
                .insert(0, s);
            self.root.split_child(0)?;
        }
        self.root.insert_non_full(k)?;

        Ok(())
    }

    fn is_root_full(&self) -> bool {
        self.root.is_full()
    }
}

impl<TKey, TValue> Default for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn default() -> Self {
        let root = BTreeNode::new(get_btree_t_value(), true);
        Self { root }
    }
}

impl<TKey, TValue> Index<TKey, TValue> for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn has(&self, key: &TKey) -> bool {
        self.search(key).is_some()
    }
    fn get(&self, key: &TKey) -> Option<TValue> {
        self.search(key)
            .and_then(|x| TValue::deserialize(&x.1.serialize()).ok())
    }
    fn set(&mut self, key: TKey, value: TValue) -> Result<()> {
        if self.search(&key).is_some() {
            self.delete(&key);
        }
        self.insert((key, value))
    }
    fn delete(&mut self, key: &TKey) -> Option<(TKey, TValue)> {
        let result = self.root.delete(key);

        if self.root.key.is_empty() {
            if let Some(target) = self.root.c.as_mut().map(|c| c.remove(0)) {
                self.root.c = target.c;
                self.root.key = target.key;
            }
        }

        result
    }
    fn get_first(&self) -> Option<(TKey, TValue)> {
        self.root.left().map(Clone::clone)
    }
    fn get_next(&self, key: &TKey) -> Option<(TKey, TValue)> {
        self.root.next(key).map(Clone::clone)
    }
    fn rekey(&mut self, from_key: &TKey, to_key: TKey) -> Result<()> {
        if let Some((_, value)) = self.delete(from_key) {
            self.insert((to_key, value))?;
        }
        Ok(())
    }
}

impl<TKey, TValue> Serializable for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn serialize_len(&self) -> usize {
        self.root.serialize_len()
    }

    fn serialize_into(&self, target: &mut [u8]) -> serdes::Result<usize> {
        self.root.serialize_into(target)
    }
}

impl<TKey, TValue> Deserializable for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn deserialize(buffer: &[u8]) -> serdes::Result<Self> {
        let root = BTreeNode::deserialize(buffer)?;
        Ok(Self { root })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search() {
        let tree = {
            let mut root = BTreeNode::new(4, false);

            root.key = vec![('G', 'G'), ('M', 'M'), ('P', 'P'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('A', 'A'), ('B', 'B'), ('C', 'C'), ('D', 'D'), ('E', 'E')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('J', 'J'), ('K', 'K')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('N', 'N'), ('O', 'O')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('R', 'R'), ('S', 'S'), ('T', 'T'), ('U', 'U'), ('V', 'V')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                },
            ]);

            BTree { root }
        };

        assert_eq!(tree.search(&'Y'), Some(&('Y', 'Y')));
    }

    #[test]
    fn test_split_child() {
        let mut node = {
            let mut node = BTreeNode::new(4, false);
            let mut child = BTreeNode::new(4, true);
            child.key = vec![
                ('P', 'P'),
                ('Q', 'Q'),
                ('R', 'R'),
                ('S', 'S'),
                ('T', 'T'),
                ('U', 'U'),
                ('V', 'V'),
            ];
            node.key = vec![('N', 'N'), ('W', 'W')];
            node.c = Some(vec![
                BTreeNode::new(4, true),
                child,
                BTreeNode::new(4, true),
            ]);
            node
        };

        node.split_child(1).expect("Split the child");

        let expected = {
            let mut node = BTreeNode::new(4, false);
            let mut left = BTreeNode::new(4, true);
            left.key = vec![('P', 'P'), ('Q', 'Q'), ('R', 'R')];
            let mut right = BTreeNode::new(4, true);
            right.key = vec![('T', 'T'), ('U', 'U'), ('V', 'V')];

            node.key = vec![('N', 'N'), ('S', 'S'), ('W', 'W')];
            node.c = Some(vec![
                BTreeNode::new(4, true),
                left,
                right,
                BTreeNode::new(4, true),
            ]);
            node
        };

        assert_eq!(node, expected);
    }

    #[test]
    fn test_insertion() {
        let mut tree = {
            let mut root = BTreeNode::new(4, false);

            root.key = vec![('G', 'G'), ('M', 'M'), ('P', 'P'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('A', 'A'), ('C', 'C'), ('D', 'D'), ('E', 'E')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('J', 'J'), ('K', 'K')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('N', 'N'), ('O', 'O')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('R', 'R'), ('S', 'S'), ('T', 'T'), ('U', 'U'), ('V', 'V')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                },
            ]);

            BTree { root }
        };
        tree.insert(('B', 'B')).unwrap();

        let expected = {
            let mut root = BTreeNode::new(4, false);

            root.key = vec![('G', 'G'), ('M', 'M'), ('P', 'P'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('A', 'A'), ('B', 'B'), ('C', 'C'), ('D', 'D'), ('E', 'E')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('J', 'J'), ('K', 'K')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('N', 'N'), ('O', 'O')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('R', 'R'), ('S', 'S'), ('T', 'T'), ('U', 'U'), ('V', 'V')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                },
            ]);

            BTree { root }
        };

        assert_eq!(tree, expected);
    }

    #[test]
    fn test_many_insertions() {
        let mut tree = {
            let mut root = BTreeNode::new(3, false);

            root.key = vec![('G', 'G'), ('M', 'M'), ('P', 'P'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 3,
                    c: None,
                    key: vec![('A', 'A'), ('C', 'C'), ('D', 'D'), ('E', 'E')],
                },
                BTreeNode {
                    t: 3,
                    c: None,
                    key: vec![('J', 'J'), ('K', 'K')],
                },
                BTreeNode {
                    t: 3,
                    c: None,
                    key: vec![('N', 'N'), ('O', 'O')],
                },
                BTreeNode {
                    t: 3,
                    c: None,
                    key: vec![('R', 'R'), ('S', 'S'), ('T', 'T'), ('U', 'U'), ('V', 'V')],
                },
                BTreeNode {
                    t: 3,
                    c: None,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                },
            ]);

            BTree { root }
        };
        tree.insert(('B', 'B')).unwrap();
        tree.insert(('Q', 'Q')).unwrap();
        tree.insert(('L', 'L')).unwrap();
        tree.insert(('F', 'F')).unwrap();

        let expected = {
            let mut root = BTreeNode::new(3, false);

            root.key = vec![('P', 'P')];
            root.c = Some(vec![
                BTreeNode {
                    t: 3,
                    key: vec![('C', 'C'), ('G', 'G'), ('M', 'M')],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![('A', 'A'), ('B', 'B')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('D', 'D'), ('E', 'E'), ('F', 'F')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('J', 'J'), ('K', 'K'), ('L', 'L')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('N', 'N'), ('O', 'O')],
                            c: None,
                        },
                    ]),
                },
                BTreeNode {
                    t: 3,
                    key: vec![('T', 'T'), ('X', 'X')],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![('Q', 'Q'), ('R', 'R'), ('S', 'S')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('U', 'U'), ('V', 'V')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('Y', 'Y'), ('Z', 'Z')],
                            c: None,
                        },
                    ]),
                },
            ]);

            BTree { root }
        };

        assert_eq!(tree, expected);
    }

    #[test]
    fn test_node_next_leaves() {
        let tree = {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![('A', 'A'), ('B', 'B'), ('C', 'C')];
            BTree { root }
        };

        assert_eq!(tree.get_first(), Some(('A', 'A')));
        assert_eq!(tree.get_next(&'A'), Some(('B', 'B')));
        assert_eq!(tree.get_next(&'B'), Some(('C', 'C')));
        assert_eq!(tree.get_next(&'C'), None);
    }

    #[test]
    fn test_node_next_internal() {
        let tree = {
            let mut root = BTreeNode::new(4, false);

            root.key = vec![('G', 'G'), ('M', 'M'), ('P', 'P'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('A', 'A'), ('C', 'C'), ('D', 'D'), ('E', 'E')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('J', 'J'), ('K', 'K')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('N', 'N'), ('O', 'O')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('R', 'R'), ('S', 'S'), ('T', 'T'), ('U', 'U'), ('V', 'V')],
                },
                BTreeNode {
                    t: 4,
                    c: None,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                },
            ]);

            BTree { root }
        };

        assert_eq!(tree.get_first(), Some(('A', 'A')));
        assert_eq!(tree.get_next(&'A'), Some(('C', 'C')));
        assert_eq!(tree.get_next(&'C'), Some(('D', 'D')));
        assert_eq!(tree.get_next(&'D'), Some(('E', 'E')));
        assert_eq!(tree.get_next(&'E'), Some(('G', 'G')));
        assert_eq!(tree.get_next(&'G'), Some(('J', 'J')));
        assert_eq!(tree.get_next(&'J'), Some(('K', 'K')));
        assert_eq!(tree.get_next(&'K'), Some(('M', 'M')));
        assert_eq!(tree.get_next(&'M'), Some(('N', 'N')));
        assert_eq!(tree.get_next(&'N'), Some(('O', 'O')));
        assert_eq!(tree.get_next(&'O'), Some(('P', 'P')));
        assert_eq!(tree.get_next(&'P'), Some(('R', 'R')));
        assert_eq!(tree.get_next(&'R'), Some(('S', 'S')));
        assert_eq!(tree.get_next(&'S'), Some(('T', 'T')));
        assert_eq!(tree.get_next(&'T'), Some(('U', 'U')));
        assert_eq!(tree.get_next(&'U'), Some(('V', 'V')));
        assert_eq!(tree.get_next(&'V'), Some(('X', 'X')));
        assert_eq!(tree.get_next(&'X'), Some(('Y', 'Y')));
        assert_eq!(tree.get_next(&'Y'), Some(('Z', 'Z')));
        assert_eq!(tree.get_next(&'Z'), None);
    }

    #[test]
    fn test_basic_insert_retrieve() {
        let mut btree = BTree::<Vec<u8>, (usize, usize)>::default();

        let key = vec![0, 1, 2, 3];
        let value = (10, 30);

        assert_eq!(btree.get(&key), None);
        btree.set(key.clone(), value).unwrap();
        assert_eq!(btree.get(&key), Some(value));
    }

    #[test]
    fn test_delete_leaves() {
        let mut tree = {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![('A', 'A'), ('B', 'B'), ('C', 'C')];
            BTree { root }
        };

        tree.delete(&'B');

        assert_eq!(tree, {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![('A', 'A'), ('C', 'C')];
            BTree { root }
        });

        tree.delete(&'C');

        assert_eq!(tree, {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![('A', 'A')];
            BTree { root }
        });

        tree.delete(&'A');

        assert_eq!(tree, {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![];
            BTree { root }
        });
    }

    #[test]
    fn test_delete_internal_nodes() {
        let mut tree = {
            let mut root = BTreeNode::new(3, false);

            root.key = vec![('P', 'P')];
            root.c = Some(vec![
                BTreeNode {
                    t: 3,
                    key: vec![('C', 'C'), ('G', 'G'), ('M', 'M')],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![('A', 'A'), ('B', 'B')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('D', 'D'), ('E', 'E'), ('F', 'F')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('J', 'J'), ('K', 'K'), ('L', 'L')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('N', 'N'), ('O', 'O')],
                            c: None,
                        },
                    ]),
                },
                BTreeNode {
                    t: 3,
                    key: vec![('T', 'T'), ('X', 'X')],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![('Q', 'Q'), ('R', 'R'), ('S', 'S')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('U', 'U'), ('V', 'V')],
                            c: None,
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![('Y', 'Y'), ('Z', 'Z')],
                            c: None,
                        },
                    ]),
                },
            ]);

            BTree { root }
        };

        assert!(tree.delete(&'1').is_none());
        assert_eq!(tree.delete(&'F'), Some(('F', 'F')));
        assert_eq!(tree.delete(&'M'), Some(('M', 'M')));
        assert_eq!(tree.delete(&'G'), Some(('G', 'G')));
        assert_eq!(tree.delete(&'D'), Some(('D', 'D')));
        assert_eq!(tree.delete(&'B'), Some(('B', 'B')));

        let expected = {
            let mut root = BTreeNode::new(3, false);

            root.key = vec![('E', 'E'), ('L', 'L'), ('P', 'P'), ('T', 'T'), ('X', 'X')];
            root.c = Some(vec![
                BTreeNode {
                    t: 3,
                    key: vec![('A', 'A'), ('C', 'C')],
                    c: None,
                },
                BTreeNode {
                    t: 3,
                    key: vec![('J', 'J'), ('K', 'K')],
                    c: None,
                },
                BTreeNode {
                    t: 3,
                    key: vec![('N', 'N'), ('O', 'O')],
                    c: None,
                },
                BTreeNode {
                    t: 3,
                    key: vec![('Q', 'Q'), ('R', 'R'), ('S', 'S')],
                    c: None,
                },
                BTreeNode {
                    t: 3,
                    key: vec![('U', 'U'), ('V', 'V')],
                    c: None,
                },
                BTreeNode {
                    t: 3,
                    key: vec![('Y', 'Y'), ('Z', 'Z')],
                    c: None,
                },
            ]);

            BTree { root }
        };

        assert_eq!(tree, expected);
    }

    #[test]
    fn test_insert_delete() {
        let mut t = BTree::new(3);

        t.insert((1, 1)).unwrap();
        t.insert((3, 3)).unwrap();
        t.insert((7, 7)).unwrap();
        t.insert((10, 10)).unwrap();
        t.insert((11, 11)).unwrap();
        t.insert((13, 13)).unwrap();
        t.insert((14, 14)).unwrap();
        t.insert((15, 15)).unwrap();
        t.insert((18, 18)).unwrap();
        t.insert((16, 16)).unwrap();
        t.insert((19, 19)).unwrap();
        t.insert((24, 24)).unwrap();
        t.insert((25, 25)).unwrap();
        t.insert((26, 26)).unwrap();
        t.insert((21, 21)).unwrap();
        t.insert((4, 4)).unwrap();
        t.insert((5, 5)).unwrap();
        t.insert((20, 20)).unwrap();
        t.insert((22, 22)).unwrap();
        t.insert((2, 2)).unwrap();
        t.insert((17, 17)).unwrap();
        t.insert((12, 12)).unwrap();
        t.insert((6, 6)).unwrap();

        let expected = {
            BTree {
                root: BTreeNode {
                    t: 3,
                    key: vec![(16, 16)],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![(3, 3), (7, 7), (13, 13)],
                            c: Some(vec![
                                BTreeNode {
                                    t: 3,
                                    key: vec![(1, 1), (2, 2)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(4, 4), (5, 5), (6, 6)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(10, 10), (11, 11), (12, 12)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(14, 14), (15, 15)],
                                    c: None,
                                },
                            ]),
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![(20, 20), (24, 24)],
                            c: Some(vec![
                                BTreeNode {
                                    t: 3,
                                    key: vec![(17, 17), (18, 18), (19, 19)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(21, 21), (22, 22)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(25, 25), (26, 26)],
                                    c: None,
                                },
                            ]),
                        },
                    ]),
                },
            }
        };

        assert_eq!(t, expected);

        t.delete(&6);
        t.delete(&13);
        t.delete(&7);
        t.delete(&4);
        t.delete(&2);
        t.delete(&16);

        let expected = BTree {
            root: BTreeNode {
                t: 3,
                key: vec![(5, 5), (12, 12), (17, 17), (20, 20), (24, 24)],
                c: Some(vec![
                    BTreeNode {
                        t: 3,
                        key: vec![(1, 1), (3, 3)],
                        c: None,
                    },
                    BTreeNode {
                        t: 3,
                        key: vec![(10, 10), (11, 11)],
                        c: None,
                    },
                    BTreeNode {
                        t: 3,
                        key: vec![(14, 14), (15, 15)],
                        c: None,
                    },
                    BTreeNode {
                        t: 3,
                        key: vec![(18, 18), (19, 19)],
                        c: None,
                    },
                    BTreeNode {
                        t: 3,
                        key: vec![(21, 21), (22, 22)],
                        c: None,
                    },
                    BTreeNode {
                        t: 3,
                        key: vec![(25, 25), (26, 26)],
                        c: None,
                    },
                ]),
            },
        };

        assert_eq!(t, expected);
    }

    #[test]
    fn test_serdes() {
        let expected = {
            BTree {
                root: BTreeNode {
                    t: 3,
                    key: vec![(16, 16)],
                    c: Some(vec![
                        BTreeNode {
                            t: 3,
                            key: vec![(3, 3), (7, 7), (13, 13)],
                            c: Some(vec![
                                BTreeNode {
                                    t: 3,
                                    key: vec![(1, 1), (2, 2)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(4, 4), (5, 5), (6, 6)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(10, 10), (11, 11), (12, 12)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(14, 14), (15, 15)],
                                    c: None,
                                },
                            ]),
                        },
                        BTreeNode {
                            t: 3,
                            key: vec![(20, 20), (24, 24)],
                            c: Some(vec![
                                BTreeNode {
                                    t: 3,
                                    key: vec![(17, 17), (18, 18), (19, 19)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(21, 21), (22, 22)],
                                    c: None,
                                },
                                BTreeNode {
                                    t: 3,
                                    key: vec![(25, 25), (26, 26)],
                                    c: None,
                                },
                            ]),
                        },
                    ]),
                },
            }
        };

        let actual = BTree::deserialize(&expected.serialize()).unwrap();

        assert_eq!(actual, expected);
    }
}
