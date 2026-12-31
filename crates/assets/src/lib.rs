//! Asset descriptions, colliders and the asset manager.
//!
//! This crate owns what every domain reads but nobody owns: the
//! serde-canonical scene/component descriptions ([`scene`]), the explicit
//! collider recipes ([`collider`]), the offline texture bake ([`bake`]), the
//! glTF→[`scene`] wiring (`import`, feature `gltf`), pluggable format
//! importers ([`importer`]), typed handles ([`handle`]), the format-neutral
//! [`AssetError`] and the asset registry ([`server`]). Baked projections stay
//! with their consumers (GPU meshes in `ornis-render`, solver bodies in
//! `ornis-physics`); this crate holds sources and identity, never copies.

#![warn(missing_docs)]

/// Offline KTX2 baking of imported textures ([`bake::BakeSettings`]).
pub mod bake;
/// Hierarchical cluster LOD of a mesh, a DAG of clusters in the manner of
/// Nanite (#385).
pub mod cluster_dag;
/// Explicit collider recipes and the mesh→collider mapping.
pub mod collider;
/// Format-neutral asset loading error.
pub mod error;
/// HDRP-style fog volumes and per-camera blending (#165).
pub mod fog_volume;
mod fog_volume_blend;
/// Typed handles ([`Handle`]) and the [`Asset`] trait.
pub mod handle;
/// IESNA LM-63 photometric profiles (IES type C).
pub mod ies;
/// glTF [`Model`](ornis_gltf::Model) → flat [`scene`] wiring.
#[cfg(feature = "gltf")]
pub mod import;
/// Format importers and the extension registry.
pub mod importer;
/// CPU material images and their scene transport.
pub mod material_images;
/// Mesh detail levels: generated (`meshopt` simplification) and authored (#126).
pub mod mesh_lod;
/// Serializable original and textured imported mesh views.
pub mod mesh_views;
/// Meshlets of a mesh's detail levels: the clusters of the shared batch's
/// culling (#235).
pub mod meshlets;
/// RON-serializable scene description types (moved from `ornis-render`).
pub mod scene;
mod scene_viewport;
/// Typed asset registry: ids, events and the reload dirty-set.
pub mod server;
#[cfg(not(feature = "gltf"))]
mod tri;
mod wire;

#[cfg(feature = "gltf")]
pub use bake::bake_model;
pub use bake::{
    BakeError, BakeOrigin, BakeSettings, BakeStats, Baked, BasisMode, EncoderSource, TimeoutCause,
    bake_texture,
};
pub use collider::{ColliderDesc, collider_for};
pub use error::AssetError;
pub use fog_volume::{
    FogEntityFilter, FogOverrides, FogParameter, FogVolumeDesc, FogVolumeMode, FogVolumeShape,
    PlacedFogVolume, blend_fog_volumes, blend_fog_volumes_in_order, collect_scene_fog_volumes,
    collect_scene_fog_volumes_into, collect_store_fog_volumes,
    collect_store_fog_volumes_filtered_into, collect_store_fog_volumes_into, sort_fog_volume_order,
};
pub use handle::{Asset, Handle};
#[cfg(feature = "gltf")]
pub use import::scene_from_model;
#[cfg(feature = "fbx")]
pub use importer::FbxImporter;
#[cfg(feature = "gltf")]
pub use importer::GltfImporter;
pub use importer::{ImportedAsset, Importer, ImporterRegistry, RonSceneImporter, SceneImport};
#[cfg(feature = "gltf")]
pub use ornis_gltf::{Model, ModelNode, ModelPrimitive, NodeIdx};
pub use scene::{
    BodyDesc, CameraDesc, CameraProjection, EntityDesc, IdAllocator, InstanceDesc, LightDesc,
    MaterialDesc, MeshDesc, ModelRef, ResourceDesc, SCENE_FORMAT_CURRENT, SCENE_FORMAT_LEGACY,
    SCENE_FORMAT_V1, SCENE_FORMAT_V2, Scene, SceneError, TransformDesc, TriIndex, Triangle,
    scene_id_from_name,
};
pub use server::{AssetEvent, AssetId, AssetKind, AssetServer, SceneLoadError, parse_scene_ron};
