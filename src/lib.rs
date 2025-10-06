//! # Sparse Set
//! A sparse set provides a mapping from usize indices to arbitrary values of type T.
//! It is optimized for scenarios where indices can be large and sparse.
//! In these scenarios, it can be more memory efficient than a standard Vec
//! and faster than both HashMap and Vec for insertion and retrieval operations and orders of magnitude faster
//! for iteration over the stored elements as all stored elements are guaranteed to be contiguous in memory.
//!
//! ## Runtime Complexity
//! - Insertion: Amortized O(1)
//! - Retrieval: O(1)
//! - Removal: O(1)
//! - Iteration: O(n) where n is the number of stored elements
//! ## Memory Complexity
//! - O(m + n) where
//!     - m: number of pages allocated (depends on the highest index, PAGE_SIZE and sparsity of indices)
//!     - n: number of stored elements
//!
//! ## Example Usage
//! ```
//! use sparse_set::SparseSet;
//! let mut set = SparseSet::<&str>::new();
//! set.insert(5, "hello");
//! set.insert(1000, "world");
//! assert_eq!(set.get(5), Some(&"hello"));
//! assert_eq!(set.get(1000), Some(&"world"));
//! 
//! for (key, value) in set.iter() {
//!     println!("Key: {}, Value: {}", key, value);
//! }
//! ```

use std::num::NonZeroUsize;

/// # Sparse Set
/// A dynamic sparse set implementation with a fixed page size.
///
/// # Constraints
/// - While the sparse set can handle large indices, memory usage grows with the maximum index used,
/// especially in combination with small page sizes.
/// - usize::MAX cannot be used as an index.
pub struct SparseSet<T, const PAGE_SIZE: usize = 1024> {
    sparse: Vec<Option<Box<[Option<NonZeroUsize>; PAGE_SIZE]>>>,
    dense: Vec<T>,
    keys: Vec<usize>,
}

impl<T, const PAGE_SIZE: usize> SparseSet<T, PAGE_SIZE> {
    /// Creates a new, empty SparseSet. This function does not allocate memory.
    /// Memory is allocated on inserts.
    pub fn new() -> Self {
        SparseSet {
            sparse: Vec::new(),
            dense: Vec::new(),
            keys: Vec::new(),
        }
    }

    /// Inserts a value at the given index.
    /// If a value already exists at that index, it is replaced and returned.
    ///
    /// Panics if index is usize::MAX
    pub fn insert(&mut self, index: usize, value: T) -> Option<T> {
        assert_ne!(index, usize::MAX);
        let page = index / PAGE_SIZE;
        if page >= self.sparse.len() {
            self.sparse.resize(page + 1, None);
        }
        if self.sparse[page].is_none() {
            self.sparse[page] = Some(Box::new([None; PAGE_SIZE]));
        }
        let offset = index % PAGE_SIZE;
        if let Some(Some(dense_index)) = self.sparse[page].as_ref().unwrap().get(offset) {
            return Some(std::mem::replace(&mut self.dense[dense_index.get() - 1], value));
        }
        self.dense.push(value);
        self.keys.push(index);
        self.sparse[page].as_mut().unwrap()[offset] = Some(unsafe { NonZeroUsize::new_unchecked(self.dense.len()) });
        None
    }

    /// Gets a reference to the value at the given index, if it exists.
    pub fn get(&self, index: usize) -> Option<&T> {
        let page = index / PAGE_SIZE;
        if page >= self.sparse.len() {
            return None;
        }
        let page_vec = self.sparse[page].as_ref()?;
        let offset = index % PAGE_SIZE;
        let dense_index = page_vec[offset]?;
        self.dense.get(dense_index.get() - 1)
    }

    /// Removes the value at the given index, if it exists, and returns it.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        let page = index / PAGE_SIZE;
        if page >= self.sparse.len() {
            return None;
        }
        let page_vec = self.sparse[page].as_mut()?;
        let offset = index % PAGE_SIZE;
        let dense_index = page_vec[offset]?.get() - 1;
        let removed_value = self.dense.swap_remove(dense_index);
        self.keys.swap_remove(dense_index);
        page_vec[offset] = None;

        if dense_index < self.dense.len() {
            let moved_index = self.keys[dense_index];
            let moved_page = moved_index / PAGE_SIZE;
            let moved_offset = moved_index % PAGE_SIZE;
            if let Some(moved_page_vec) = self.sparse.get_mut(moved_page).and_then(|p| p.as_mut()) {
                moved_page_vec[moved_offset] = Some(unsafe { NonZeroUsize::new_unchecked(dense_index + 1) });
            }
        }

        Some(removed_value)
    }

    /// Iterate over all key-value pairs in the sparse set
    /// The order is not guaranteed and can change on removals
    pub fn iter(&self) -> impl Iterator<Item=(&usize, &T)> {
        self.keys.iter().zip(self.dense.iter())
    }

    /// Iterate mutably over all key-value pairs in the sparse set
    /// The order is not guaranteed and can change on removals
    pub fn iter_mut(&mut self) -> impl Iterator<Item=(&usize, &mut T)> {
        self.keys.iter().zip(self.dense.iter_mut())
    }

    /// Iterate over all keys in the sparse set
    pub fn keys(&self) -> impl Iterator<Item=&usize> {
        self.keys.iter()
    }

    /// Iterate over all values in the sparse set
    /// The order is not guaranteed and can change on removals
    pub fn values(&self) -> impl Iterator<Item=&T> {
        self.dense.iter()
    }

    /// Iterate mutably over all values in the sparse set
    pub fn values_mut(&mut self) -> impl Iterator<Item=&mut T> {
        self.dense.iter_mut()
    }

    /// Number of elements in the sparse set
    pub fn len(&self) -> usize {
        self.dense.len()
    }

    /// Clears the sparse set, removing all values
    pub fn clear(&mut self) {
        self.sparse.iter_mut().for_each(|page| {
            if let Some(page_vec) = page {
                page_vec.iter_mut().for_each(|entry| *entry = None);
            }
        });
        self.dense.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_set() {
        let mut set = SparseSet::<&str, 256>::new();
        assert_eq!(100, (0..100).end);
        assert!(set.get(5).is_none());
        set.insert(5, "hello");
        assert_eq!(set.get(5), Some(&"hello"));
        set.insert(15, "world");
        assert_eq!(set.get(15), Some(&"world"));
        assert!(set.get(25).is_none());
        set.insert(5, "new");
        assert_eq!(set.get(5), Some(&"new"));
        assert_eq!(set.get(15), Some(&"world"));

        assert_eq!(set.remove(5) , Some("new"));
        assert!(set.get(5).is_none());
        assert_eq!(set.get(15), Some(&"world"));

        assert_eq!(set.remove(15), Some("world"));
        assert_eq!(set.get(15), None);
        assert_eq!(set.get(5), None);
    }

    #[test]
    fn test_replace() {
        let mut set = SparseSet::<i32, 256>::new();
        set.insert(1, 10);
        set.insert(2, 20);
        set.insert(3, 30);
        assert_eq!(set.get(1), Some(&10));
        assert_eq!(set.get(2), Some(&20));
        assert_eq!(set.get(3), Some(&30));

        assert_eq!(set.insert(2, 25), Some(20));
        assert_eq!(set.get(2), Some(&25));
    }

    #[test]
    fn test_iter() {
        let mut set = SparseSet::<i32, 256>::new();
        set.insert(1, 10);
        set.insert(2, 20);
        set.insert(3, 30);
        let values: Vec<i32> = set.values().cloned().collect();
        assert_eq!(values, vec![10, 20, 30]);

        let keys: Vec<usize> = set.keys().cloned().collect();
        assert_eq!(keys, vec![1, 2, 3]);

        for value in set.values_mut() {
            *value += 1;
        }
        let values: Vec<i32> = set.values().cloned().collect();
        assert_eq!(values, vec![11, 21, 31]);

        let items: Vec<(&usize, &i32)> = set.iter().collect();
        assert_eq!(items, vec![(&1, &11), (&2, &21), (&3, &31)]);
    }

    #[test]
    fn test_clear() {
        let mut set = SparseSet::<i32, 256>::new();
        set.insert(1, 10);
        set.insert(2, 20);
        set.insert(3, 30);
        assert_eq!(set.len(), 3);
        set.clear();
        assert_eq!(set.len(), 0);
        assert!(set.get(1).is_none());
        assert!(set.get(2).is_none());
        assert!(set.get(3).is_none());
    }

    #[test]
    fn test_many_inserts() {
        let mut set = SparseSet::<i32, 256>::new();
        for i in 0..1000 {
            set.insert(i * 10, i as i32);
        }
        for i in 0..1000 {
            assert_eq!(set.get(i * 10), Some(&(i as i32)));
        }
        for i in 0..1000 {
            assert_eq!(set.insert(i * 10, i as i32 * 2), Some(i as i32));
        }
        assert_eq!(set.len(), 1000);
        for i in 0..1000 {
            assert_eq!(set.remove(i * 10), Some(i as i32 * 2));
        }
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn test_remove_middle() {
        let mut set = SparseSet::<i32, 256>::new();
        for i in 0..10 {
            set.insert(i, i as i32);
        }
        assert_eq!(set.len(), 10);
        assert_eq!(set.remove(5), Some(5));
        assert_eq!(set.len(), 9);
        for i in 0..10 {
            if i == 5 {
                assert!(set.get(i).is_none());
            } else {
                assert_eq!(set.get(i), Some(&(i as i32)));
            }
        }
    }

    #[test]
    fn test_large_stride() {
        let mut set = SparseSet::<i32, 1024>::new();
        for i in 0..10000 {
            set.insert(i * 10000, i as i32);
        }
        for i in 0..10000 {
            assert_eq!(set.get(i * 10000), Some(&(i as i32)));
        }
        assert_eq!(set.len(), 10000);
    }

    #[test]
    fn test_combined_operations() {
        let mut set = SparseSet::<i32, 256>::new();
        for i in 0..50 {
            set.insert(i * 3, i as i32);
        }
        for i in 0..50 {
            assert_eq!(set.get(i * 3), Some(&(i as i32)));
        }
        for i in 0..25 {
            assert_eq!(set.remove(i * 6), Some((i * 2) as i32));
        }
        for i in 0..50 {
            if i % 2 == 0 {
                assert!(set.get(i * 3).is_none());
            } else {
                assert_eq!(set.get(i * 3), Some(&(i as i32)));
            }
        }
        assert_eq!(set.len(), 25);
        for i in 0..25 {
            set.insert(i * 6 + 1, (i * 2 + 1) as i32);
        }
        for i in 0..25 {
            assert_eq!(set.get(i * 6 + 1), Some(&((i * 2 + 1) as i32)));
        }
        assert_eq!(set.len(), 50);
    }
}