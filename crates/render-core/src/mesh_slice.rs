//! Shared GPU vertex layout and borrowed indexed-mesh buffer view.

/// Components in a `vec3` / position / normal / tangent attribute.
const VEC3_COMPONENTS: usize = 3;
/// Components in a `vec2` / UV attribute.
const VEC2_COMPONENTS: usize = 2;
/// Vertex attribute locations (must match the mesh shaders).
const ATTR_LOC_POSITION: u32 = 0;
const ATTR_LOC_NORMAL: u32 = 1;
const ATTR_LOC_UV: u32 = 2;
const ATTR_LOC_TANGENT: u32 = 3;
const ATTR_LOC_JOINTS: u32 = 4;
const ATTR_LOC_WEIGHTS: u32 = 5;
/// Max joint influences per skinned vertex.
const MAX_INFLUENCES: usize = 4;
/// Bitangent sign. Not a joint attribute: skinned shaders may ignore it.
const ATTR_LOC_HANDEDNESS: u32 = 6;

/// GPU vertex layout shared by every mesh (must match the WGSL inputs).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// Object-space position.
    pub position: [f32; 3],
    /// Shading normal (unit length for generated primitives).
    pub normal: [f32; 3],
    /// Texture coordinates in [0, 1].
    pub uv: [f32; 2],
    /// Surface tangent for normal mapping / anisotropy.
    pub tangent: [f32; 3],
    /// Bitangent sign in `x` (`+1` right-handed, `-1` mirrored UVs). `y` is unused.
    ///
    /// A separate attribute (location 6) so the untextured shaders keep reading
    /// the `vec3` tangent. The sign is not transformed: `b = cross(n, t) * w`.
    pub handedness: [f32; 2],
}

impl Vertex {
    /// wgpu vertex buffer layout matching this struct's memory layout.
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: ATTR_LOC_POSITION,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; VEC3_COMPONENTS]>() as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_NORMAL,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2)
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_UV,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_TANGENT,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>()
                        + std::mem::size_of::<[f32; VEC3_COMPONENTS]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_HANDEDNESS,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

/// Borrowed view of an indexed GPU mesh's vertex/index buffers for instanced
/// sub-passes (such as mesh particles) that do not need LOD or meshlet metadata.
#[derive(Clone, Copy)]
pub struct MeshSlice<'a> {
    /// Vertex buffer laid out as [`Vertex`].
    pub vertex_buffer: &'a wgpu::Buffer,
    /// `u32` index buffer.
    pub index_buffer: &'a wgpu::Buffer,
    /// Total number of indices in `index_buffer`.
    pub num_indices: u32,
}

/// Indices of one triangle of a triangle-list index buffer.
const INDICES_PER_TRIANGLE: u32 = 3;

/// One detail level of a [`Mesh`] (#126): a range of its index buffer and
/// the vertex its indices count from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LodLevel {
    /// First index of the level in the index buffer.
    pub first_index: u32,
    /// Indices of the level.
    pub index_count: u32,
    /// Added to every index of the level (`draw_indexed`'s `base_vertex`).
    pub base_vertex: i32,
}

impl LodLevel {
    /// The level's index range, as `draw_indexed` takes it.
    #[must_use]
    pub const fn indices(&self) -> std::ops::Range<u32> {
        self.first_index..self.first_index + self.index_count
    }

    /// Triangles of the level.
    #[must_use]
    pub const fn triangles(&self) -> u32 {
        self.index_count / INDICES_PER_TRIANGLE
    }
}

/// Vertex + index buffers uploaded to the device, ready to draw.
pub struct Mesh {
    /// Interleaved [`Vertex`] data.
    pub vertex_buffer: wgpu::Buffer,
    /// Triangle index list (`u32`).
    pub index_buffer: wgpu::Buffer,
    /// Number of indices to draw.
    pub num_indices: u32,
    /// Number of vertices in `vertex_buffer`.
    pub vertex_count: u32,
    /// Largest distance of a vertex from the object origin.
    pub bounding_radius: f32,
    /// Detail levels of a shared-batch mesh (#126), finest first.
    pub lods: Vec<LodLevel>,
}

impl Mesh {
    /// Borrowed GPU buffer slice for instanced passes (such as mesh particles).
    #[must_use]
    pub fn as_slice(&self) -> MeshSlice<'_> {
        MeshSlice {
            vertex_buffer: &self.vertex_buffer,
            index_buffer: &self.index_buffer,
            num_indices: self.num_indices,
        }
    }

    /// Detail level `level` (#126): the level itself, the coarsest one past
    /// the end of [`Self::lods`], and the full mesh when there are none.
    #[must_use]
    pub fn lod(&self, level: usize) -> LodLevel {
        let full = LodLevel {
            first_index: 0,
            index_count: self.num_indices,
            base_vertex: 0,
        };
        self.lods
            .get(level)
            .or(self.lods.last())
            .copied()
            .unwrap_or(full)
    }
}

/// GPU skinned-vertex layout: bind-pose [`Vertex`] attributes (locations
/// 0–3 and the location-6 handedness, same offsets) plus joint influences —
/// joints as `vec4<u32>` at location 4, canonicalized weights as `vec4<f32>`
/// at location 5.
///
/// Matches the skinned vertex stage input (`SkinnedVertexInput`: locations
/// 0–3 mirror the classic attributes, 4–5 carry the influences): one
/// interleaved buffer, so a skinned [`Mesh`] reuses the same upload/draw
/// shape as a classic one (only the pipeline, bind group and buffer contents
/// differ).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkinnedVertex {
    /// Bind-pose position.
    pub position: [f32; 3],
    /// Bind-pose shading normal.
    pub normal: [f32; 3],
    /// Texture coordinates in [0, 1] (passthrough).
    pub uv: [f32; 2],
    /// Bind-pose surface tangent.
    pub tangent: [f32; 3],
    /// Bitangent sign, same layout as [`Vertex::handedness`].
    pub handedness: [f32; 2],
    /// Influencing joints (top-4, `< joint count` — validated at staging).
    pub joints: [u32; 4],
    /// Influence weights (canonicalized at staging).
    pub weights: [f32; 4],
}

impl SkinnedVertex {
    /// wgpu vertex buffer layout matching this struct's memory layout.
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: ATTR_LOC_POSITION,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; VEC3_COMPONENTS]>() as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_NORMAL,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2)
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_UV,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_TANGENT,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>()
                        + std::mem::size_of::<[f32; VEC3_COMPONENTS]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_HANDEDNESS,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; VEC3_COMPONENTS]>() * 2
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>()
                        + std::mem::size_of::<[f32; VEC3_COMPONENTS]>()
                        + std::mem::size_of::<[f32; VEC2_COMPONENTS]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_JOINTS,
                    format: wgpu::VertexFormat::Uint32x4,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<Vertex>()
                        + std::mem::size_of::<[u32; MAX_INFLUENCES]>())
                        as wgpu::BufferAddress,
                    shader_location: ATTR_LOC_WEIGHTS,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}
