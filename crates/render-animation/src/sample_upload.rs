//! Reused GPU buffers for the clip sample pass.
//!
//! The five storage buffers grow when a frame needs more words. Clip
//! tables are rewritten only when they differ from the previous upload.

/// Reused sample buffers. Grown when a frame needs more words, never
/// recreated just because another frame arrived.
#[derive(Default)]
pub(crate) struct SampleUploadCache {
    roots: Option<(wgpu::Buffer, u32)>,
    library: Option<(wgpu::Buffer, u32)>,
    scratch: Option<(wgpu::Buffer, u32)>,
    locals: Option<(wgpu::Buffer, u32)>,
    anim: Option<(wgpu::Buffer, u32)>,
    /// Clip-table words last written into `library`, excluding the header.
    clips: Vec<u32>,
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
    let roots = reuse_words(
        device,
        queue,
        "sample roots",
        &scene.roots,
        false,
        &mut cache.roots,
    );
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
        slices: scene.slices.clone(),
    })
}

fn reuse_words(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    words: &[u32],
    readback: bool,
    slot: &mut Option<(wgpu::Buffer, u32)>,
) -> wgpu::Buffer {
    let need = words.len().max(1) as u32;
    let buffer = cached_buffer(device, label, need, readback, slot);
    if !words.is_empty() {
        queue.write_buffer(&buffer, 0, bytemuck::cast_slice(words));
    }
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

/// Writes the flattened library, skipping the clip tables when they match
/// the previous upload.
fn reuse_library(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &ornis_animation::SampleScene,
    cache: &mut SampleUploadCache,
) -> wgpu::Buffer {
    let need = scene.library.len().max(1) as u32;
    // A grown buffer is empty. Clip tables must be rewritten even when the
    // clip set itself did not change, or every root samples a zero pose.
    let grew = cache
        .library
        .as_ref()
        .is_none_or(|(_, capacity)| *capacity < need);
    let buffer = cached_buffer(device, "sample library", need, false, &mut cache.library);
    let header = ornis_animation::SAMPLE_LIB_HEADER_WORDS as usize;
    let clip_end = (scene.clip_words as usize).min(scene.library.len());
    let clips = if clip_end > header {
        &scene.library[header..clip_end]
    } else {
        &[]
    };
    if grew || cache.clips != clips {
        if !scene.library.is_empty() {
            queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&scene.library));
        }
        cache.clips = clips.to_vec();
        return buffer;
    }
    if scene.library.len() >= header {
        queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&scene.library[..header]));
    }
    if clip_end < scene.library.len() {
        let tail = &scene.library[clip_end..];
        queue.write_buffer(
            &buffer,
            u64::from(scene.clip_words) * WORD_BYTES,
            bytemuck::cast_slice(tail),
        );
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
