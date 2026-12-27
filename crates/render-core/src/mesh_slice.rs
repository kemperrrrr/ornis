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
