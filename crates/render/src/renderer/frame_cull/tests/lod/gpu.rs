//! CPU/GPU parity of the mesh LOD choice (#126): the GPU compaction sorts
//! the kept instances into the levels the CPU camera list orders them by,
//! frame after frame, the hysteresis state included.

use super::*;
use crate::gpu_culling::lod::{level_args_bytes, level_args_offset};
use crate::gpu_culling::{Culler, DirtyRange, LevelRanges};
use crate::mesh::LodLevel;

/// Index ranges of the parity mesh's four levels: distinct counts and
/// offsets, so the args check sees each level's own range.
const LEVELS: [LodLevel; 4] = [
    LodLevel {
        first_index: 0,
        index_count: 96,
        base_vertex: 0,
    },
    LodLevel {
        first_index: 96,
        index_count: 48,
        base_vertex: 0,
    },
    LodLevel {
        first_index: 144,
        index_count: 24,
        base_vertex: 0,
    },
    LodLevel {
        first_index: 168,
        index_count: 12,
        base_vertex: 0,
    },
];

/// `u32` words between two levels' args records.
const LEVEL_WORDS: usize = (level_args_offset(1) / 4) as usize;

/// Little-endian `u32` words of read-back `bytes`.
fn words(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("four bytes")))
        .collect()
}

/// The levels of the CPU camera list of `cull`: its slots split by the
/// per-level counts (ascending within a level, as the list orders them).
fn cpu_levels(cull: &mut FrameCull) -> Vec<Vec<u32>> {
    let list = camera_list(cull);
    let counts = cull.lod.counts.expect("the list is split");
    let mut rest = list.as_slice();
    counts
        .iter()
        .map(|&count| {
            let (level, tail) = rest.split_at(count as usize);
            rest = tail;
            level.to_vec()
        })
        .collect()
}

/// One GPU compaction of `records` (the runs `changed` written) under the
/// test camera: the sorted slots of every level's region, and the args
/// words of every level.
fn gpu_levels(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    culler: &Culler,
    records: &[PerObjectGpu],
    changed: &[DirtyRange],
) -> Option<(Vec<Vec<u32>>, Vec<u32>)> {
    culler
        .compact_changed(queue, &camera(), LEVELS[0].index_count, records, changed)
        .expect("the records fit");
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("lod parity"),
    });
    culler.record_compact(&mut encoder);
    queue.submit([encoder.finish()]);
    let args_bytes = level_args_bytes(culler.regions());
    let args = words(&crate::read_bytes_back(
        device,
        queue,
        &culler.args_buffer,
        args_bytes,
    )?);
    let slots_bytes = culler.visible_indices.size();
    let slots = words(&crate::read_bytes_back(
        device,
        queue,
        &culler.visible_indices,
        slots_bytes,
    )?);
    let region = culler.region() as usize;
    let levels = (0..culler.drawn_levels() as usize)
        .map(|level| {
            let count = args[level * LEVEL_WORDS + 1] as usize;
            let mut kept = slots[level * region..level * region + count].to_vec();
            kept.sort_unstable();
            kept
        })
        .collect();
    Some((levels, args))
}

#[test]
fn gpu_compaction_picks_the_levels_of_the_cpu_camera_list() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let gpu = (&device, &queue);
    let (mut cull, mut records) = lod_culler(4);
    let culler =
        Culler::try_new_lod(&device, records.len() as u32, 4).expect("capacity above zero");
    let ranges = LevelRanges::from_levels(&LEVELS).expect("four levels");
    culler.set_lod(cull.lod.selection, ranges);
    let Some((levels, args)) = gpu_levels(gpu, &culler, &records, &[]) else {
        return;
    };
    assert_eq!(culler.drawn_levels(), 4);
    assert_eq!(levels, cpu_levels(&mut cull));
    assert_eq!(levels, [vec![0, 4], vec![1], vec![2, 5], vec![3]]);
    for (level, range) in LEVELS.iter().enumerate() {
        let record = &args[level * LEVEL_WORDS..level * LEVEL_WORDS + 3];
        assert_eq!(
            [record[0], record[2]],
            [range.index_count, range.first_index]
        );
    }
    // Inside the band of the first boundary each slot keeps the level it
    // drew with: slot 1 level 1, slot 4 level 0, at the same distance.
    records[1] = ahead(18.2);
    records[4] = ahead(18.2);
    cull.sync_records(&records, Some(&[1, 4]));
    let moved = [
        DirtyRange { start: 1, count: 1 },
        DirtyRange { start: 4, count: 1 },
    ];
    let (levels, _) = gpu_levels(gpu, &culler, &records, &moved).expect("readback");
    assert_eq!(levels, cpu_levels(&mut cull));
    assert_eq!(levels, [vec![0, 4], vec![1], vec![2, 5], vec![3]]);
    records[1] = ahead(14.0);
    cull.sync_records(&records, Some(&[1]));
    let moved = [DirtyRange { start: 1, count: 1 }];
    let (levels, _) = gpu_levels(gpu, &culler, &records, &moved).expect("readback");
    assert_eq!(levels, cpu_levels(&mut cull), "past the band");
    assert_eq!(levels, [vec![0, 1, 4], vec![], vec![2, 5], vec![3]]);
}

#[test]
fn without_a_selection_every_kept_instance_draws_level_zero() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let (_, records) = lod_culler(4);
    let culler =
        Culler::try_new_lod(&device, records.len() as u32, 4).expect("capacity above zero");
    let ranges = LevelRanges::from_levels(&LEVELS).expect("four levels");
    culler.set_lod(LodSelection::OFF, ranges);
    let Some((levels, args)) = gpu_levels((&device, &queue), &culler, &records, &[]) else {
        return;
    };
    assert_eq!(culler.drawn_levels(), 1);
    assert_eq!(levels, [vec![0, 1, 2, 3, 4, 5]]);
    assert_eq!(
        &args[..3],
        &[LEVELS[0].index_count, 6, 0],
        "the batch's own range"
    );
}
