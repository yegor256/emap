// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use emap::Map;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};
use std::rc::Rc;

struct Entry {
    key: usize,
    panic_at: Option<usize>,
    dropped: Rc<RefCell<Vec<usize>>>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.dropped.borrow_mut().push(self.key);
        if self.panic_at == Some(self.key) {
            panic_any(self.key);
        }
    }
}

fn check_drop(position: Option<usize>) {
    // Debug scans initialized slots, while the used-list is newest first.
    let expected = if cfg!(debug_assertions) {
        [1, 3, 5]
    } else {
        [3, 5, 1]
    };
    let panic_at = position.map(|i| expected[i]);
    let dropped = Rc::new(RefCell::new(Vec::new()));
    let mut map = Map::with_capacity_none(7);
    for key in [1, 5, 3] {
        map.insert(
            key,
            Entry {
                key,
                panic_at,
                dropped: Rc::clone(&dropped),
            },
        );
    }

    let result = catch_unwind(AssertUnwindSafe(move || drop(map)));
    if let Some(key) = panic_at {
        assert_eq!(result.unwrap_err().downcast_ref::<usize>(), Some(&key));
    } else {
        result.unwrap();
    }
    assert_eq!(Rc::strong_count(&dropped), 1);
    assert_eq!(*dropped.borrow(), expected);
}

#[test]
fn drops_in_traversal_order() {
    check_drop(None);
}

#[test]
fn continues_after_first_panics() {
    check_drop(Some(0));
}

#[test]
fn continues_after_middle_panics() {
    check_drop(Some(1));
}

#[test]
fn propagates_last_panic() {
    check_drop(Some(2));
}
