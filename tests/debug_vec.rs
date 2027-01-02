// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use emap::Map;

#[test]
fn formats_a_map_of_byte_vectors() {
    let mut map = Map::with_capacity_none(1);
    map.insert(0, vec![7_u8, 11]);
    assert_eq!(
        "{0: [7, 11]}",
        format!("{map:?}"),
        "map debug output is wrong"
    );
}
