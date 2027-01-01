// SPDX-FileCopyrightText: Copyright (c) 2023-2026 Yegor Bugayenko
// SPDX-License-Identifier: MIT

use emap::Map;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};

#[derive(Clone, Copy)]
struct Buffer {
    ptr: *mut u8,
    layout: Layout,
    frees: usize,
    correct: bool,
}

#[derive(Clone, Copy)]
enum Tracking {
    Idle,
    Capture,
    Buffer(Buffer),
}

thread_local! {
    static TRACKING: Cell<Tracking> = const { Cell::new(Tracking::Idle) };
}

struct Allocator;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The original requested layout is passed to the system allocator.
        let ptr = unsafe { System.alloc(layout) };
        let _ = TRACKING.try_with(|tracking| {
            if matches!(tracking.get(), Tracking::Capture) {
                tracking.set(Tracking::Buffer(Buffer {
                    ptr,
                    layout,
                    frees: 0,
                    correct: true,
                }));
            }
        });
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let tracked = TRACKING
            .try_with(|tracking| {
                if let Tracking::Buffer(mut buffer) = tracking.get()
                    && buffer.ptr == ptr
                {
                    buffer.frees += 1;
                    buffer.correct &= buffer.layout == layout;
                    tracking.set(Tracking::Buffer(buffer));
                    return true;
                }
                false
            })
            .unwrap_or(false);
        if !tracked {
            // SAFETY: All untracked allocations are delegated unchanged.
            unsafe { System.dealloc(ptr, layout) };
        }
    }
}

#[repr(align(64))]
struct Entry(bool);

impl Drop for Entry {
    fn drop(&mut self) {
        if self.0 {
            panic_any("entry");
        }
    }
}

fn check_buffer(panic_at: Option<usize>) {
    TRACKING.with(|tracking| tracking.set(Tracking::Capture));
    let mut map = Map::with_capacity_none(7);
    assert!(TRACKING.with(|tracking| matches!(tracking.get(), Tracking::Buffer(_))));
    for key in [1, 3] {
        map.insert(key, Entry(panic_at == Some(key)));
    }
    let result = catch_unwind(AssertUnwindSafe(move || drop(map)));
    let Tracking::Buffer(buffer) = TRACKING.with(|tracking| tracking.replace(Tracking::Idle))
    else {
        panic!("map buffer was not allocated");
    };
    // SAFETY: The tracked allocation remained reserved, even for duplicate or
    // wrong-layout deallocation attempts. Release it with the original layout.
    unsafe { System.dealloc(buffer.ptr, buffer.layout) };

    assert!(buffer.layout.align() >= 64);
    if panic_at.is_some() {
        assert_eq!(result.unwrap_err().downcast_ref::<&str>(), Some(&"entry"));
    } else {
        result.unwrap();
    }
    assert_eq!(buffer.frees, 1, "map buffer must be freed exactly once");
    assert!(
        buffer.correct,
        "map buffer must be freed with its original layout"
    );
}

#[test]
fn frees_buffer_after_first_destructor_panics() {
    check_buffer(Some(if cfg!(debug_assertions) { 1 } else { 3 }));
}

#[test]
fn frees_buffer_after_last_destructor_panics() {
    check_buffer(Some(if cfg!(debug_assertions) { 3 } else { 1 }));
}

#[test]
fn frees_buffer_without_panics() {
    check_buffer(None);
}
