//! #337 F8 instruction counts (gungraun / Callgrind): the reference linear
//! pass against one BVH query and one BVH frame (1 % dirty sync plus the
//! query) on the uniform cloud, the clustered, and the two-orders-of-magnitude
//! radii scenes at 1 % and 10 % visible, 10k instances each.
//!
//! Instruction counts do not depend on the runner's clock, so CI compares
//! the paths within one run (`.github/workflows/cull-bvh.yml`, job `iai`): the
//! BVH must stay below the linear pass at these sparse shares. The cell
//! bodies live in `cull_bvh_bench/f8.rs`, pinned against the linear pass
//! by `tests/cull_bvh_scenes.rs`.
//!
//! Manual run (needs valgrind and `gungraun-runner` 0.20.1 on `PATH`):
//!
//! ```text
//! cargo bench -p ornis-render --bench cull_bvh_iai
//! ```

#[allow(dead_code)]
#[path = "cull_bvh_bench/f8.rs"]
mod f8;
#[allow(dead_code)]
#[path = "cull_bvh_bench/scene.rs"]
mod scene;

use std::hint::black_box;

use gungraun::prelude::{LibraryBenchmarkConfig, library_benchmark, library_benchmark_group, main};
use gungraun::{Callgrind, EventKind};

use f8::Cell;

/// Instances per scene (Callgrind runs ~50× slower than native).
const COUNT: usize = 10_000;
/// Relative `Ir` growth over the previous run on the same runner that
/// fails the bench (only applies when a previous run is cached).
const SOFT_LIMIT_PERCENT: f64 = 10.0;

/// Setup: the cell of `name` at `percent` % visible.
fn cell(name: &str, percent: usize) -> Cell {
    Cell::new(name, COUNT, percent)
}

// qual:allow(test_quality, untested) reason: "Callgrind cell; its f8::Cell body is pinned in tests"
#[library_benchmark]
#[bench::uniform_1(args = ("uniform", 1), setup = cell)]
#[bench::uniform_10(args = ("uniform", 10), setup = cell)]
#[bench::clustered_1(args = ("clustered", 1), setup = cell)]
#[bench::clustered_10(args = ("clustered", 10), setup = cell)]
#[bench::spread_1(args = ("spread", 1), setup = cell)]
#[bench::spread_10(args = ("spread", 10), setup = cell)]
fn linear(cell: Cell) -> usize {
    black_box(cell.linear())
}

// qual:allow(test_quality, untested) reason: "Callgrind cell; its f8::Cell body is pinned in tests"
#[library_benchmark]
#[bench::uniform_1(args = ("uniform", 1), setup = cell)]
#[bench::uniform_10(args = ("uniform", 10), setup = cell)]
#[bench::clustered_1(args = ("clustered", 1), setup = cell)]
#[bench::clustered_10(args = ("clustered", 10), setup = cell)]
#[bench::spread_1(args = ("spread", 1), setup = cell)]
#[bench::spread_10(args = ("spread", 10), setup = cell)]
fn bvh_query(mut cell: Cell) -> usize {
    black_box(cell.bvh_query())
}

// qual:allow(test_quality, untested) reason: "Callgrind cell; its f8::Cell body is pinned in tests"
#[library_benchmark]
#[bench::uniform_1(args = ("uniform", 1), setup = cell)]
#[bench::uniform_10(args = ("uniform", 10), setup = cell)]
#[bench::clustered_1(args = ("clustered", 1), setup = cell)]
#[bench::clustered_10(args = ("clustered", 10), setup = cell)]
#[bench::spread_1(args = ("spread", 1), setup = cell)]
#[bench::spread_10(args = ("spread", 10), setup = cell)]
fn bvh_frame(mut cell: Cell) -> usize {
    black_box(cell.bvh_frame())
}

library_benchmark_group!(name = cull_f8, benchmarks = [linear, bvh_query, bvh_frame]);

main!(
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().soft_limits([(EventKind::Ir, SOFT_LIMIT_PERCENT)])),
    library_benchmark_groups = cull_f8
);
