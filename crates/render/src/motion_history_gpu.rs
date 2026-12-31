//! Temporal-history gate for the indirect path (review #100): the
//! records the GPU culler compacts must carry the previous frame's
//! transform and the per-instance motion-validity flag, so the g-buffer
//! motion vectors stay meaningful. The gate drives the real submit
//! system over two frames with a moved entity and inspects both the
//! built records and the compacted GPU batch. The gates of the resident
//! culler (#127: the records read in place, skipped presents, a
//! per-object buffer growth) and of an indirect opt-out (#362) drive the
//! same scene.
#![cfg(test)]
use super::{read_lock, test_util};
use crate::gpu_culling::{Culler, INDIRECT_ARGS_WORD_COUNT};
use crate::gpu_resources::{
    GpuCustomMeshes, GpuDevice, GpuFrameState, GpuQueue, GpuSurfaceState, RenderSubmit,
};
use crate::renderer::{PerObjectGpu, Renderer3D};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::units::{Clamped01, PositiveF32, UnitQuat};
use ornis_core::{Entity, SmartStore, System};

/// Frame size of the headless history gate (the camera aspect follows).
const GATE_SIZE: (u32, u32) = (320, 180);
/// World position of the sphere that moves between the two frames.
const MOVED_FROM: [f32; 3] = [0.0, 0.0, 0.0];
/// World position the moving sphere reaches in the second frame.
const MOVED_TO: [f32; 3] = [0.6, 0.0, 0.2];
/// World position of the sphere that never moves.
const STATIC_AT: [f32; 3] = [2.5, 0.5, -1.0];
/// Where the otherwise static sphere moves in the skipped-present frames.
const STATIC_TO: [f32; 3] = [2.1, 0.4, -0.6];
/// Tolerance of the world-position comparison (float round-trip).
const POSITION_EPSILON: f32 = 1e-5;
/// Index count of the indirect submit (the culler only rewrites the
/// instance count).
const INDEX_COUNT: u32 = 42;

/// Spheres added behind the camera to grow the per-object buffer past its
/// initial 256 records.
const GROWTH_SPHERES: usize = 300;
/// Depth of the growth row: behind the camera, so the compaction culls it.
const GROWTH_Z: f32 = 40.0;

/// The records of the two-frame scene: the records built in each frame
/// and the compacted GPU batch of the second one.
struct HistoryProbe {
    /// Records built in the first frame (the entity is seen for the
    /// first time — no history yet).
    staged_first: Vec<PerObjectGpu>,
    /// Records built in the second frame (the sphere moved).
    staged_second: Vec<PerObjectGpu>,
    /// Records of the compacted GPU batch of the second frame.
    compacted: Vec<PerObjectGpu>,
}

/// The world transform of a unit sphere at `position`.
fn transform_of(position: [f32; 3]) -> TransformDesc {
    TransformDesc {
        translation: glam::Vec3::from(position),
        rotation: UnitQuat::IDENTITY,
        scale: glam::Vec3::splat(1.0),
    }
}

/// Inserts a unit sphere with a material at `position`; returns the
/// entity (the history gate moves it between the two frames).
fn insert_sphere(store: &mut SmartStore, position: [f32; 3]) -> Entity {
    let entity = store.create_entity();
    store.insert(entity, transform_of(position));
    store.insert(
        entity,
        MeshDesc::Sphere {
            radius: PositiveF32::expect_valid(1.0),
            segments: 16,
            rings: 12,
        },
    );
    store.insert(
        entity,
        MaterialDesc::Dielectric {
            base_color: [0.8, 0.8, 0.8],
            roughness: Clamped01::new(0.5),
            emission: [0.0, 0.0, 0.0],
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
    entity
}

/// The engine with the two-sphere scene and an armed indirect renderer;
/// returns it together with the entity that moves between the frames and
/// the one standing at [`STATIC_AT`].
fn history_engine(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (ornis_core::Engine, Entity, Entity) {
    let mut engine = ornis_core::Engine::new();
    let (moved, still) = {
        let store = engine.world_mut().store_mut().expect("scene store");
        let moved = insert_sphere(store, MOVED_FROM);
        (moved, insert_sphere(store, STATIC_AT))
    };
    let surface = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        width: GATE_SIZE.0,
        height: GATE_SIZE.1,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let renderer = Renderer3D::new(device, &surface, 1);
    renderer.set_indirect_draw(true);
    let world = engine.world_mut();
    world.insert(std::sync::Mutex::new(
        crate::camera::OrbitCamera::looking_at(
            glam::Vec3::new(0.0, 2.5, 9.0),
            glam::Vec3::new(0.5, 0.0, 0.0),
        ),
    ));
    world.insert(crate::extraction::RenderLights::default());
    world.insert(GpuDevice(device.clone()));
    world.insert(GpuQueue(queue.clone()));
    world.insert(GpuSurfaceState {
        size: GATE_SIZE,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
    });
    world.insert(std::sync::Mutex::new(GpuFrameState {
        renderer,
        frame3d: crate::frame_exec::RenderFrame3D::new(
            wgpu::TextureFormat::Rgba8UnormSrgb,
            GATE_SIZE,
        ),
    }));
    world.insert(GpuCustomMeshes::default());
    (engine, moved, still)
}

/// [`history_engine`] past two armed, compacted frames: the first
/// appearance settles one frame later (its history), so the next frame
/// of a still scene has no dirty run.
fn settled_engine(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (ornis_core::Engine, Entity, Entity) {
    let settled = history_engine(device, queue);
    for _ in 0..2 {
        submit_and_stage(&settled.0);
        compact_indirect_batch(&settled.0, device, queue);
    }
    settled
}

/// Moves an entity to `position` (the transform lane is replaced, so the
/// next frame extracts a different world transform).
fn move_entity(engine: &mut ornis_core::Engine, entity: Entity, position: [f32; 3]) {
    let store = engine.world_mut().store_mut().expect("scene store");
    store.insert(entity, transform_of(position));
}

/// Runs `f` on the engine's renderer (under the frame-state lock).
fn with_renderer<R>(engine: &ornis_core::Engine, f: impl FnOnce(&Renderer3D) -> R) -> R {
    let frame = engine
        .world()
        .resources()
        .get::<std::sync::Mutex<GpuFrameState>>()
        .expect("frame state resource");
    let frame = frame
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    f(&frame.renderer)
}

/// Runs the real submit system and returns a copy of the records it built
/// (and wrote into the per-object buffer the culler reads), after checking
/// that it staged the indirect batch over all of them.
fn submit_and_stage(engine: &ornis_core::Engine) -> Vec<PerObjectGpu> {
    RenderSubmit.run(engine.world().resources());
    with_renderer(engine, |renderer| {
        let records = renderer.cached_records(usize::MAX);
        let staged = read_lock(&renderer.staged_batch);
        let (_, count) = staged.as_ref().expect("batch staged by the submit");
        assert_eq!(*count as usize, records.len(), "every record is a sphere");
        records
    })
}

/// Panics unless the renderer's culler reads the live per-object buffer.
fn assert_culler_reads_the_records(engine: &ornis_core::Engine) {
    with_renderer(engine, |renderer| {
        let culler = read_lock(&renderer.culler);
        let culler = culler.as_ref().expect("culler built");
        assert!(
            culler.src_buffer == *read_lock(&renderer.per_object_buffer),
            "the culler must read the per-object buffer, not a copy"
        );
    });
}

/// Prepares the staged batch, dispatches the compaction and returns the
/// compacted records of the visible instances.
fn compact_indirect_batch(
    engine: &ornis_core::Engine,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<PerObjectGpu> {
    with_renderer(engine, |renderer| {
        let mesh = crate::mesh::create_sphere(device, 1.0, 8, 6);
        renderer.prepare_indirect_batch(device, queue, INDEX_COUNT, &mesh);
        assert!(
            renderer.indirect_batch_ready(),
            "the indirect batch must be armed after the prepare"
        );
        let culler = read_lock(&renderer.culler);
        let culler = culler.as_ref().expect("culler built");
        test_util::dispatch_culler(device, queue, culler);
        let visible = args_words(device, queue, culler)[1] as usize;
        compacted_records(device, queue, culler, visible)
    })
}

/// The indirect-args words of the culler (index count, instance count,
/// first index, base vertex, first instance).
fn args_words(device: &wgpu::Device, queue: &wgpu::Queue, culler: &Culler) -> Vec<u32> {
    let raw = crate::read_bytes_back(
        device,
        queue,
        &culler.args_buffer,
        INDIRECT_ARGS_WORD_COUNT as u64 * 4,
    )
    .expect("indirect args readback");
    raw.chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("four-byte word")))
        .collect()
}

/// The compacted records of the culler's dense destination buffer.
fn compacted_records(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    culler: &Culler,
    visible: usize,
) -> Vec<PerObjectGpu> {
    let raw = crate::read_bytes_back(
        device,
        queue,
        &culler.visible_indices,
        (visible * std::mem::size_of::<u32>()) as u64,
    )
    .expect("index readback");
    let indices: Vec<u32> = raw
        .chunks_exact(std::mem::size_of::<u32>())
        .map(|word| u32::from_le_bytes(word.try_into().expect("four-byte index")))
        .collect();
    let source =
        crate::read_bytes_back(device, queue, &culler.src_buffer, culler.src_buffer.size())
            .expect("source readback");
    let records: &[PerObjectGpu] = bytemuck::cast_slice(&source);
    indices
        .iter()
        .map(|index| records[*index as usize])
        .collect()
}

/// The record of the instance standing at `position`.
fn record_at(records: &[PerObjectGpu], position: [f32; 3]) -> PerObjectGpu {
    records
        .iter()
        .find(|record| {
            let translation = [record.model[3][0], record.model[3][1], record.model[3][2]];
            (translation[0] - position[0]).abs() < POSITION_EPSILON
                && (translation[1] - position[1]).abs() < POSITION_EPSILON
                && (translation[2] - position[2]).abs() < POSITION_EPSILON
        })
        .copied()
        .expect("the instance is staged")
}

/// Drives the two-frame scene: the first frame sees the entity for the
/// first time, the second one finds it moved, and the second frame is
/// compacted on the GPU.
fn run_history_probe(device: &wgpu::Device, queue: &wgpu::Queue) -> HistoryProbe {
    let (mut engine, moved, _) = history_engine(device, queue);
    let staged_first = submit_and_stage(&engine);
    move_entity(&mut engine, moved, MOVED_TO);
    let staged_second = submit_and_stage(&engine);
    let compacted = compact_indirect_batch(&engine, device, queue);
    HistoryProbe {
        staged_first,
        staged_second,
        compacted,
    }
}

/// Review #100: the records the submit system stages for the indirect
/// culler must carry the previous frame's transform and the motion
/// validity of the entity history. The first frame has no history (the
/// motion is invalid), the second one keeps the transform of the first
/// frame (the motion is valid). Fails if the staging path drops the
/// history (`previous_model = model`, a constant `motion_valid`) or if
/// the records are rebuilt by
/// [`convert_instances`](crate::gpu_culling::convert_instances), which
/// knows nothing about the entity history.
#[test]
fn indirect_staging_keeps_the_temporal_history() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let probe = run_history_probe(&device, &queue);
    let moved_first = record_at(&probe.staged_first, MOVED_FROM);
    assert_eq!(
        moved_first.motion_valid, 0,
        "the first frame has no motion history"
    );
    assert_eq!(
        moved_first.previous_model, moved_first.model,
        "without history the previous transform falls back to the current one"
    );
    let moved_second = record_at(&probe.staged_second, MOVED_TO);
    assert_ne!(
        moved_second.model, moved_first.model,
        "the entity really moved between the frames"
    );
    assert_eq!(
        moved_second.previous_model, moved_first.model,
        "the staged record must keep the previous frame's transform"
    );
    assert_eq!(
        moved_second.motion_valid, 1,
        "a known entity has a valid motion history"
    );
    // The static sphere keeps its own transform as the previous one and
    // carries a valid motion flag as well — the flag is what the
    // temporal pass reads, the transform alone would not catch a
    // dropped flag.
    let static_second = record_at(&probe.staged_second, STATIC_AT);
    assert_eq!(
        static_second.previous_model, static_second.model,
        "a sphere that did not move keeps its transform"
    );
    assert_eq!(
        static_second.motion_valid, 1,
        "a sphere that did not move still has a valid motion history"
    );
    // The compacted GPU batch carries the same history: the compute
    // pass copies the whole record.
    let moved_compacted = record_at(&probe.compacted, MOVED_TO);
    assert_eq!(
        moved_compacted.previous_model, moved_first.model,
        "the compacted batch must keep the previous frame's transform"
    );
    assert_eq!(
        moved_compacted.motion_valid, 1,
        "the compacted batch must keep the motion validity"
    );
}

/// #127: the culler compacts the per-object buffer in place, so a move
/// reaches the compaction through the record build's own write — and so
/// do the moves of frames whose present was skipped (staged, never
/// compacted): the buffer holds every frame's writes, nothing has to fold
/// them into the next batch. Without the shared buffer the culler would
/// keep both spheres where they stood.
#[test]
fn the_resident_culler_compacts_the_written_records() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let (mut engine, moved, still) = settled_engine(&device, &queue);
    assert_culler_reads_the_records(&engine);
    move_entity(&mut engine, moved, MOVED_TO);
    submit_and_stage(&engine);
    let compacted = compact_indirect_batch(&engine, &device, &queue);
    record_at(&compacted, MOVED_TO);
    record_at(&compacted, STATIC_AT);
    move_entity(&mut engine, still, STATIC_TO);
    for _ in 0..3 {
        submit_and_stage(&engine);
    }
    let compacted = compact_indirect_batch(&engine, &device, &queue);
    record_at(&compacted, MOVED_TO);
    record_at(&compacted, STATIC_TO);
}

/// #127: a growth of the per-object buffer replaces the buffer the culler
/// reads, so it must take the culler with it: the next prepare builds a
/// culler over the new buffer, whose compaction finds the sphere moved in
/// the growth frame. A culler kept over the old (destroyed) buffer would
/// fail the bind or compact stale records.
#[test]
fn a_per_object_growth_rebuilds_the_culler_over_the_new_buffer() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let (mut engine, moved, _) = settled_engine(&device, &queue);
    {
        let store = engine.world_mut().store_mut().expect("scene store");
        for index in 0..GROWTH_SPHERES {
            insert_sphere(store, [index as f32, 0.0, GROWTH_Z]);
        }
    }
    move_entity(&mut engine, moved, MOVED_TO);
    let records = submit_and_stage(&engine);
    assert_eq!(records.len(), GROWTH_SPHERES + 2);
    let compacted = compact_indirect_batch(&engine, &device, &queue);
    assert_culler_reads_the_records(&engine);
    record_at(&compacted, MOVED_TO);
    record_at(&compacted, STATIC_AT);
}

/// #362: frames drawn with indirect opted out never stage a batch, yet
/// opting back in must find what they changed. The sphere moves while
/// indirect is off; two frames settle its record (the move, then the
/// history refresh). Back on, the first frame is static, and its
/// compaction must still find the sphere where it moved — the culler
/// reads the per-object buffer those frames wrote.
#[test]
fn opting_back_into_indirect_uploads_what_changed_while_out() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let (mut engine, moved, _) = settled_engine(&device, &queue);
    with_renderer(&engine, |renderer| renderer.set_indirect_draw(false));
    move_entity(&mut engine, moved, MOVED_TO);
    for _ in 0..2 {
        RenderSubmit.run(engine.world().resources());
        with_renderer(&engine, |renderer| {
            let mesh = crate::mesh::create_sphere(&device, 1.0, 8, 6);
            renderer.prepare_indirect_batch(&device, &queue, INDEX_COUNT, &mesh);
        });
    }
    with_renderer(&engine, |renderer| renderer.set_indirect_draw(true));
    submit_and_stage(&engine);
    let compacted = compact_indirect_batch(&engine, &device, &queue);
    record_at(&compacted, MOVED_TO);
    record_at(&compacted, STATIC_AT);
}
