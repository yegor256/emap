// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use crate::{IntoIter, Iter, IterMut, Map};
use std::marker::PhantomData;

impl<'a, V> Iterator for Iter<'a, V> {
    type Item = (usize, &'a V);

    /// This is an implementation of the `next` function that returns the next item in an iterator if it
    /// exists, or `None` if the end of the iterator has been reached.
    ///
    /// Returns:
    ///
    /// The `next` function returns an `Option` that contains a tuple of `(i, p)` where `i` is the index of
    /// the item and `p` is a reference to the item. If there are no more items to iterate over, it returns
    /// `None`.
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_def() {
            let node = unsafe { &*self.head.add(self.current.get()) };
            let mut next = node.get_next();
            std::mem::swap(&mut self.current, &mut next);
            Some((next.get(), node.get().unwrap()))
        } else {
            None
        }
    }
}

impl<'a, V> Iterator for IterMut<'a, V> {
    type Item = (usize, &'a mut V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_def() {
            let node = unsafe { &mut *self.head.add(self.current.get()) };
            let mut next = node.get_next();
            std::mem::swap(&mut self.current, &mut next);
            Some((next.get(), node.get_mut().unwrap()))
        } else {
            None
        }
    }
}

impl<'a, V: Clone + 'a> Iterator for IntoIter<'a, V> {
    type Item = (usize, V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_def() {
            let node = unsafe { &mut *self.head.add(self.current.get()) };
            let mut next = node.get_next();
            std::mem::swap(&mut self.current, &mut next);
            Some((next.get(), node.get().unwrap().clone()))
        } else {
            None
        }
    }
}

impl<'a, V> IntoIterator for &'a Map<V> {
    type Item = (usize, &'a V);
    type IntoIter = Iter<'a, V>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        Iter {
            current: self.first_used,
            head: self.head,
            _marker: PhantomData,
        }
    }
}

impl<'a, V> IntoIterator for &'a mut Map<V> {
    type Item = (usize, &'a mut V);
    type IntoIter = IterMut<'a, V>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            current: self.first_used,
            head: self.head,
            _marker: PhantomData,
        }
    }
}

impl<V> Map<V> {
    /// Make an iterator over all items.
    ///
    /// # Panics
    ///
    /// It may panic in debug mode, if the [`Map`] is not initialized.
    #[inline]
    #[must_use]
    pub const fn iter(&self) -> Iter<'_, V> {
        #[cfg(debug_assertions)]
        assert!(self.initialized, "Can't iter() non-initialized Map");
        Iter {
            current: self.first_used,
            head: self.head,
            _marker: PhantomData,
        }
    }
    /// Make a mutable iterator over all items.
    ///
    /// For example:
    ///
    /// ```
    /// use emap::Map;
    /// let mut m: Map<String> = Map::with_capacity_none(16);
    /// m.insert(0, "Jeff".to_string());
    /// m.insert(1, "Lebowski".to_string());
    /// for (_, v) in m.iter_mut() {
    ///   *v = v.to_lowercase();
    /// }
    /// ```
    ///
    /// The keys are not mutable, only the values, for obvious reasons.
    ///
    /// The iterator requires an exclusive borrow of the map. A live shared
    /// reference cannot coexist with a mutable reference from the iterator:
    ///
    /// ```compile_fail,E0502
    /// use emap::Map;
    /// let mut m = Map::with_capacity_none(1);
    /// m.insert(0, 10);
    /// let shared = m.get(0).unwrap();
    /// let (_, value) = m.iter_mut().next().unwrap();
    /// assert_eq!(*shared, *value);
    /// ```
    ///
    /// Nor can two different mutable iterators borrow the same map:
    ///
    /// ```compile_fail,E0499
    /// use emap::Map;
    /// let mut m = Map::with_capacity_none(1);
    /// m.insert(0, 10);
    /// let (_, first) = m.iter_mut().next().unwrap();
    /// let (_, second) = m.iter_mut().next().unwrap();
    /// assert_eq!(*first, *second);
    /// ```
    ///
    /// # Panics
    ///
    /// It may panic in debug mode, if the [`Map`] is not initialized.
    #[inline]
    #[must_use]
    pub const fn iter_mut(&mut self) -> IterMut<'_, V> {
        #[cfg(debug_assertions)]
        assert!(self.initialized, "Can't iter_mut() non-initialized Map");
        IterMut {
            current: self.first_used,
            head: self.head,
            _marker: PhantomData,
        }
    }

    /// Make an iterator over all items.
    ///
    /// # Panics
    ///
    /// It may panic in debug mode, if the [`Map`] is not initialized.
    #[inline]
    #[must_use]
    pub const fn into_iter(&self) -> IntoIter<'_, V> {
        #[cfg(debug_assertions)]
        assert!(self.initialized, "Can't into_iter() non-initialized Map");
        IntoIter {
            current: self.first_used,
            head: self.head,
            _marker: PhantomData,
        }
    }
}

#[test]
fn empty_iterator() {
    let m: Map<u32> = Map::with_capacity_none(16);
    assert!(m.into_iter().next().is_none());
}

#[test]
fn insert_and_jump_over_next() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "foo");
    let mut iter = m.into_iter();
    assert_eq!("foo", iter.next().unwrap().1);
    assert!(iter.next().is_none());
}

#[test]
fn insert_and_iterate() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "one");
    m.insert(1, "two");
    m.insert(2, "three");
    let mut sum = 0;
    let mut count = 0;
    for (k, _v) in &m {
        sum += k;
        count += 1;
    }
    assert_eq!(3, count);
    assert_eq!(3, sum);
}

#[test]
fn insert_and_into_iterate() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "one");
    m.insert(1, "two");
    m.insert(2, "three");
    let mut sum = 0;
    let mut count = 0;
    for (k, _v) in m.into_iter() {
        sum += k;
        count += 1;
    }
    assert_eq!(3, count);
    assert_eq!(3, sum);
}

#[test]
fn iterate_without_function() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "test");
    let mut count = 0;
    for (_, _) in &m {
        count += 1;
    }
    assert_eq!(1, count);
}

#[test]
fn iterate_and_mutate() {
    let mut m: Map<u64> = Map::with_capacity_none(16);
    m.insert(0, 16);
    m.insert(1, 32);
    m.insert(2, 64);
    let iter = m.iter_mut();
    for (_, v) in iter {
        *v += 1;
    }
    let mut sum = 0;
    for v in m.values() {
        sum += v;
    }
    assert_eq!(115, sum);
}

#[test]
fn mutates_two_distinct_values_from_one_iterator() {
    let mut m: Map<u64> = Map::with_capacity_none(2);
    m.insert(0, 16);
    m.insert(1, 32);
    let mut iter = m.iter_mut();
    let (first_key, first) = iter.next().unwrap();
    let (second_key, second) = iter.next().unwrap();
    assert_ne!(first_key, second_key);
    *first += 10;
    *second += 20;
    let first_expected = *first;
    let second_expected = *second;
    assert_eq!(first_expected, *m.get(first_key).unwrap());
    assert_eq!(second_expected, *m.get(second_key).unwrap());
}

#[cfg(test)]
struct NoClone {
    id: usize,
}

#[test]
fn borrowed_map_yields_references() {
    let mut m: Map<NoClone> = Map::with_capacity_none(4);
    m.insert(0, NoClone { id: 1 });
    m.insert(1, NoClone { id: 3 });
    let mut sum = 0;
    for (k, v) in &m {
        sum += k + v.id;
    }
    assert_eq!(5, sum);
    assert_eq!(2, m.len());
}

#[test]
fn mutable_borrowed_map_yields_mutable_references() {
    let mut m: Map<u64> = Map::with_capacity_none(4);
    m.insert(0, 16);
    m.insert(1, 32);
    for (_, v) in &mut m {
        *v += 1;
    }
    assert_eq!(17, *m.get(0).unwrap());
    assert_eq!(33, *m.get(1).unwrap());
}

#[test]
fn owned_walk_still_clones() {
    let mut m: Map<String> = Map::with_capacity_none(4);
    m.insert(0, "zero".to_string());
    let owned: Vec<(usize, String)> = m.into_iter().collect();
    assert_eq!(vec![(0, "zero".to_string())], owned);
    assert_eq!(1, m.len());
}

#[test]
fn iterates_values_that_are_not_cloneable() {
    let mut m: Map<NoClone> = Map::with_capacity_none(4);
    m.insert(0, NoClone { id: 1 });
    m.insert(1, NoClone { id: 3 });
    let mut sum = 0;
    let mut it = m.iter();
    while let Some((k, v)) = it.next() {
        sum += k + v.id;
    }
    assert_eq!(5, sum);
}

#[test]
fn mutates_values_that_are_not_cloneable() {
    let mut m: Map<NoClone> = Map::with_capacity_none(4);
    m.insert(0, NoClone { id: 1 });
    m.insert(1, NoClone { id: 3 });
    let iter = m.iter_mut();
    for (k, v) in iter {
        v.id += k;
    }
    assert_eq!(1, m.get(0).unwrap().id);
    assert_eq!(4, m.get(1).unwrap().id);
}
