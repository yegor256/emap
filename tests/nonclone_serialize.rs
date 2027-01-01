// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

#![cfg(feature = "serde")]

use emap::Map;
use serde::{Serialize, Serializer};
use std::collections::HashMap;

struct NonClone(u8);

impl Serialize for NonClone {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

#[test]
fn serializes_nonclone_values() {
    let mut map = Map::with_capacity_none(8);
    map.insert(7, NonClone(42));

    let bytes = bincode::serialize(&map).unwrap();
    let decoded: HashMap<usize, u8> = bincode::deserialize(&bytes).unwrap();

    assert_eq!(decoded, HashMap::from([(7, 42)]));
    assert_eq!(map.get(7).unwrap().0, 42);
}
