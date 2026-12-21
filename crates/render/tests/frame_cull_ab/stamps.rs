//! GPU timestamp brackets of the frame A/B (see the crate docs).

use std::time::Duration;

use ornis_render::read_bytes_back;

/// The empty compute kernel of a timestamp bracket.
const BRACKET_WGSL: &str = "@compute @workgroup_size(1) fn main() {}";
/// Timestamp slots per timed encoder: the begin and end of the leading
/// and of the trailing bracket.
const SLOTS_PER_ENCODER: u32 = 4;
/// Timed encoders per frame: g-buffer, shadows.
const TIMED_ENCODERS: u32 = 2;
/// Bytes of one resolved timestamp.
const STAMP_BYTES: u64 = std::mem::size_of::<u64>() as u64;

/// GPU timestamp brackets around the renderer's passes of each timed
/// encoder: a one-thread compute dispatch before and after them, the GPU
/// time running from the end of the leading to the start of the trailing
/// bracket.
pub(super) struct Stamps {
    pipeline: wgpu::ComputePipeline,
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    period_ns: f64,
}

impl Stamps {
    /// The brackets, or `None` without `wgpu::Features::TIMESTAMP_QUERY`.
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame ab bracket"),
            source: wgpu::ShaderSource::Wgsl(BRACKET_WGSL.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("frame ab bracket"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let count = SLOTS_PER_ENCODER * TIMED_ENCODERS;
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("frame ab timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame ab timestamp resolve"),
            size: u64::from(count) * STAMP_BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Some(Self {
            pipeline,
            queries,
            resolve,
            period_ns: f64::from(queue.get_timestamp_period()),
        })
    }

    /// One bracket writing the slots `first` and `first + 1`.
    fn bracket(&self, encoder: &mut wgpu::CommandEncoder, first: u32) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("frame ab bracket"),
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &self.queries,
                beginning_of_pass_write_index: Some(first),
                end_of_pass_write_index: Some(first + 1),
            }),
        });
        pass.set_pipeline(&self.pipeline);
        pass.dispatch_workgroups(1, 1, 1);
    }

    /// Runs `body` between the two brackets of timed encoder `index`.
    fn around(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        index: u32,
        body: impl FnOnce(&mut wgpu::CommandEncoder),
    ) {
        let first = index * SLOTS_PER_ENCODER;
        self.bracket(encoder, first);
        body(encoder);
        self.bracket(encoder, first + SLOTS_PER_ENCODER / 2);
    }

    /// Resolves every slot (record after the last timed encoder's passes).
    pub(super) fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        let count = SLOTS_PER_ENCODER * TIMED_ENCODERS;
        encoder.resolve_query_set(&self.queries, 0..count, &self.resolve, 0);
    }

    /// GPU time of each timed encoder, `None` for one whose pair did not
    /// tick or ran backwards — apart: a tiler may overlap one encoder's
    /// empty brackets (Metal's shadow encoder), which must not drop the
    /// other's time.
    pub(super) fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> [Option<Duration>; 2] {
        let size = self.resolve.size();
        let Some(bytes) = read_bytes_back(device, queue, &self.resolve, size) else {
            return [None; 2];
        };
        let stamps: Vec<u64> = bytes
            .chunks_exact(STAMP_BYTES as usize)
            .map(|word| u64::from_le_bytes(word.try_into().expect("8-byte word")))
            .collect();
        let span = |index: usize| {
            let first = index * SLOTS_PER_ENCODER as usize;
            let (start, end) = (stamps[first + 1], stamps[first + 2]);
            let nanos = end.checked_sub(start).filter(|_| start > 0)? as f64 * self.period_ns;
            Some(Duration::from_nanos(nanos as u64))
        };
        [span(0), span(1)]
    }
}

/// Records `body` into `encoder`, between the brackets of timed encoder
/// `index` when `stamps` exist.
pub(super) fn timed_passes(
    stamps: Option<&Stamps>,
    encoder: &mut wgpu::CommandEncoder,
    index: u32,
    body: impl FnOnce(&mut wgpu::CommandEncoder),
) {
    match stamps {
        Some(stamps) => stamps.around(encoder, index, body),
        None => body(encoder),
    }
}
