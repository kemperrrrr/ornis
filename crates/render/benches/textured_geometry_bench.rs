//! Static-scene cost of textured custom-mesh extraction.
//!
//! The hit path reuses converted vertices. The miss path converts them again.
//!
//! Run: `cargo bench -p ornis-render --bench textured_geometry_bench`.

use criterion::BatchSize;
use criterion::Criterion;
use criterion::criterion_group;
use criterion::criterion_main;
use ornis_assets::scene::MaterialDesc;
use ornis_assets::scene::MeshDesc;
use ornis_assets::scene::TransformDesc;
use ornis_core::Engine;
use ornis_core::units::Clamped01;
use ornis_render::extraction::TexturedGeometryCache;
use ornis_render::extraction::extract_textured_cached;

/// Vertices along one edge of the grid. 128² is a static scene large enough
/// to show the cache without a million-vertex allocation in every sample.
const GRID_EDGE: usize = 128;
const BASE_RED: f32 = 0.8;
const BASE_GREEN: f32 = 0.2;
const BASE_BLUE: f32 = 0.2;
const ROUGHNESS: f32 = 0.4;
const SAMPLE_COUNT: usize = 20;

fn grid_mesh() -> MeshDesc {
    let mut positions = Vec::with_capacity(GRID_EDGE * GRID_EDGE);
    for y in 0..GRID_EDGE {
        for x in 0..GRID_EDGE {
            positions.push([x as f32, 0.0, y as f32]);
        }
    }
    let mut indices = Vec::new();
    for y in 0..GRID_EDGE - 1 {
        for x in 0..GRID_EDGE - 1 {
            let i = (y * GRID_EDGE + x) as u32;
            let row = GRID_EDGE as u32;
            indices.extend([i, i + 1, i + row, i + 1, i + row + 1, i + row]);
        }
    }
    MeshDesc::Custom { positions, indices }
}

fn material() -> MaterialDesc {
    MaterialDesc::Dielectric {
        base_color: [BASE_RED, BASE_GREEN, BASE_BLUE],
        roughness: Clamped01::new(ROUGHNESS),
        emission: [0.0, 0.0, 0.0],
        metallic: ornis_core::Metallic::new(0.0),
    }
}

fn scene() -> Engine {
    let mut engine = Engine::new();
    if let Some(store) = engine.world_mut().store_mut() {
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        store.insert(entity, grid_mesh());
        store.insert(entity, material());
    }
    engine
}

// qual:allow(iosp) reason: "the bench wires one static scene into two criterion measurements"
fn bench_static_geometry(c: &mut Criterion) {
    let mut group = c.benchmark_group("textured_geometry");
    group.sample_size(SAMPLE_COUNT);
    let engine = scene();
    let mut cache = TexturedGeometryCache::default();
    if let Some(store) = engine.world().store() {
        let _ = extract_textured_cached(store, &mut cache);
    }
    group.bench_function("static_hit", |b| {
        b.iter(|| {
            if let Some(store) = engine.world().store() {
                std::hint::black_box(extract_textured_cached(store, &mut cache));
            }
        });
    });
    group.bench_function("rebuild", |b| {
        b.iter_batched(
            TexturedGeometryCache::default,
            |mut cache| {
                if let Some(store) = engine.world().store() {
                    std::hint::black_box(extract_textured_cached(store, &mut cache));
                }
            },
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_static_geometry);
criterion_main!(benches);
