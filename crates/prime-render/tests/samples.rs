//! Rendering in blocks gives the samples of one render, without allocating.
#![expect(clippy::cast_possible_truncation, reason = "samples are `f32`")]

use prime_render::{render, samples};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

const SAMPLE_RATE: u32 = 48_000;

/// Depends on both the state and the time, so an error in either shows up.
fn step(state: f64, t: f64) -> (f32, f64) {
    (
        (state.sin() + (t * 700.0).sin()) as f32,
        state * 0.999 + 0.1,
    )
}

fn in_blocks(total: usize, size: usize) -> Vec<f32> {
    let blocks = total.div_ceil(size);
    (0..blocks)
        .fold((0.5, Vec::new()), |(state, output), block| {
            let start = block * size;
            let mut buffer = vec![0.0; size.min(total - start)];
            let mut source = samples(state, SAMPLE_RATE, start as u64, step);
            buffer
                .iter_mut()
                .zip(&mut source)
                .for_each(|(slot, sample)| *slot = sample);
            (source.into_state(), [output, buffer].concat())
        })
        .1
}

#[test]
fn any_block_size_gives_the_same_samples_as_one_render() {
    let whole = render(0.5, SAMPLE_RATE, 1_000, step);
    for size in [1, 7, 64, 480, 1_000, 4_096] {
        assert_eq!(in_blocks(1_000, size), whole, "block size {size}");
    }
}

#[test]
fn a_short_render_is_the_start_of_a_longer_one() {
    let long: Vec<f32> = samples(0.5, SAMPLE_RATE, 0, step).take(800).collect();
    let short: Vec<f32> = samples(0.5, SAMPLE_RATE, 0, step).take(300).collect();
    assert_eq!(short, long[..300]);
}

#[test]
fn returns_the_starting_state_when_nothing_is_taken() {
    assert_eq!(samples(0.5, SAMPLE_RATE, 9, step).into_state(), 0.5);
}

#[test]
fn time_continues_from_the_start_sample() {
    let first = samples((), 10, 25, |(), t| (t as f32, ())).next();
    assert_eq!(first, Some(2.5));
}

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

#[expect(unsafe_code, reason = "an allocator is unsafe to write")]
// SAFETY: forwards every call to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe {
            ALLOCATIONS.with(|count| count.set(count.get() + 1));
            System.alloc(layout)
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe {
            System.dealloc(ptr, layout);
        }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn filling_a_buffer_does_not_allocate() {
    let mut buffer = [0.0_f32; 512];
    let before = ALLOCATIONS.with(Cell::get);
    let mut source = samples(0.5, SAMPLE_RATE, 0, step);
    buffer
        .iter_mut()
        .zip(&mut source)
        .for_each(|(slot, sample)| *slot = sample);
    let state = source.into_state();
    assert_eq!(ALLOCATIONS.with(Cell::get), before);
    assert!(state > 0.5 && buffer.iter().any(|&x| x != 0.0));
}

#[test]
fn filling_a_buffer_takes_exactly_its_length() {
    let mut buffer = [0.0_f32; 4];
    let mut source = samples(0_u32, SAMPLE_RATE, 0, |n, _| (n as f32, n + 1));
    buffer
        .iter_mut()
        .zip(&mut source)
        .for_each(|(slot, sample)| *slot = sample);
    assert_eq!(buffer, [0.0, 1.0, 2.0, 3.0]);
    assert_eq!(source.into_state(), 4);
}
