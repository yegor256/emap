// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use crate::Map;

impl<V> Map<V> {
    /// Get the next key available for insertion.
    ///
    /// # Panics
    ///
    /// If no more keys left.
    #[inline]
    #[must_use]
    pub fn next_key(&self) -> usize {
        if self.first_free.is_def() {
            self.first_free.get()
        } else {
            panic!("No more keys available left");
        }
    }
}

#[test]
fn get_next_key_empty_map() {
    let m: Map<&str> = Map::with_capacity_none(16);
    assert_eq!(0, m.next_key());
}

#[test]
fn get_next_in_the_middle() {
    let mut m: Map<u32> = Map::with_capacity_none(16);
    m.insert(0, 42);
    m.insert(1, 42);
    m.remove(1);
    m.insert(2, 42);
    assert_eq!(1, m.next_key());
}

#[test]
fn restore_next_key() {
    let mut m: Map<u32> = Map::with_capacity_none(4);
    m.insert(0, 42);
    m.insert(1, 42);
    m.insert(2, 42);
    m.insert(3, 42);
    m.remove(2);
    assert_eq!(2, m.next_key());
}

#[test]
fn reset_next_key_on_clear() {
    let mut m: Map<u32> = Map::with_capacity_none(16);
    m.insert(0, 42);
    assert_eq!(1, m.next_key());
    m.clear();
    assert_eq!(0, m.next_key());
}

#[test]
#[should_panic(expected = "No more keys available left")]
fn panics_on_end_of_keys() {
    let mut m: Map<u32> = Map::with_capacity_none(1);
    m.insert(0, 42);
    assert_ne!(1, m.next_key());
}

#[test]
fn clear_sparse_map_restores_all_keys_in_order() {
    let mut map = Map::with_capacity_none(4);
    map.insert(2, 42);
    let head = map.head;
    map.clear();
    assert_eq!(head, map.head);
    assert_eq!(4, map.capacity());
    assert!(map.is_empty());
    for key in 0..4 {
        assert_eq!(key, map.next_key());
        assert_eq!(key, map.push(42));
    }
    assert_eq!(4, map.len());
}

#[test]
fn clear_already_empty_map_restores_free_order() {
    let mut map = Map::with_capacity_none(4);
    map.insert(3, 42);
    map.remove(3);
    assert!(map.is_empty());
    map.clear();
    assert_eq!(0, map.next_key());
    assert_eq!(0, map.push(42));
}

#[test]
fn clear_full_map_restores_order_regardless_of_insertion_order() {
    let mut map = Map::with_capacity_none(4);
    for key in [3, 1, 0, 2] {
        map.insert(key, 42);
    }
    for _ in 0..2 {
        map.clear();
        assert!(map.is_empty());
        assert_eq!(0, map.iter().count());
        for key in 0..4 {
            assert_eq!(key, map.push(42));
        }
    }
}

#[test]
fn clear_drops_values_before_reusing_the_buffer() {
    use std::rc::Rc;

    let value = Rc::new(42);
    let mut map = Map::with_capacity_some(4, Rc::clone(&value));
    map.remove(1);
    map.clear();
    assert_eq!(1, Rc::strong_count(&value));
    assert_eq!(0, map.push(Rc::clone(&value)));
    map.clear();
    assert_eq!(1, Rc::strong_count(&value));
}

#[test]
#[should_panic(expected = "No more keys available left")]
fn clear_zero_capacity_map_leaves_no_available_keys() {
    let mut map: Map<u32> = Map::with_capacity_none(0);
    map.clear();
    assert!(map.is_empty());
    assert_eq!(0, map.capacity());
    let _ = map.next_key();
}
