//! Non-blocking readback of the cluster assignment grid (#306).
//!
//! The assignment pass leaves every cluster's span in the grid buffer; this
//! module copies that grid into one of two mappable staging slots and reads
//! it a frame later. The contract:
//!
//! - a slot walks `free → pending → ready → free`; a map that ends without
//!   data (`MAP_ERR`, or `MAP_ABANDONED` when its encoder was dropped before
//!   submit) goes `pending → free` instead;
//! - a frame arms at most one readback (the first dispatch after the last
//!   reap wins, later dispatches of the same frame skip);
//! - one reap calls `device.poll(PollType::Poll)` exactly once — no wait,
//!   no loop on the device;
//! - a slot whose map has not completed stays pending until a later frame;
//! - a completed slot publishes its occupancy; a failed or abandoned map
//!   keeps the last published values and warns once.
//!
//! Slot placement and span content come from the GPU; the CPU reference in
//! [`super::cpu`] is what the parity gate compares against.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use super::{CLUSTER_COUNT, ClusterSpan, MAX_LIGHTS_PER_CLUSTER};

/// Callback status of a slot whose map was armed at submit time.
const MAP_PENDING: u8 = 0;
/// The map completed; the slot is ready to publish.
const MAP_OK: u8 = 1;
/// The map failed; the slot frees without publishing.
const MAP_ERR: u8 = 2;
/// The encoder owning the callback was dropped before it was submitted.
const MAP_ABANDONED: u8 = 3;

/// Staging slots: one readback in flight while the previous one publishes.
const SLOTS: usize = 2;

/// Bytes of the grid copy: one [`ClusterSpan`] per cluster.
const GRID_BYTES: u64 = CLUSTER_COUNT as u64 * std::mem::size_of::<ClusterSpan>() as u64;

/// Lock a mutex, recovering from a poisoned lock (the guarded state is
/// always valid).
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Occupancy of the cluster grid from one completed readback.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ClusterOccupancy {
    /// Largest light span of any cluster.
    pub(crate) max_per_cluster: u32,
    /// Mean light span over every cluster of the grid (empty included).
    pub(crate) mean_per_cluster: f32,
    /// Clusters whose span sits at [`MAX_LIGHTS_PER_CLUSTER`].
    ///
    /// A proxy for overflow: the assignment caps a cluster at the limit and
    /// stores no per-cluster excess (its shared atomic only counts words
    /// lost to the index-list capacity), so a cluster exactly at the cap is
    /// counted here even when nothing was dropped.
    pub(crate) overflowed_clusters: u32,
}

impl ClusterOccupancy {
    /// Occupancy of `spans` (one per cluster, in grid order).
    pub(crate) fn of_spans(spans: &[ClusterSpan]) -> Self {
        debug_assert_eq!(spans.len(), CLUSTER_COUNT as usize, "one span per cluster");
        let mut max_per_cluster = 0u32;
        let mut total = 0u64;
        let mut overflowed_clusters = 0u32;
        for span in spans {
            max_per_cluster = max_per_cluster.max(span.count);
            total += u64::from(span.count);
            if span.count >= MAX_LIGHTS_PER_CLUSTER {
                overflowed_clusters += 1;
            }
        }
        Self {
            max_per_cluster,
            mean_per_cluster: total as f32 / CLUSTER_COUNT as f32,
            overflowed_clusters,
        }
    }
}

/// One slot's lifecycle.
#[derive(Debug, Default)]
enum SlotState {
    /// No readback owns the slot.
    #[default]
    Free,
    /// A copy is submitted and its map is armed; the flag carries the
    /// callback status and `seq` orders the readbacks.
    Pending { flag: Arc<AtomicU8>, seq: u64 },
    /// The map completed; the next reap reads and publishes it.
    Ready { seq: u64 },
}

/// What one [`Slots::reap`] step found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reaped {
    /// No slot changed: pending slots stay pending.
    Nothing,
    /// Slot `index` holds readback `seq`, ready to publish.
    Ready { index: usize, seq: u64 },
    /// A map ended without data (`MAP_ERR` or `MAP_ABANDONED`) and its slot
    /// was freed; the one-shot warning is due.
    Failed(u8),
}

/// Ordering of the readbacks: ids assigned at arm time and the newest
/// one published.
#[derive(Debug, Default)]
struct ReadbackSequence {
    /// Id of the last armed readback.
    next: u64,
    /// Id of the newest published readback: an older slot that completes
    /// late must not overwrite it.
    latest: u64,
}

impl ReadbackSequence {
    /// Id of the next armed readback.
    fn arm(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// Claims `seq` as the newest published readback. `false` when a newer
    /// one already went out: after the ring wraps, a slot can complete out
    /// of order and must not regress the published values.
    fn accept(&mut self, seq: u64) -> bool {
        if seq <= self.latest {
            return false;
        }
        self.latest = seq;
        true
    }

    /// Marks every readback armed so far as stale so late completions
    /// cannot overwrite occupancy published after a clustering gap (#234).
    fn invalidate(&mut self) {
        self.latest = self.next;
    }
}

/// The two-slot state machine of the readback, without GPU objects.
#[derive(Debug, Default)]
struct Slots {
    slots: [SlotState; SLOTS],
    /// A readback was already armed this frame.
    armed: bool,
    /// The one-shot map warning was written.
    warned: bool,
    /// Readback ids for ordering out-of-order completions.
    sequence: ReadbackSequence,
}

impl Slots {
    /// Starts a frame: the next dispatch may arm one readback.
    fn begin_cycle(&mut self) {
        self.armed = false;
    }

    /// Arms a readback in a free slot and returns its index and callback
    /// flag, unless this frame already armed one or both slots are busy.
    fn arm(&mut self) -> Option<(usize, Arc<AtomicU8>)> {
        if self.armed {
            return None;
        }
        let index = self
            .slots
            .iter()
            .position(|slot| matches!(slot, SlotState::Free))?;
        let seq = self.sequence.arm();
        let flag = Arc::new(AtomicU8::new(MAP_PENDING));
        self.slots[index] = SlotState::Pending {
            flag: Arc::clone(&flag),
            seq,
        };
        self.armed = true;
        Some((index, flag))
    }

    /// Advances the slots one step: a completed map becomes ready, a failed
    /// one frees its slot, a pending one is left untouched.
    fn reap(&mut self) -> Reaped {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let (status, seq) = match slot {
                SlotState::Free => continue,
                SlotState::Ready { seq } => {
                    return Reaped::Ready { index, seq: *seq };
                }
                SlotState::Pending { flag, seq } => (flag.load(Ordering::Acquire), *seq),
            };
            match status {
                MAP_OK => {
                    *slot = SlotState::Ready { seq };
                    return Reaped::Ready { index, seq };
                }
                MAP_ERR | MAP_ABANDONED => {
                    *slot = SlotState::Free;
                    return Reaped::Failed(status);
                }
                _ => {}
            }
        }
        Reaped::Nothing
    }

    /// Frees a published slot.
    fn release(&mut self, index: usize) {
        debug_assert!(matches!(self.slots[index], SlotState::Ready { .. }));
        self.slots[index] = SlotState::Free;
    }

    /// Invalidates all readbacks armed so far (see [`ReadbackSequence::invalidate`]).
    fn invalidate(&mut self) {
        self.sequence.invalidate();
    }
}

/// Owns the flag until the submit callback runs or the encoder drops it.
struct MapTicket {
    flag: Arc<AtomicU8>,
}

impl Drop for MapTicket {
    fn drop(&mut self) {
        // A callback that already stored a terminal status loses the race.
        // A drop before the callback runs means the encoder never submitted,
        // so the buffer was never mapped.
        let _ = self.flag.compare_exchange(
            MAP_PENDING,
            MAP_ABANDONED,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    }
}

/// Two staging slots plus the state machine that recycles them.
pub(crate) struct ClusterStatsReadback {
    buffers: [wgpu::Buffer; SLOTS],
    slots: Mutex<Slots>,
    published: RwLock<ClusterOccupancy>,
    /// Test-only: how many reaps ran (one per frame on the render path).
    #[cfg(test)]
    polls: std::sync::atomic::AtomicU32,
}

impl ClusterStatsReadback {
    /// Allocate the staging slots.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let buffers = std::array::from_fn(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(if index == 0 {
                    "cluster stats readback 0"
                } else {
                    "cluster stats readback 1"
                }),
                size: GRID_BYTES,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        Self {
            buffers,
            slots: Mutex::new(Slots::default()),
            published: RwLock::new(ClusterOccupancy::default()),
            #[cfg(test)]
            polls: std::sync::atomic::AtomicU32::new(0),
        }
    }

    /// Last published occupancy (zero before the first completed readback).
    pub(crate) fn occupancy(&self) -> ClusterOccupancy {
        *self
            .published
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Drops stale published occupancy and invalidates in-flight readbacks
    /// from before a zero-clustered-lights gap (#234).
    pub(crate) fn reset_occupancy(&self) {
        let mut slots = lock(&self.slots);
        slots.invalidate();
        *self
            .published
            .write()
            .unwrap_or_else(PoisonError::into_inner) = ClusterOccupancy::default();
    }

    /// Records a copy of `grid` into a free slot and arms its map for the
    /// moment `encoder` is submitted. No-op when this frame already armed a
    /// readback or both slots are still busy.
    pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, grid: &wgpu::Buffer) {
        let mut slots = lock(&self.slots);
        let Some((index, flag)) = slots.arm() else {
            return;
        };
        encoder.copy_buffer_to_buffer(grid, 0, &self.buffers[index], 0, GRID_BYTES);
        let ticket = MapTicket { flag };
        encoder.map_buffer_on_submit(
            &self.buffers[index],
            wgpu::MapMode::Read,
            0..GRID_BYTES,
            move |result| {
                let status = if result.is_ok() { MAP_OK } else { MAP_ERR };
                ticket.flag.store(status, Ordering::Release);
            },
        );
    }

    /// Advances the readback: exactly one non-blocking
    /// [`wgpu::PollType::Poll`] (no wait, no loop), then every slot that
    /// completed publishes or frees.
    pub(crate) fn poll(&self, device: &wgpu::Device) {
        let _ = device.poll(wgpu::PollType::Poll);
        #[cfg(test)]
        self.polls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut slots = lock(&self.slots);
        slots.begin_cycle();
        let mut published = self
            .published
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        reap_slots(
            &mut slots,
            |index| {
                let occupancy = mapped_occupancy(&self.buffers[index]);
                self.buffers[index].unmap();
                occupancy
            },
            &mut published,
        );
    }

    /// Test-only: reaps run so far.
    #[cfg(test)]
    pub(crate) fn poll_count(&self) -> u32 {
        self.polls.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// Reaps every slot: `read` decodes a ready slot's staging buffer, the
/// newest successful sample lands in `published`. A pending slot is left
/// pending, a failed map keeps the previous sample.
fn reap_slots<F>(slots: &mut Slots, mut read: F, published: &mut ClusterOccupancy)
where
    F: FnMut(usize) -> Option<ClusterOccupancy>,
{
    loop {
        match slots.reap() {
            Reaped::Nothing => break,
            Reaped::Failed(status) => warn_map_once(slots, status),
            Reaped::Ready { index, seq } => {
                let occupancy = read(index);
                slots.release(index);
                match occupancy {
                    // A late older slot frees its buffer but never
                    // overwrites a newer published frame.
                    Some(occupancy) if slots.sequence.accept(seq) => *published = occupancy,
                    Some(_) => {}
                    None => warn_map_once(slots, MAP_ERR),
                }
            }
        }
    }
}

/// Warn once per readback about a map that ended without data, then stay
/// quiet. A failed map and an abandoned callback are different defects, so
/// they get different texts.
fn warn_map_once(slots: &mut Slots, status: u8) {
    if slots.warned {
        return;
    }
    slots.warned = true;
    if status == MAP_ABANDONED {
        eprintln!(
            "ornis-render: cluster stats readback abandoned (its encoder was dropped); \
             keeping the last published values"
        );
    } else {
        eprintln!(
            "ornis-render: cluster stats readback map failed; keeping the last published values"
        );
    }
}

/// Occupancy of copied grid bytes ([`None`] when they are not a whole
/// number of [`ClusterSpan`]s).
fn occupancy_of_bytes(bytes: &[u8]) -> Option<ClusterOccupancy> {
    let spans: &[ClusterSpan] = bytemuck::checked::try_cast_slice(bytes).ok()?;
    Some(ClusterOccupancy::of_spans(spans))
}

/// Occupancy of a mapped slot ([`None`] when the range cannot be read).
fn mapped_occupancy(buffer: &wgpu::Buffer) -> Option<ClusterOccupancy> {
    let view = buffer.slice(0..GRID_BYTES).get_mapped_range().ok()?;
    occupancy_of_bytes(&view)
}

impl Drop for ClusterStatsReadback {
    fn drop(&mut self) {
        // Unmap a slot whose map completed; a pending map is left to wgpu.
        let slots = self.slots.get_mut().unwrap_or_else(PoisonError::into_inner);
        for (buffer, slot) in self.buffers.iter().zip(slots.slots.iter()) {
            let mapped = match slot {
                SlotState::Ready { .. } => true,
                SlotState::Pending { flag, .. } => flag.load(Ordering::Acquire) == MAP_OK,
                SlotState::Free => false,
            };
            if mapped {
                buffer.unmap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag_status(slots: &Slots, index: usize) -> u8 {
        match &slots.slots[index] {
            SlotState::Pending { flag, .. } => flag.load(Ordering::Acquire),
            other => panic!("slot {index} is not pending: {other:?}"),
        }
    }

    /// A pending slot stays pending: nothing publishes, so the caller keeps
    /// the previous frame's values.
    #[test]
    fn a_pending_map_is_not_reaped() {
        let mut slots = Slots::default();
        let (index, _flag) = slots.arm().expect("first arm");
        assert_eq!(slots.reap(), Reaped::Nothing);
        assert_eq!(flag_status(&slots, index), MAP_PENDING);
    }

    /// A completed map becomes ready, and only a release frees it.
    #[test]
    fn a_completed_map_becomes_ready_then_free() {
        let mut slots = Slots::default();
        let (index, flag) = slots.arm().expect("first arm");
        flag.store(MAP_OK, Ordering::Release);
        let ready = Reaped::Ready { index, seq: 1 };
        assert_eq!(slots.reap(), ready);
        assert_eq!(slots.reap(), ready, "ready until published");
        slots.release(index);
        assert!(matches!(slots.slots[index], SlotState::Free));
        assert_eq!(slots.reap(), Reaped::Nothing);
    }

    /// A failed map frees its slot and reports the one warning.
    #[test]
    fn a_failed_map_frees_the_slot() {
        let mut slots = Slots::default();
        let (index, flag) = slots.arm().expect("first arm");
        flag.store(MAP_ERR, Ordering::Release);
        assert_eq!(slots.reap(), Reaped::Failed(MAP_ERR));
        assert!(matches!(slots.slots[index], SlotState::Free));
        assert_eq!(slots.reap(), Reaped::Nothing);
    }

    /// An abandoned callback (encoder dropped before submit) frees the slot
    /// like a failed map.
    #[test]
    fn an_abandoned_map_frees_the_slot() {
        let mut slots = Slots::default();
        let (index, flag) = slots.arm().expect("first arm");
        flag.store(MAP_ABANDONED, Ordering::Release);
        assert_eq!(slots.reap(), Reaped::Failed(MAP_ABANDONED));
        assert!(matches!(slots.slots[index], SlotState::Free));
    }

    /// Two slots: the second frame can arm while the first map is pending;
    /// both busy refuses until a reap frees one.
    #[test]
    fn two_slots_hold_two_readbacks() {
        let mut slots = Slots::default();
        let (first, first_flag) = slots.arm().expect("first arm");
        slots.begin_cycle();
        let (second, _second_flag) = slots.arm().expect("second arm");
        assert_ne!(first, second);
        slots.begin_cycle();
        assert!(slots.arm().is_none(), "both slots busy");
        first_flag.store(MAP_OK, Ordering::Release);
        assert_eq!(
            slots.reap(),
            Reaped::Ready {
                index: first,
                seq: 1
            }
        );
        slots.release(first);
        slots.begin_cycle();
        assert!(slots.arm().is_some(), "a freed slot is reusable");
    }

    /// One sample for the tests below.
    fn occupancy(max: u32) -> ClusterOccupancy {
        ClusterOccupancy {
            max_per_cluster: max,
            ..Default::default()
        }
    }

    /// A pending slot publishes nothing: the previous frame's sample
    /// stands until a later reap.
    #[test]
    fn a_pending_readback_keeps_the_previous_sample() {
        let mut slots = Slots::default();
        slots.arm().expect("arm");
        let mut published = occupancy(5);
        reap_slots(
            &mut slots,
            |_| panic!("a pending slot is not read"),
            &mut published,
        );
        assert_eq!(published, occupancy(5));
    }

    /// Reaps once over `slots` with a fake decoder and returns the sample
    /// it published, starting from `previous`.
    fn reap_from(
        slots: &mut Slots,
        previous: ClusterOccupancy,
        read: impl FnMut(usize) -> Option<ClusterOccupancy>,
    ) -> ClusterOccupancy {
        let mut published = previous;
        reap_slots(slots, read, &mut published);
        published
    }

    /// A ready slot publishes and returns to free.
    #[test]
    fn a_ready_readback_publishes_and_frees() {
        let mut slots = Slots::default();
        let (_index, flag) = slots.arm().expect("arm");
        flag.store(MAP_OK, Ordering::Release);
        let sampled = reap_from(&mut slots, ClusterOccupancy::default(), |_| {
            Some(occupancy(MAX_LIGHTS_PER_CLUSTER))
        });
        assert_eq!(sampled, occupancy(MAX_LIGHTS_PER_CLUSTER));
        assert!(
            slots
                .slots
                .iter()
                .all(|slot| matches!(slot, SlotState::Free)),
            "a published slot is reusable"
        );
    }

    /// A failed map keeps the previous sample and warns once.
    #[test]
    fn a_failed_map_keeps_the_previous_sample_and_warns() {
        let mut slots = Slots::default();
        let (_index, flag) = slots.arm().expect("arm");
        flag.store(MAP_ERR, Ordering::Release);
        let previous = occupancy(MAX_LIGHTS_PER_CLUSTER);
        let sampled = reap_from(&mut slots, previous, |_| {
            panic!("a failed slot is not read")
        });
        assert_eq!(sampled, previous);
        assert!(slots.warned, "the failure is reported once");
    }

    /// A ready slot whose range cannot be read is treated like a failed
    /// map: previous sample, one warning.
    #[test]
    fn an_unreadable_ready_slot_keeps_the_previous_sample() {
        let mut slots = Slots::default();
        let (_index, flag) = slots.arm().expect("arm");
        flag.store(MAP_OK, Ordering::Release);
        let previous = occupancy(MAX_LIGHTS_PER_CLUSTER);
        assert_eq!(reap_from(&mut slots, previous, |_| None), previous);
        assert!(slots.warned);
    }

    /// After the ring wraps, a slot completing out of order cannot regress
    /// the published sample.
    #[test]
    fn a_late_older_readback_does_not_replace_a_newer_one() {
        let mut slots = Slots::default();
        // Frame 1 in slot 0, frame 2 in slot 1; frame 1 is reaped.
        let (_a, first) = slots.arm().expect("frame 1");
        slots.begin_cycle();
        let (_b, second) = slots.arm().expect("frame 2");
        first.store(MAP_OK, Ordering::Release);
        let mut published = ClusterOccupancy::default();
        reap_slots(&mut slots, |_| Some(occupancy(1)), &mut published);
        // Frame 3 reuses slot 0. Frames 2 and 3 complete together and the
        // newer slot 0 is reaped first; the older slot 1 is dropped.
        slots.begin_cycle();
        let (_c, third) = slots.arm().expect("frame 3");
        second.store(MAP_OK, Ordering::Release);
        third.store(MAP_OK, Ordering::Release);
        reap_slots(
            &mut slots,
            |index| Some(occupancy(index as u32 + 1)),
            &mut published,
        );
        // Slot 0 is the newer frame and published; slot 1 was dropped.
        assert_eq!(published, occupancy(1));
    }

    /// A pending readback from before a zero-clustered-lights gap is freed
    /// without publishing stale occupancy when clustering resumes (#234).
    #[test]
    fn invalidated_pending_readback_does_not_publish_after_gap() {
        let mut slots = Slots::default();
        let (_a, stale_flag) = slots.arm().expect("pre-gap arm");
        slots.invalidate();
        stale_flag.store(MAP_OK, Ordering::Release);
        let mut published = ClusterOccupancy::default();
        reap_slots(&mut slots, |_| Some(occupancy(42)), &mut published);
        assert_eq!(published, ClusterOccupancy::default());
        assert!(
            slots
                .slots
                .iter()
                .all(|slot| matches!(slot, SlotState::Free)),
            "stale slot must be freed"
        );
        slots.begin_cycle();
        let (_b, fresh_flag) = slots.arm().expect("post-gap arm");
        fresh_flag.store(MAP_OK, Ordering::Release);
        reap_slots(&mut slots, |_| Some(occupancy(7)), &mut published);
        assert_eq!(published, occupancy(7));
    }

    /// One readback per frame: a second dispatch of the same frame skips.
    #[test]
    fn one_readback_is_armed_per_frame() {
        let mut slots = Slots::default();
        assert!(slots.arm().is_some());
        assert!(slots.arm().is_none(), "second dispatch of the frame skips");
        slots.begin_cycle();
        assert!(slots.arm().is_some(), "next frame arms again");
    }

    /// The byte decode is the span decode: a copied grid round-trips, and
    /// a range that is not a whole number of spans is rejected.
    #[test]
    fn the_readback_decodes_a_copied_grid() {
        let spans: Vec<ClusterSpan> = (0..CLUSTER_COUNT)
            .map(|i| ClusterSpan {
                offset: i,
                count: i % MAX_LIGHTS_PER_CLUSTER,
            })
            .collect();
        let bytes: Vec<u8> = bytemuck::cast_slice(&spans).to_vec();
        assert_eq!(
            occupancy_of_bytes(&bytes),
            Some(ClusterOccupancy::of_spans(&spans))
        );
        let short = bytes.len() - 1;
        assert_eq!(occupancy_of_bytes(&bytes[..short]), None, "partial span");
    }

    /// The occupancy math: max, mean over the whole grid and the cap buckets.
    #[test]
    fn occupancy_reports_max_mean_and_capped_clusters() {
        let span = |count| ClusterSpan { offset: 0, count };
        let mut spans = vec![span(0); CLUSTER_COUNT as usize];
        spans[0] = span(3);
        spans[7] = span(MAX_LIGHTS_PER_CLUSTER);
        spans[9] = span(MAX_LIGHTS_PER_CLUSTER);
        let occupancy = ClusterOccupancy::of_spans(&spans);
        assert_eq!(occupancy.max_per_cluster, MAX_LIGHTS_PER_CLUSTER);
        assert_eq!(occupancy.overflowed_clusters, 2);
        let total: u32 = spans.iter().map(|span| span.count).sum();
        assert_eq!(
            occupancy.mean_per_cluster,
            total as f32 / CLUSTER_COUNT as f32
        );
    }
}
