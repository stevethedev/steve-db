/// This is a performance optimizer that keeps indexes instead of reading them from the disk
/// on every record-fetch. This works by pushing commonly-accessed elements toward the front
/// of an internal array while pulling uncommon elements toward the back of the array. Anything
/// within the array will load reasonably quickly; but things towards the back of the array
/// are at risk of being dropped out of memory. If that happens, then they will need to be
/// read from the disk again.
#[derive(PartialEq)]
pub struct IndexCache<TKey, TValue, const SIZE: usize>
where
    TKey: std::cmp::Ord + Copy + std::fmt::Debug,
{
    index: [Option<(TKey, TValue)>; SIZE],
}

impl<TKey, TValue, const SIZE: usize> Default for IndexCache<TKey, TValue, SIZE>
where
    TKey: std::cmp::Ord + Copy + std::fmt::Debug,
{
    fn default() -> Self {
        Self {
            index: [(); SIZE].map(|_| None),
        }
    }
}

impl<TKey, TValue, const SIZE: usize> IndexCache<TKey, TValue, SIZE>
where
    TKey: std::cmp::Ord + Copy + std::fmt::Debug,
{
    fn promote(&mut self, key: &TKey) -> Option<usize> {
        let idx = self.index.iter().enumerate().find_map(|(i, x)| match x {
            Some((k, _)) if k == key => Some(i),
            _ => return None,
        });

        idx.map(|i| {
            if i > 0 {
                self.index.swap(i, i - 1);
                i - 1
            } else {
                i
            }
        })
    }

    pub fn get(&mut self, key: &TKey) -> Option<&TValue> {
        self.promote(key).and_then(|idx| {
            self.index.get(idx).and_then(|x| {
                x.as_ref()
                    .and_then(|(k, v)| if k == key { Some(v) } else { None })
            })
        })
    }

    fn get_mut(&mut self, key: &TKey) -> Option<&mut TValue> {
        self.promote(key).and_then(|idx| {
            self.index.get_mut(idx).and_then(|x| {
                x.as_mut()
                    .and_then(|(k, v)| if k == key { Some(v) } else { None })
            })
        })
    }

    pub fn take(&mut self, key: &TKey) -> Option<(TKey, TValue)> {
        self.promote(key).and_then(|idx| {
            let mut result = None;
            std::mem::swap(&mut result, unsafe { self.index.get_unchecked_mut(idx) });
            result
        })
    }

    pub fn put(&mut self, key: TKey, value: TValue) -> &mut TValue {
        if let Some(v) = self.get_mut(&key) {
            *v = value;
        } else {
            let index = self.index.iter_mut().find(|x| x.is_none());
            match index {
                Some(opt) => {
                    *opt = Some((key, value));
                }
                None => {
                    unsafe {
                        // This element is guaranteed to exist.
                        *self.index.get_unchecked_mut(SIZE - 1) = Some((key, value))
                    };
                }
            }
        };

        self.get_mut(&key)
            .unwrap_or_else(|| panic!("Guaranteed to exist"))
    }
}
