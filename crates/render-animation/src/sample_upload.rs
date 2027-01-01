//! Reused GPU buffers for the clip sample pass.
//!
//! The five storage buffers grow when a frame needs more words. Root records
//! carry this frame's playback cursors, so the roots buffer is written whole
//! once per frame; the library is written only when its table allocation
//! changed, which keeps the clip tables and rest poses on the GPU across
//! cursor-only frames.

use std::sync::Arc;

/// Reused sample buffers. Grown when a frame needs more words, never
/// recreated just because another frame arrived.
#[derive(Default)]
pub(crate) struct SampleUploadCache {
    roots: Option<(wgpu::Buffer, u32)>,
    library: Option<(wgpu::Buffer, u32)>,
    scratch: Option<(wgpu::Buffer, u32)>,
    locals: Option<(wgpu::Buffer, u32)>,
    anim: Option<(wgpu::Buffer, u32)>,
    /// Library table last written into `library`. The scene shares the same
    /// handle across cursor-only frames, so a pointer match means the GPU
    /// already holds these tables.
    library_written: Option<Arc<[u32]>>,
    /// Cached bind group keyed by the five buffer handles.
    bind: Option<(SampleBindKey, wgpu::BindGroup)>,
}

/// Buffer handles a cached sample bind group was created for.
struct SampleBindKey {
    roots: wgpu::Buffer,
    library: wgpu::Buffer,
    scratch: wgpu::Buffer,
    locals: wgpu::Buffer,
    anim: wgpu::Buffer,
}

impl SampleBindKey {
    fn new(buffers: &crate::sample::SampleBuffers) -> Self {
        Self {
            roots: buffers.roots.clone(),
            library: buffers.library.clone(),
            scratch: buffers.scratch.clone(),
            locals: buffers.locals.clone(),
            anim: buffers.anim.clone(),
        }
    }

    fn matches(&self, buffers: &crate::sample::SampleBuffers) -> bool {
        self.roots == buffers.roots
            && self.library == buffers.library
            && self.scratch == buffers.scratch
            && self.locals == buffers.locals
            && self.anim == buffers.anim
    }
}

/// Uploads `scene` into reused buffers.
pub(crate) fn upload_cached(
    cache: &mut SampleUploadCache,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &ornis_animation::SampleScene,
) -> Option<crate::sample::SampleBuffers> {
    if scene.roots.is_empty() {
        return None;
    }
    let roots = upload_roots(device, queue, scene, cache);
    let library = reuse_library(device, queue, scene, cache);
    let scratch = reuse_empty(
        device,
        "sample scratch",
        scene.scratch_words.max(1),
        &mut cache.scratch,
    );
    let locals = reuse_empty(
        device,
        "sample locals",
        scene.locals_words.max(1),
        &mut cache.locals,
    );
    let anim = reuse_empty(
        device,
        "sample anim rotations",
        scene.anim_words.max(1),
        &mut cache.anim,
    );
    Some(crate::sample::SampleBuffers {
        roots,
        library,
        scratch,
        locals,
        anim,
        root_count: (scene.roots.len() as u32) / ornis_animation::SAMPLE_ROOT_WORDS,
        slices: Arc::clone(&scene.slices),
    })
}

/// Returns the cached bind group for `buffers`, creating it on a new buffer set.
pub(crate) fn bind_group_cached(
    cache: &mut SampleUploadCache,
    buffers: &crate::sample::SampleBuffers,
    create: impl FnOnce() -> wgpu::BindGroup,
) -> wgpu::BindGroup {
    if let Some((key, bind)) = cache.bind.as_ref()
        && key.matches(buffers)
    {
        return bind.clone();
    }
    let bind = create();
    cache.bind = Some((SampleBindKey::new(buffers), bind.clone()));
    bind
}

/// Writes the root records of this frame: their playback cursors change on
/// every playing frame, so the whole block is one write instead of a scan
/// for changed words across every record.
fn upload_roots(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &ornis_animation::SampleScene,
    cache: &mut SampleUploadCache,
) -> wgpu::Buffer {
    let need = scene.roots.len().max(1) as u32;
    let buffer = cached_buffer(device, "sample roots", need, false, &mut cache.roots);
    queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&scene.roots));
    buffer
}

fn reuse_empty(
    device: &wgpu::Device,
    label: &str,
    words: u32,
    slot: &mut Option<(wgpu::Buffer, u32)>,
) -> wgpu::Buffer {
    cached_buffer(device, label, words.max(1), true, slot)
}

fn cached_buffer(
    device: &wgpu::Device,
    label: &str,
    words: u32,
    readback: bool,
    slot: &mut Option<(wgpu::Buffer, u32)>,
) -> wgpu::Buffer {
    if let Some((buffer, capacity)) = slot
        && *capacity >= words
    {
        return buffer.clone();
    }
    let buffer = empty_words(device, label, words, readback);
    *slot = Some((buffer.clone(), words));
    buffer
}

/// Writes the flattened library when this frame carries new tables.
fn reuse_library(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &ornis_animation::SampleScene,
    cache: &mut SampleUploadCache,
) -> wgpu::Buffer {
    let need = scene.library.len().max(1) as u32;
    // A grown buffer is empty. Every table must be rewritten even when the
    // clip set itself did not change, or every root samples a zero pose.
    let grew = cache
        .library
        .as_ref()
        .is_none_or(|(_, capacity)| *capacity < need);
    let buffer = cached_buffer(device, "sample library", need, false, &mut cache.library);
    let current = !grew
        && cache
            .library_written
            .as_ref()
            .is_some_and(|written| Arc::ptr_eq(written, &scene.library));
    if !current {
        if !scene.library.is_empty() {
            queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&scene.library));
        }
        cache.library_written = Some(Arc::clone(&scene.library));
    }
    buffer
}

fn empty_words(device: &wgpu::Device, label: &str, words: u32, readback: bool) -> wgpu::Buffer {
    let mut usage =
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    if readback {
        usage |= wgpu::BufferUsages::COPY_SRC;
    }
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: u64::from(words) * WORD_BYTES,
        usage,
        mapped_at_creation: false,
    })
}

const WORD_BYTES: u64 = 4;
