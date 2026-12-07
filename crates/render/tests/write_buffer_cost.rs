//! #337: the cost model of `queue.write_buffer` behind the dirty-run
//! instance upload — the fixed cost of one call against the cost of one
//! byte, both timed from the first write through submit to an idle
//! device. Their ratio (`call_bytes`) is the `WRITE_CALL_BYTES` constant
//! of `renderer/buffers/instance_records/upload_runs.rs`: rewriting a
//! clean gap shorter than that is cheaper than splitting the write.
//!
//! Output: one `write cost` line per measured shape and one summary line
//! (`call_us`, `byte_ns`, `call_bytes`, `call_records`), which
//! `.github/scripts/frame-cull-ab-check.py` copies into the run summary.
//!
//! ```text
//! cargo test --release -p ornis-render --features test-util --test write_buffer_cost \
//!     -- --ignored --nocapture
//! ```

#![cfg(feature = "test-util")]

use std::time::{Duration, Instant};

use ornis_render::PerObjectGpu;

/// Bytes of one per-object record.
const RECORD_BYTES: usize = std::mem::size_of::<PerObjectGpu>();
/// Records in the target buffer (the `cpu` scene of the frame A/B).
const RECORDS: usize = 100_000;
/// Timed repetitions per shape (the median is reported).
const REPS: usize = 21;
/// One-record writes per repetition, spread over the buffer.
const CALLS: [usize; 4] = [1, 64, 512, 4096];
/// Records of the single contiguous write per repetition.
const SPANS: [usize; 3] = [RECORDS / 100, RECORDS / 10, RECORDS];

/// Median wall time of `writes` followed by an empty submit and a wait
/// for the idle device, after one untimed warm-up.
fn median(device: &wgpu::Device, queue: &wgpu::Queue, writes: impl Fn()) -> Duration {
    let once = || {
        let clock = Instant::now();
        writes();
        queue.submit([]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        clock.elapsed()
    };
    let _ = once();
    let mut times: Vec<Duration> = (0..REPS).map(|_| once()).collect();
    times.sort_unstable();
    times[REPS / 2]
}

#[test]
#[ignore = "write_buffer cost model on a GPU; run with --release --features test-util --ignored --nocapture"]
fn write_buffer_cost_model() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        return;
    };
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("write cost target"),
        size: (RECORDS * RECORD_BYTES) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let host = vec![0x5A_u8; RECORDS * RECORD_BYTES];
    let calls: Vec<Duration> = CALLS
        .iter()
        .map(|&count| {
            median(&device, &queue, || {
                for index in 0..count {
                    let offset = index * (RECORDS / count) * RECORD_BYTES;
                    queue.write_buffer(&buffer, offset as u64, &host[..RECORD_BYTES]);
                }
            })
        })
        .collect();
    let spans: Vec<Duration> = SPANS
        .iter()
        .map(|&records| {
            median(&device, &queue, || {
                queue.write_buffer(&buffer, 0, &host[..records * RECORD_BYTES]);
            })
        })
        .collect();
    for (count, time) in CALLS.iter().zip(&calls) {
        println!(
            "write cost calls {count} records 1: {:.4} ms",
            time.as_secs_f64() * 1e3
        );
    }
    for (records, time) in SPANS.iter().zip(&spans) {
        println!(
            "write cost calls 1 records {records}: {:.4} ms",
            time.as_secs_f64() * 1e3
        );
    }
    let extra_calls = (CALLS[CALLS.len() - 1] - CALLS[0]) as f64;
    let call_s = (calls[calls.len() - 1].as_secs_f64() - calls[0].as_secs_f64()) / extra_calls;
    let extra_bytes = ((SPANS[SPANS.len() - 1] - SPANS[0]) * RECORD_BYTES) as f64;
    let byte_s = (spans[spans.len() - 1].as_secs_f64() - spans[0].as_secs_f64()) / extra_bytes;
    let call_bytes = call_s / byte_s;
    println!(
        "write cost model: call_us {:.3} byte_ns {:.5} call_bytes {call_bytes:.0} call_records {:.1}",
        call_s * 1e6,
        byte_s * 1e9,
        call_bytes / RECORD_BYTES as f64
    );
    assert!(call_s > 0.0 && byte_s > 0.0, "both costs measurable");
}
