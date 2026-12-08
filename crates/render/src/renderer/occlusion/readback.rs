//! Test-only readbacks of the Hi-Z pass: the four list lengths
//! ([`OcclusionCounts`], #233) and a whole-frame snapshot
//! ([`OcclusionSnapshot`]: depth, pyramid, lists) that the parity test
//! checks against the CPU reference (#160).

use super::super::Renderer3D;
use super::layout::{HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, PHASE_ARGS_BYTES};

/// Bytes of one `u32` / `f32` word.
const WORD: usize = std::mem::size_of::<u32>();

/// One frame's occlusion list lengths, read back from the GPU.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OcclusionCounts {
    /// Candidates the first phase kept (drawn by the first g-buffer pass).
    pub early: u32,
    /// Candidates the first phase deferred to the second.
    pub deferred: u32,
    /// Deferred candidates the second phase kept (drawn by the second pass).
    pub late: u32,
    /// Deferred candidates the second phase culled: hidden by this frame's
    /// early geometry.
    pub culled: u32,
}

/// One frame's Hi-Z state, read back from the GPU after the frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OcclusionSnapshot {
    /// Width and height of the depth (the renderer's size).
    pub size: (u32, u32),
    /// The g-buffer depth at the end of the frame, row-major: the first
    /// pass's depth the pyramid was built from, plus the late draws.
    pub depth: Vec<f32>,
    /// The pyramid the second phase tested against, level after level.
    pub pyramid: Vec<f32>,
    /// Source indices the first phase kept.
    pub early: Vec<u32>,
    /// Source indices the first phase deferred.
    pub deferred: Vec<u32>,
    /// Deferred indices the second phase kept.
    pub late: Vec<u32>,
    /// Deferred indices the second phase culled.
    pub hidden: Vec<u32>,
}

/// The native-endian words of `bytes`, each through `word`.
fn words<T>(bytes: &[u8], word: fn([u8; WORD]) -> T) -> Vec<T> {
    bytes
        .chunks_exact(WORD)
        .filter_map(|chunk| chunk.try_into().ok().map(word))
        .collect()
}

/// The first `count` `u32`s of `buffer`.
fn read_u32s(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    buffer: &wgpu::Buffer,
    count: u32,
) -> Option<Vec<u32>> {
    let bytes = u64::from(count) * WORD as u64;
    let raw = crate::read_bytes_back(device, queue, buffer, bytes)?;
    Some(words(&raw, u32::from_ne_bytes))
}

/// Every depth of the single-sample `Depth32Float` `texture`, row-major.
fn read_depth(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    texture: &wgpu::Texture,
) -> Option<Vec<f32>> {
    let (width, height) = (texture.width(), texture.height());
    let row = (width * WORD as u32).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("occlusion depth readback"),
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("occlusion depth readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::DepthOnly,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(height),
            },
        },
        texture.size(),
    );
    queue.submit(std::iter::once(encoder.finish()));
    let raw = crate::read_bytes_back(device, queue, &staging, staging.size())?;
    let texels = width as usize * WORD;
    let line = |bytes: &[u8]| words(&bytes[..texels], f32::from_ne_bytes);
    Some(raw.chunks_exact(row as usize).flat_map(line).collect())
}

impl Renderer3D {
    /// Test-only readback of the last frame's occlusion counts: the early,
    /// deferred, late, and culled list lengths; `None` when the last frame
    /// did not run the two phases (switched off, not armed) or when the
    /// readback fails, so a frame without the test never reports the
    /// counts an earlier one left in the args buffers.
    // qual:api — external consumer is the occlusion parity test (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn read_occlusion_counts(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<OcclusionCounts> {
        let state = self.occlusion_state();
        state.drawn.as_ref()?;
        let [.., first, second] = state.gpu.as_ref()?.readback_lists()?;
        let args_words = PHASE_ARGS_BYTES as u32 / WORD as u32;
        let read = |buffer| {
            let args = read_u32s((device, queue), buffer, args_words)?;
            let count = |word: u32| args.get(word as usize).copied();
            Some((count(KEPT_COUNT_WORD)?, count(HIDDEN_COUNT_WORD)?))
        };
        let (early, deferred) = read(first)?;
        let (late, culled) = read(second)?;
        Some(OcclusionCounts {
            early,
            deferred,
            late,
            culled,
        })
    }

    /// Test-only snapshot of the last frame's Hi-Z state: the depth, the
    /// pyramid, and the four lists (in the GPU's nondeterministic order);
    /// `None` when [`read_occlusion_counts`](Self::read_occlusion_counts)
    /// is, or when a readback fails.
    // qual:api — external consumer is the occlusion parity test (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn read_occlusion_snapshot(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<OcclusionSnapshot> {
        let counts = self.read_occlusion_counts(device, queue)?;
        let state = self.occlusion_state();
        let gpu = state.gpu.as_ref()?;
        let [early, deferred, late, hidden, ..] = gpu.readback_lists()?;
        let (pyramid, size) = gpu.readback_pyramid()?;
        let list = |buffer, count| read_u32s((device, queue), buffer, count);
        let pyramid = crate::read_bytes_back(device, queue, pyramid, pyramid.size())?;
        Some(OcclusionSnapshot {
            size,
            depth: read_depth((device, queue), state.depth.as_ref()?)?,
            pyramid: words(&pyramid, f32::from_ne_bytes),
            early: list(early, counts.early)?,
            deferred: list(deferred, counts.deferred)?,
            late: list(late, counts.late)?,
            hidden: list(hidden, counts.culled)?,
        })
    }
}
