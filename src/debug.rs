// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use crate::Map;
use std::fmt;
use std::fmt::{Debug, Display, Formatter};

impl<V: Display> Display for Map<V> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        #[cfg(debug_assertions)]
        assert!(self.initialized, "Can't display() non-initialized Map");
        let mut parts = vec![];
        for (k, v) in self {
            parts.push(format!("{k}: {v}"));
        }
        parts.sort_unstable();
        f.write_str(format!("{{{}}}", parts.join(", ").as_str()).as_str())
    }
}

impl<V: Debug> Debug for Map<V> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        #[cfg(debug_assertions)]
        assert!(self.initialized, "Can't debug() non-initialized Map");
        let mut parts = vec![];
        for (k, v) in self {
            parts.push(format!("{k}: {v:?}"));
        }
        parts.sort_unstable();
        f.write_str(format!("{{{}}}", parts.join(", ").as_str()).as_str())
    }
}

#[test]
fn debugs_map() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "one");
    m.insert(1, "two");
    assert_eq!("{0: \"one\", 1: \"two\"}", format!("{m:?}"));
}

#[test]
fn displays_map() {
    let mut m: Map<&str> = Map::with_capacity_none(16);
    m.insert(0, "one");
    m.insert(1, "two");
    assert_eq!("{0: one, 1: two}", m.to_string());
}

#[test]
fn debugs_map_of_strings() {
    let mut m: Map<String> = Map::with_capacity_none(16);
    m.insert(0, "one".to_string());
    m.insert(1, "two".to_string());
    assert_eq!("{0: \"one\", 1: \"two\"}", format!("{m:?}"));
    assert_eq!("{0: one, 1: two}", m.to_string());
}

#[test]
fn debugs_map_with_non_display_value() {
    #[derive(Debug)]
    struct P {
        x: i32,
    }
    let mut m: Map<P> = Map::with_capacity_none(16);
    m.insert(3, P { x: 42 });
    m.insert(1, P { x: 7 });
    assert_eq!("{1: P { x: 7 }, 3: P { x: 42 }}", format!("{m:?}"));
    assert_eq!(7, m.get(1).unwrap().x);
}

#[test]
fn debugs_empty_map() {
    let m: Map<Vec<u8>> = Map::with_capacity_none(16);
    assert_eq!("{}", format!("{m:?}"));
}
