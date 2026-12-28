//! CPU integration tests for ornis-render.

#[path = "../../../render/benches/cull_bvh_bench/scene.rs"]
mod scene;

mod budget_proptest;
mod cull_bvh_frames;
mod cull_bvh_rebalance;
mod cull_bvh_scenes;
mod gbuffer_stream_layout;
mod ik_layout_parity;
mod scheduler_parity;
