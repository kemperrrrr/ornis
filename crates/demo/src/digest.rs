//! Canonical world-state digest (FNV-1a 64) for demo verification.
//!
//! The stream is little-endian and fixed by this module, not by
//! `std::hash`: `DefaultHasher` is explicitly not a stable format
//! (`docs/networking-design.md` §4.2). Every entity is visited once in
//! `(id, generation)` order and every registered component present on that
//! entity contributes its registry name and canonical payload in sorted
//! component-name order (so registration order and unused registered
//! components do not change the digest):
//!
//! * components with a JSON form write their compact `serde_json` bytes
//!   (object keys sorted, floats shortest-round-trip);
//! * components registered with a hand-written field surface write each
//!   addressable field's JSON value instead, so solver state is covered
//!   without inventing a second reflection model;
//! * a component that yields neither contributes its name only.
//!
//! Not covered (documented limits, not silent): singleton resources, the
//! entity allocator table, and entities that carry no registered component.
//! The digest detects simulation desync; it is not an anti-cheat measure.

use ornis_core::{ComponentMeta, ComponentRegistry, Entity, FieldPath, SmartStore};

/// FNV-1a 64 offset basis from the specification.
pub const FNV_OFFSET_BASIS: u64 = 14_695_981_039_346_656_037;
/// FNV-1a 64 prime from the specification.
pub const FNV_PRIME: u64 = 1_099_511_628_211;

/// Version of the digest byte stream. Bump when the composition changes so
/// old demo checksums cannot silently compare equal against a new stream.
const DIGEST_STREAM_VERSION: u32 = 1;

/// Stream marker: the component payload is canonical JSON.
const PAYLOAD_JSON: u8 = 0;
/// Stream marker: the component is present but has no payload.
const PAYLOAD_NONE: u8 = 1;
/// Stream marker: the payload is the addressable field surface.
const PAYLOAD_FIELDS: u8 = 2;
/// Stream marker: the payload could not be hashed.
const PAYLOAD_UNHASHABLE: u8 = 3;

/// Streaming FNV-1a 64 hasher over an explicit little-endian byte stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fnv1a64(u64);

impl Default for Fnv1a64 {
    fn default() -> Self {
        Self::new()
    }
}

impl Fnv1a64 {
    /// Starts a fresh hasher at the FNV offset basis.
    pub fn new() -> Self {
        Self(FNV_OFFSET_BASIS)
    }

    /// Hashes raw bytes.
    pub fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }

    /// Hashes one byte.
    pub fn write_u8(&mut self, value: u8) {
        self.write(&[value]);
    }

    /// Hashes a little-endian `u32`.
    pub fn write_u32(&mut self, value: u32) {
        self.write(&value.to_le_bytes());
    }

    /// Hashes a little-endian `u64`.
    pub fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }

    /// Hashes a length prefix (little-endian `u64`, so the encoding is
    /// independent of the host's `usize`).
    pub fn write_len(&mut self, len: usize) {
        self.write_u64(len as u64);
    }

    /// Hashes an `f32` by its bits after folding `-0.0` into `+0.0`
    /// (the only canonicalisation the design allows; NaN is written
    /// deterministically by its bits).
    pub fn write_f32(&mut self, value: f32) {
        let bits = if value == 0.0 { 0 } else { value.to_bits() };
        self.write_u32(bits);
    }

    /// Hashes a length-prefixed UTF-8 string.
    pub fn write_str(&mut self, value: &str) {
        self.write_len(value.len());
        self.write(value.as_bytes());
    }

    /// Final digest.
    pub fn finish(self) -> u64 {
        self.0
    }
}

/// Digest of the current world state, without tick or input.
///
/// Two worlds produce the same digest exactly when their registered
/// component state is equal (see the module docs for the covered subset).
pub fn digest_world(store: &SmartStore, registry: &ComponentRegistry) -> u64 {
    let mut hasher = Fnv1a64::new();
    hasher.write_u32(DIGEST_STREAM_VERSION);
    hash_world(&mut hasher, store, registry);
    hasher.finish()
}

/// Digest of one tick: stream version, tick number, the canonical input
/// bundle and the resulting world state.
pub fn digest_tick(
    store: &SmartStore,
    registry: &ComponentRegistry,
    tick: u64,
    input: &crate::InputBundle,
) -> u64 {
    let mut hasher = Fnv1a64::new();
    hasher.write_u32(DIGEST_STREAM_VERSION);
    hasher.write_u64(tick);
    input.hash_into(&mut hasher);
    hash_world(&mut hasher, store, registry);
    hasher.finish()
}

/// Hashes every present registered component of every reachable entity in
/// canonical `(entity, component_name)` order.
fn hash_world(hasher: &mut Fnv1a64, store: &SmartStore, registry: &ComponentRegistry) {
    let mut metas: Vec<&ComponentMeta> = registry.iter().collect();
    metas.sort_unstable_by_key(|meta| meta.name());

    let mut entities = Vec::new();
    for meta in &metas {
        meta.visit_entities(store, &mut |entity| entities.push(entity));
    }
    entities.sort_unstable();
    entities.dedup();
    hasher.write_len(entities.len());
    for entity in entities {
        hasher.write_u32(entity.id());
        hasher.write_u32(entity.generation());
        let present: Vec<&ComponentMeta> = metas
            .iter()
            .copied()
            .filter(|meta| meta.contains(store, entity))
            .collect();
        hasher.write_len(present.len());
        for meta in present {
            hash_component(hasher, meta, store, entity);
        }
    }
}

/// Hashes one present component: registry name and payload.
fn hash_component(hasher: &mut Fnv1a64, meta: &ComponentMeta, store: &SmartStore, entity: Entity) {
    hasher.write_str(meta.name());
    match meta.get_json(store, entity) {
        Ok(Some(value)) => hash_json(hasher, &value),
        Ok(None) => hasher.write_u8(PAYLOAD_NONE),
        // Field-surface components (solver state) have no whole-value JSON:
        // hash their addressable fields instead of dropping the payload.
        Err(_) => hash_fields(hasher, meta, store, entity),
    }
}

/// Hashes the addressable field surface of one component instance.
fn hash_fields(hasher: &mut Fnv1a64, meta: &ComponentMeta, store: &SmartStore, entity: Entity) {
    hasher.write_u8(PAYLOAD_FIELDS);
    hasher.write_len(meta.fields().len());
    for field in meta.fields() {
        hash_field(hasher, meta, store, entity, field.path);
    }
    hasher.write_len(meta.variants().len());
    for variant in meta.variants() {
        hasher.write_str(variant.path);
        hasher.write_len(variant.fields.len());
        for field in variant.fields {
            hash_field(hasher, meta, store, entity, field.path);
        }
    }
}

/// Hashes one field path and its JSON value.
fn hash_field(
    hasher: &mut Fnv1a64,
    meta: &ComponentMeta,
    store: &SmartStore,
    entity: Entity,
    path: &'static str,
) {
    hasher.write_str(path);
    match meta.get_field(store, entity, &FieldPath::from_static(path)) {
        Ok(Some(value)) => hash_json(hasher, &value),
        Ok(None) => hasher.write_u8(PAYLOAD_NONE),
        Err(_) => hasher.write_u8(PAYLOAD_UNHASHABLE),
    }
}

/// Hashes a JSON value through its compact canonical bytes.
fn hash_json(hasher: &mut Fnv1a64, value: &serde_json::Value) {
    match serde_json::to_vec(value) {
        Ok(bytes) => {
            hasher.write_u8(PAYLOAD_JSON);
            hasher.write_len(bytes.len());
            hasher.write(&bytes);
        }
        Err(_) => hasher.write_u8(PAYLOAD_UNHASHABLE),
    }
}
