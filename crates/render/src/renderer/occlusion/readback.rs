//! Test-only readbacks of the Hi-Z pass: the four list lengths
//! ([`OcclusionCounts`], #233) and a whole-frame snapshot
//! ([`OcclusionSnapshot`]: depth, pyramid, lists) that the parity test
//! checks against the CPU reference (#160).

use super::super::Renderer3D;
use super::super::read_lock;
use super::layout::{HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, PHASE_ARGS_BYTES};
use crate::gpu_culling::lod::{LEVEL_ARGS_BYTES, level_args_offset};

/// Bytes of one `u32` / `f32` word.
const WORD: usize = std::mem::size_of::<u32>();
/// Occlusion phases: the drawn lists are the early ones, then the late
/// ones, one per LOD level each.
const PHASES: usize = 2;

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
    /// deferred, late, and culled list lengths, summed over the LOD levels
    /// (#126); `None` when the last frame did not run the two phases
    /// (switched off, not armed) or when the readback fails, so a frame
    /// without the test never reports the counts an earlier one left in the
    /// args buffers.
    // qual:api — external consumers are the frame A/B and the occlusion parity test (separate crate roots), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn read_occlusion_counts(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<OcclusionCounts> {
        let levels = self.read_level_counts(device, queue)?;
        Some(
            levels
                .iter()
                .fold(OcclusionCounts::default(), |sum, level| OcclusionCounts {
                    early: sum.early + level.early,
                    deferred: sum.deferred + level.deferred,
                    late: sum.late + level.late,
                    culled: sum.culled + level.culled,
                }),
        )
    }

    /// The occlusion counts of every level the last frame drew (one
    /// without LOD), read from the phase args at the level stride.
    fn read_level_counts(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<Vec<OcclusionCounts>> {
        let state = self.occlusion_state();
        let levels = state.drawn.as_ref()?.len() / PHASES;
        let [.., first, second] = state.gpu.as_ref()?.readback_lists()?;
        let args_words =
            (level_args_offset(levels.saturating_sub(1) as u32) + PHASE_ARGS_BYTES) / WORD as u64;
        let first = read_u32s((device, queue), first, args_words as u32)?;
        let second = read_u32s((device, queue), second, args_words as u32)?;
        let stride = (LEVEL_ARGS_BYTES / WORD as u64) as usize;
        (0..levels.max(1))
            .map(|level| {
                let count =
                    |args: &[u32], word: u32| args.get(level * stride + word as usize).copied();
                Some(OcclusionCounts {
                    early: count(&first, KEPT_COUNT_WORD)?,
                    deferred: count(&first, HIDDEN_COUNT_WORD)?,
                    late: count(&second, KEPT_COUNT_WORD)?,
                    culled: count(&second, HIDDEN_COUNT_WORD)?,
                })
            })
            .collect()
    }

    /// Test-only snapshot of the last frame's Hi-Z state: the depth, the
    /// pyramid, and the four lists (in the GPU's nondeterministic order,
    /// the LOD levels' regions one after the other, #126); `None` when
    /// [`read_occlusion_counts`](Self::read_occlusion_counts) is, or when a
    /// readback fails.
    // qual:api — external consumer is the occlusion parity test (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn read_occlusion_snapshot(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<OcclusionSnapshot> {
        let counts = self.read_level_counts(device, queue)?;
        let region = read_lock(&self.culler).as_ref()?.region() as usize;
        let state = self.occlusion_state();
        let gpu = state.gpu.as_ref()?;
        let [early, deferred, late, hidden, ..] = gpu.readback_lists()?;
        let (pyramid, size) = gpu.readback_pyramid()?;
        let list = |buffer: &wgpu::Buffer, count: fn(&OcclusionCounts) -> u32| {
            let slots = read_u32s(
                (device, queue),
                buffer,
                (buffer.size() / WORD as u64) as u32,
            )?;
            let levels = counts.iter().enumerate();
            let kept = levels.map(|(level, counts)| {
                let start = level * region;
                slots.get(start..start + count(counts) as usize)
            });
            kept.collect::<Option<Vec<_>>>()
                .map(|levels| levels.concat())
        };
        let pyramid = crate::read_bytes_back(device, queue, pyramid, pyramid.size())?;
        Some(OcclusionSnapshot {
            size,
            depth: read_depth((device, queue), state.depth.as_ref()?)?,
            pyramid: words(&pyramid, f32::from_ne_bytes),
            early: list(early, |counts| counts.early)?,
            deferred: list(deferred, |counts| counts.deferred)?,
            late: list(late, |counts| counts.late)?,
            hidden: list(hidden, |counts| counts.culled)?,
        })
    }
}
