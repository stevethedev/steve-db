use super::Index;
use crate::serdes::{Deserializable, Error, Serializable};

#[derive(Debug, PartialEq)]
struct BTreeNode<TKey, TValue> {
    t: usize,
    key: Vec<(TKey, TValue)>,
    c: Option<Vec<BTreeNode<TKey, TValue>>>,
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
            Some(c) => c.get(0).and_then(|x| x.left()),
            None => self.key.get(0),
        }
    }

    fn delete(&mut self, k: &TKey) -> Option<(TKey, TValue)> {
        let i = self.find_key_index(k);
        unimplemented!()
    }

    fn search(&self, k: &TKey) -> Option<&(TKey, TValue)> {
        let i = self.find_key_index(k);
        if self.leaf() {
            self.key
                .get(i)
                .and_then(|x| if x.0 == *k { Some(x) } else { None })
        } else {
            self.c
                .as_ref()
                .and_then(|c| c.get(i).and_then(|x| x.search(k)))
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

    fn split_child(&mut self, i: usize) {
        let y = self.c.as_mut().unwrap().get_mut(i).unwrap();
        let (kv, z) = y.split();
        self.key.insert(i, kv);
        self.c.as_mut().unwrap().insert(i + 1, z);
    }

    fn split(&mut self) -> ((TKey, TValue), BTreeNode<TKey, TValue>) {
        let mut right = Self::new(self.t, self.leaf());
        right.key = self.key.split_off(self.t);
        right.c = self.c.as_mut().map(|x| x.split_off(self.t));

        (self.key.remove(self.t - 1), right)
    }

    fn insert_non_full(&mut self, k: (TKey, TValue)) {
        let i = self.find_key_index(&k.0);

        if self.leaf() {
            self.key.insert(i, k);
        } else {
            let mut i = i;
            if self.is_child_full(i) {
                self.split_child(i);
                if k.0 > self.entry(i).unwrap().0 {
                    i += 1;
                }
            }
            self.c
                .as_mut()
                .unwrap()
                .get_mut(i)
                .unwrap()
                .insert_non_full(k);
        }
    }

    fn is_child_full(&self, index: usize) -> bool {
        self.c.as_ref().unwrap().get(index).unwrap().is_full()
    }

    fn entry(&self, index: usize) -> Option<&(TKey, TValue)> {
        self.key.get(index)
    }
}

#[derive(Debug, PartialEq)]
pub struct BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    root: Option<BTreeNode<TKey, TValue>>,
}

impl<TKey, TValue> BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn search(&self, k: &TKey) -> Option<&(TKey, TValue)> {
        self.root.as_ref().and_then(|x| x.search(k))
    }

    fn insert(&mut self, k: (TKey, TValue)) {
        if self.is_root_full() {
            let root = self.root.take().unwrap();
            let mut s = BTreeNode::new(root.t, false);
            s.c.as_mut().unwrap().insert(0, root);
            s.split_child(0);
            s.insert_non_full(k);
            self.root = Some(s);
        } else {
            self.root.as_mut().unwrap().insert_non_full(k);
        }
    }

    fn is_root_full(&self) -> bool {
        self.root.as_ref().unwrap().is_full()
    }
}

impl<TKey, TValue> Default for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable + Clone + std::fmt::Debug,
    TValue: Serializable + Deserializable + Clone + std::fmt::Debug,
{
    fn default() -> Self {
        const T: usize = 4;
        let root = Some(BTreeNode::new(T, true));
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
    fn set(&mut self, key: TKey, value: TValue) {
        self.insert((key, value));
    }
    fn delete(&mut self, key: &TKey) -> Option<(TKey, TValue)> {
        unimplemented!()
    }
    fn get_first(&self) -> Option<(TKey, TValue)> {
        self.root.as_ref().and_then(|x| x.left().map(Clone::clone))
    }
    fn get_next(&self, key: &TKey) -> Option<(TKey, TValue)> {
        self.root
            .as_ref()
            .and_then(|x| x.next(key).map(Clone::clone))
    }
    fn rekey(&mut self, from_key: &TKey, to_key: TKey) {
        unimplemented!()
    }
}

impl<TKey, TValue> Serializable for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn serialize_len(&self) -> usize {
        unimplemented!()
    }

    fn serialize_into(&self, target: &mut [u8]) -> Result<usize, Error> {
        unimplemented!()
    }
}

impl<TKey, TValue> Deserializable for BTree<TKey, TValue>
where
    TKey: std::cmp::Ord + Serializable + Deserializable,
    TValue: Serializable + Deserializable,
{
    fn deserialize(buffer: &[u8]) -> Result<Self, Error> {
        unimplemented!()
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

            BTree { root: Some(root) }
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

        node.split_child(1);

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

        assert_eq!(node, expected)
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

            BTree { root: Some(root) }
        };
        tree.insert(('B', 'B'));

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

            BTree { root: Some(root) }
        };

        assert_eq!(tree, expected)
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

            BTree { root: Some(root) }
        };
        tree.insert(('B', 'B'));
        tree.insert(('Q', 'Q'));
        tree.insert(('L', 'L'));
        tree.insert(('F', 'F'));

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

            BTree { root: Some(root) }
        };

        assert_eq!(tree, expected)
    }

    #[test]
    fn test_node_next_leaves() {
        let tree = {
            let mut root = BTreeNode::new(4, true);
            root.key = vec![('A', 'A'), ('B', 'B'), ('C', 'C')];
            BTree { root: Some(root) }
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

            BTree { root: Some(root) }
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
        btree.set(key.clone(), value);
        assert_eq!(btree.get(&key), Some(value));
    }

    // #[test]
    // fn test_get_next_key() {
    //     let mut btree = BTree::default();
    //
    //     btree.set(vec![0, 0, 0, 1], String::from("first"));
    //     btree.set(vec![0, 0, 0, 0], String::from("second"));
    //     btree.set(vec![0, 0, 0, 3], String::from("third"));
    //     btree.set(vec![0, 0, 0, -5], String::from("fourth"));
    //
    //     let first = btree.get_first().expect("first");
    //     assert_eq!(first, (vec![0, 0, 0, -5], String::from("fourth")));
    //
    //     let second = btree.get_next(&first.0).expect("second");
    //     assert_eq!(second, (vec![0, 0, 0, 0], String::from("second")));
    //
    //     let third = btree.get_next(&second.0).expect("third");
    //     assert_eq!(third, (vec![0, 0, 0, 1], String::from("first")));
    //
    //     let fourth = btree.get_next(&third.0).expect("fourth");
    //     assert_eq!(fourth, (vec![0, 0, 0, 3], String::from("third")));
    //
    //     assert_eq!(btree.get_next(&fourth.0), None);
    // }
}
