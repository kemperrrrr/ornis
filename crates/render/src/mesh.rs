//! GPU mesh representation and procedural primitive generation.

use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;
use wgpu::util::DeviceExt;

/// Components in a `vec3` / position / normal / tangent attribute.
const VEC3_COMPONENTS: usize = 3;
/// Components in a `vec2` / UV attribute.
const VEC2_COMPONENTS: usize = 2;
/// Half-extent of a unit box / UV patch center.
const HALF: f32 = 0.5;
/// Max joint influences per skinned vertex.
const MAX_INFLUENCES: usize = 4;
/// Faces on a box mesh.
const BOX_FACES: usize = 6;
/// Vertices emitted per box face (unique UVs).
const BOX_FACE_VERTS: usize = 4;
/// Indices per box face (two triangles).
const BOX_FACE_INDICES: usize = 6;
/// Indices per cylinder radial segment (side quads + two cap triangles).
const CYLINDER_INDICES_PER_SEGMENT: u32 = 12;
/// Minimum sphere sector / cylinder radial segments.
const MIN_RADIAL_SEGMENTS: u32 = 3;
/// Minimum sphere stacks.
const MIN_SPHERE_STACKS: u32 = 2;
/// Vertex attribute locations (must match the mesh shaders).
const ATTR_LOC_POSITION: u32 = 0;
const ATTR_LOC_NORMAL: u32 = 1;
const ATTR_LOC_UV: u32 = 2;
const ATTR_LOC_TANGENT: u32 = 3;
const ATTR_LOC_JOINTS: u32 = 4;
const ATTR_LOC_WEIGHTS: u32 = 5;
/// Bitangent sign. Not a joint attribute: skinned shaders may ignore it.
const ATTR_LOC_HANDEDNESS: u32 = 6;

/// Box corner indices (unit box centered at origin).
const C_LDB: usize = 0; // −x −y −z
const C_RDB: usize = 1; // +x −y −z
const C_RUB: usize = 2; // +x +y −z
const C_LUB: usize = 3; // −x +y −z
const C_LDF: usize = 4; // −x −y +z
const C_RDF: usize = 5; // +x −y +z
const C_RUF: usize = 6; // +x +y +z
const C_LUF: usize = 7; // −x +y +z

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
    /// Largest distance of a vertex from the object origin: CPU frame
    /// culling (#337) lists only shared batches of unit-bounded meshes.
    pub bounding_radius: f32,
    /// Detail levels of a shared-batch mesh (#126), finest first: level 0
    /// is `0..num_indices` at base vertex 0, so every draw that ignores
    /// the levels draws the full mesh. Empty for a mesh without coarser
    /// levels; [`create_sphere_lods`] builds a chain.
    pub lods: Vec<LodLevel>,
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

impl Mesh {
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

/// Largest distance of any vertex from the object origin (`0` when empty).
pub fn vertex_radius(vertices: &[Vertex]) -> f32 {
    vertices
        .iter()
        .map(|vertex| glam::Vec3::from_array(vertex.position).length())
        .fold(0.0, f32::max)
}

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

/// GPU skinned-vertex layout: bind-pose [`Vertex`] attributes (locations
/// 0–3 and the location-6 handedness, same offsets) plus joint influences —
/// joints as `vec4<u32>` at location 4, canonicalized weights as `vec4<f32>`
/// at location 5.
///
/// Matches the skinned vertex stage input (`SkinnedVertexInput` in
/// [`crate::skinning`]: locations 0–3 mirror the classic attributes, 4–5
/// carry the influences): one interleaved buffer, so a skinned [`Mesh`]
/// reuses the same upload/draw shape as a classic one (only the pipeline,
/// bind group and buffer contents differ).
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
    /// Influence weights (canonicalized at staging, see
    /// [`ornis_animation::canonical_staged_weights`]).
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

/// Generate a UV sphere with positions, normals, UVs and tangents, uploading
/// it to `device`. `sectors`/`stacks` are clamped to at least 3/2 so degenerate
/// arguments still produce valid geometry.
pub fn create_sphere(device: &wgpu::Device, radius: f32, sectors: u32, stacks: u32) -> Mesh {
    let (vertices, indices) = sphere_geometry(radius, sectors, stacks);
    upload_vertices(
        device,
        "sphere vertex buffer",
        "sphere index buffer",
        &vertices,
        &indices,
    )
}

/// Positions and triangle indices of the UV sphere [`create_sphere`] draws,
/// as a custom soup (`MeshDesc::Custom` lanes) of the same shape: the
/// rigid custom mesh of the custom-mesh LOD tests and bench (#126).
#[must_use]
pub fn sphere_soup(radius: f32, sectors: u32, stacks: u32) -> (Vec<[f32; 3]>, Vec<u32>) {
    let (vertices, indices) = sphere_geometry(radius, sectors, stacks);
    let positions = vertices.iter().map(|vertex| vertex.position).collect();
    (positions, indices)
}

/// Coarsest `(sectors, stacks)` [`sphere_lod_chain`] halves down to.
const COARSEST_LOD_SPHERE: (u32, u32) = (4, 3);

/// The detail levels of a `(sectors, stacks)` sphere for
/// [`create_sphere_lods`] (#126): the sphere itself, then halved sectors
/// and stacks while both stay at or above 4 × 3, at most
/// [`MAX_LOD_LEVELS`](crate::lod::MAX_LOD_LEVELS) levels. A 32 × 24 sphere
/// gets 32 × 24, 16 × 12, 8 × 6, and 4 × 3.
#[must_use]
pub fn sphere_lod_chain(tessellation: (u32, u32)) -> Vec<(u32, u32)> {
    let (min_sectors, min_stacks) = COARSEST_LOD_SPHERE;
    let mut chain = vec![tessellation];
    let mut level = tessellation;
    while chain.len() < crate::lod::MAX_LOD_LEVELS
        && level.0 / 2 >= min_sectors
        && level.1 / 2 >= min_stacks
    {
        level = (level.0 / 2, level.1 / 2);
        chain.push(level);
    }
    chain
}

/// A UV sphere with one detail level per `(sectors, stacks)` of `chain`,
/// finest first (#126): the levels' vertices and indices follow each other
/// in one buffer pair, each level counting its indices from its own first
/// vertex ([`LodLevel::base_vertex`]). Level 0 is the first index range at
/// base vertex 0, so a draw of `0..num_indices` draws exactly
/// `create_sphere(device, radius, chain[0].0, chain[0].1)`. An empty
/// `chain` builds a sphere of the minimum tessellation.
pub fn create_sphere_lods(device: &wgpu::Device, radius: f32, chain: &[(u32, u32)]) -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut lods = Vec::with_capacity(chain.len());
    for &(sectors, stacks) in chain {
        let (level_vertices, level_indices) = sphere_geometry(radius, sectors, stacks);
        lods.push(LodLevel {
            first_index: indices.len() as u32,
            index_count: level_indices.len() as u32,
            base_vertex: vertices.len() as i32,
        });
        vertices.extend(level_vertices);
        indices.extend(level_indices);
    }
    if lods.is_empty() {
        return create_sphere(device, radius, 0, 0);
    }
    let mut mesh = upload_vertices(
        device,
        "sphere lod vertex buffer",
        "sphere lod index buffer",
        &vertices,
        &indices,
    );
    mesh.num_indices = lods[0].index_count;
    mesh.lods = lods;
    mesh
}

/// The meshlets of every level of the sphere
/// [`create_sphere_lods`]`(device, radius, chain)` builds, each level's
/// vertex indices offset by its base vertex (#235): what
/// [`Renderer3D::set_shared_meshlets`](crate::Renderer3D::set_shared_meshlets)
/// takes for that mesh. An empty `chain` gives an empty set (the mesh then
/// draws without meshlets).
#[must_use]
pub fn sphere_lod_meshlets(radius: f32, chain: &[(u32, u32)]) -> MeshletSet {
    let soups: Vec<_> = chain
        .iter()
        .map(|&(sectors, stacks)| sphere_soup(radius, sectors, stacks))
        .collect();
    let bases = soup_bases(&soups);
    meshlet_levels(&soups, &bases)
}

/// The cluster DAG of a sphere of `radius` at `(sectors, stacks)`
/// (#385): [`ClusterDag::build`] of [`sphere_soup`]'s positions and
/// indices — the finest level's geometry, held from vertex `0`, as
/// [`create_sphere_lods`] holds it when this tessellation heads its
/// chain (and as [`create_sphere`] holds it alone). What
/// [`Renderer3D::arm_sphere_meshlet_culling`](crate::Renderer3D::arm_sphere_meshlet_culling)
/// shares for such a sphere.
#[must_use]
pub fn sphere_cluster_dag(radius: f32, sectors: u32, stacks: u32) -> ClusterDag {
    let (positions, indices) = sphere_soup(radius, sectors, stacks);
    ClusterDag::build(&positions, &indices)
}

/// The base vertex of each of `soups` when their vertices follow each
/// other in one buffer.
fn soup_bases(soups: &[(Vec<[f32; 3]>, Vec<u32>)]) -> Vec<u32> {
    soups
        .iter()
        .scan(0u32, |next, (positions, _)| {
            let base = *next;
            *next = next.saturating_add(positions.len() as u32);
            Some(base)
        })
        .collect()
}

/// One meshlet level per soup of `soups`, at the base vertices `bases`.
fn meshlet_levels(soups: &[(Vec<[f32; 3]>, Vec<u32>)], bases: &[u32]) -> MeshletSet {
    let mut set = MeshletSet::default();
    soups
        .iter()
        .zip(bases)
        .for_each(|((positions, indices), &base)| set.push_level(positions, indices, base));
    set
}

/// Vertices (positions, normals, UVs, tangents) and indices of a UV sphere;
/// `sectors`/`stacks` are clamped to at least 3/2.
fn sphere_geometry(radius: f32, sectors: u32, stacks: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let sector_count = sectors.max(MIN_RADIAL_SEGMENTS);
    let stack_count = stacks.max(MIN_SPHERE_STACKS);
    let sector_step = 2.0 * std::f32::consts::PI / sector_count as f32;
    let stack_step = std::f32::consts::PI / stack_count as f32;

    for i in 0..=stack_count {
        let stack_angle = std::f32::consts::PI / 2.0 - i as f32 * stack_step;
        let xy = radius * stack_angle.cos();
        let z = radius * stack_angle.sin();

        for j in 0..=sector_count {
            let sector_angle = j as f32 * sector_step;
            let x = xy * sector_angle.cos();
            let y = xy * sector_angle.sin();

            let nx = x / radius;
            let ny = y / radius;
            let nz = z / radius;

            let tx = -sector_angle.sin();
            let ty = sector_angle.cos();
            let tz = 0.0;

            let u = j as f32 / sector_count as f32;
            let v = i as f32 / stack_count as f32;

            vertices.push(Vertex {
                position: [x, y, z],
                normal: [nx, ny, nz],
                uv: [u, v],
                tangent: [tx, ty, tz],
                handedness: [1.0, 0.0],
            });
        }
    }

    for i in 0..stack_count {
        let k1 = i * (sector_count + 1);
        let k2 = k1 + sector_count + 1;
        for j in 0..sector_count {
            if i != 0 {
                indices.push(k1 + j);
                indices.push(k2 + j);
                indices.push(k1 + j + 1);
            }
            if i != stack_count - 1 {
                indices.push(k1 + j + 1);
                indices.push(k2 + j);
                indices.push(k2 + j + 1);
            }
        }
    }
    assign_legacy_tangents(&mut vertices, &indices);
    (vertices, indices)
}

/// CPU-side geometry of an axis-aligned box: 24 vertices (4 per face)
/// and 36 indices, with analytic per-face normals, a planar UV map per
/// face and unit tangents orthogonal to the normals (same contract as
/// [`create_sphere`).
pub fn box_data(size: [f32; 3]) -> (Vec<Vertex>, Vec<u32>) {
    // Unit corners, scaled by `size` below (mirrors
    // `MeshData::unit_box`, whose winding is CCW from outside).
    let p = [
        [-HALF, -HALF, -HALF],
        [HALF, -HALF, -HALF],
        [HALF, HALF, -HALF],
        [-HALF, HALF, -HALF],
        [-HALF, -HALF, HALF],
        [HALF, -HALF, HALF],
        [HALF, HALF, HALF],
        [-HALF, HALF, HALF],
    ];
    #[rustfmt::skip]
    let faces: [[usize; BOX_FACE_VERTS]; BOX_FACES] = [
        [C_LDB, C_RDB, C_RUB, C_LUB], // -z
        [C_RDF, C_LDF, C_LUF, C_RUF], // +z
        [C_LDF, C_LDB, C_LUB, C_LUF], // -x
        [C_RDB, C_RDF, C_RUF, C_RUB], // +x
        [C_LDF, C_RDF, C_RDB, C_LDB], // -y
        [C_LUB, C_RUB, C_RUF, C_LUF], // +y
    ];
    let normals: [[f32; VEC3_COMPONENTS]; BOX_FACES] = [
        [0.0, 0.0, -1.0],
        [0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let mut vertices = Vec::with_capacity(BOX_FACES * BOX_FACE_VERTS);
    let mut indices = Vec::with_capacity(BOX_FACES * BOX_FACE_INDICES);
    for (face, normal) in faces.iter().zip(normals) {
        let base = vertices.len() as u32;
        let tangent = ortho_tangent(normal);
        for (k, &vi) in face.iter().enumerate() {
            vertices.push(Vertex {
                position: [p[vi][0] * size[0], p[vi][1] * size[1], p[vi][2] * size[2]],
                normal,
                uv: [f32::from(k == 1 || k == 2), f32::from(k >= 2)],
                tangent,
                handedness: [1.0, 0.0],
            });
        }
        // The corner lists run clockwise seen from outside; the engine
        // convention is CCW seen from outside (`front_face: Ccw`), so
        // each quad is emitted as (0,2,1)/(0,3,2), same as
        // `MeshData::unit_box`.
        // Two CCW triangles per quad: (0,2,1) and (0,3,2).
        const V1: u32 = 1;
        const V2: u32 = 2;
        const V3: u32 = 3;
        indices.extend([base, base + V2, base + V1, base, base + V3, base + V2]);
    }
    assign_legacy_tangents(&mut vertices, &indices);
    (vertices, indices)
}

/// CPU-side geometry of a flat quad in the local XZ plane (`+Y` face
/// normal): 4 vertices and 6 indices, UVs spanning [0, 1] and the `+X`
/// tangent (unit, orthogonal to the normal — same contract as
/// [`create_sphere` on the equator).
// qual:allow(dry, duplicate) reason: "the XZ plane and the XY quad share a four-corner layout; the axes are the difference"
pub fn plane_data(size: [f32; 2]) -> (Vec<Vertex>, Vec<u32>) {
    let (hx, hz) = (size[0] * HALF, size[1] * HALF);
    let vertices = vec![
        Vertex {
            position: [-hx, 0.0, -hz],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, 0.0, -hz],
            normal: [0.0, 1.0, 0.0],
            uv: [1.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, 0.0, hz],
            normal: [0.0, 1.0, 0.0],
            uv: [1.0, 1.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [-hx, 0.0, hz],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 1.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
    ];
    // CCW seen from +Y (verified by the winding test below).
    let mut vertices = vertices;
    let indices = vec![0, 2, 1, 0, 3, 2];
    assign_legacy_tangents(&mut vertices, &indices);
    (vertices, indices)
}

/// CPU-side geometry of a flat sprite quad in the local XY plane (`+Z`
/// face normal), centered at the origin: 4 vertices and 6 indices, UV
/// `(0, 0)` at the top-left corner and `(1, 1)` at the bottom-right,
/// with the `+X` tangent (unit, orthogonal to the normal — same contract
/// as [`plane_data`]). Unlike [`plane_data`] (XZ, `+Y`) it faces a
/// camera looking down `-Z` without rotation.
// qual:allow(dry, duplicate) reason: "the XY quad and the XZ plane share a four-corner layout; the axes are the difference"
pub fn quad_data(size: [f32; 2]) -> (Vec<Vertex>, Vec<u32>) {
    let (hx, hy) = (size[0] * HALF, size[1] * HALF);
    let vertices = vec![
        Vertex {
            position: [-hx, hy, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, hy, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [1.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [1.0, 1.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [-hx, -hy, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 1.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        },
    ];
    // CCW seen from +Z (verified by the winding test below).
    let mut vertices = vertices;
    let indices = vec![0, 3, 2, 0, 2, 1];
    assign_legacy_tangents(&mut vertices, &indices);
    (vertices, indices)
}

/// CPU-side geometry of a right circular cylinder around `+Y`:
/// `radial_segments` is clamped to at least 3. Layout is side quads
/// (`2 * (n + 1)` vertices, analytic radial normals and tangents) plus
/// two triangle fans (`n + 2` vertices each: center + duplicated-seam
/// ring, `∓Y` normals, `+X` tangents). Vertex count is `4 * n + 6`,
/// index count `12 * n`.
pub fn cylinder_data(radius: f32, height: f32, radial_segments: u32) -> (Vec<Vertex>, Vec<u32>) {
    let n = radial_segments.max(MIN_RADIAL_SEGMENTS);
    let step = 2.0 * std::f32::consts::PI / n as f32;
    let half = height * HALF;
    /// Side verts per segment (bottom+top) × (n+1 seam) + 2 caps × (n+2).
    const SIDE_RINGS: u32 = 2;
    const CAP_CENTER_AND_SEAM: u32 = 2;
    let mut vertices = Vec::with_capacity(
        (SIDE_RINGS * (n + 1) + SIDE_RINGS * (n + CAP_CENTER_AND_SEAM)) as usize,
    );
    let mut indices = Vec::with_capacity((CYLINDER_INDICES_PER_SEGMENT * n) as usize);

    // Side: bottom/top ring pair per step (seam duplicated for UVs).
    for j in 0..=n {
        let a = j as f32 * step;
        let (ca, sa) = (a.cos(), a.sin());
        let normal = [ca, 0.0, sa];
        let tangent = [-sa, 0.0, ca];
        let u = j as f32 / n as f32;
        vertices.push(Vertex {
            position: [radius * ca, -half, radius * sa],
            normal,
            uv: [u, 0.0],
            tangent,
            handedness: [1.0, 0.0],
        });
        vertices.push(Vertex {
            position: [radius * ca, half, radius * sa],
            normal,
            uv: [u, 1.0],
            tangent,
            handedness: [1.0, 0.0],
        });
    }
    /// Side-quad index offsets within a cylinder ring pair.
    const SIDE_QUAD: [u32; 6] = [0, 1, 3, 0, 3, 2];
    for j in 0..n {
        let base = 2 * j;
        indices.extend(SIDE_QUAD.map(|o| base + o));
    }

    // Caps: center + ring per cap (seam duplicated for the planar UV map).
    for (y, normal) in [(-half, [0.0, -1.0, 0.0]), (half, [0.0, 1.0, 0.0])] {
        let base = vertices.len() as u32;
        vertices.push(Vertex {
            position: [0.0, y, 0.0],
            normal,
            uv: [HALF, HALF],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        });
        for j in 0..=n {
            let a = j as f32 * step;
            let (ca, sa) = (a.cos(), a.sin());
            vertices.push(Vertex {
                position: [radius * ca, y, radius * sa],
                normal,
                uv: [ca * HALF + HALF, sa * HALF + HALF],
                tangent: [1.0, 0.0, 0.0],
                handedness: [1.0, 0.0],
            });
        }
        // Bottom fan is (center, ring_j, ring_j+1) for `-Y`; the top fan
        // is mirrored for `+Y` (verified by the winding test below).
        for j in 0..n {
            if y < 0.0 {
                indices.extend([base, base + 1 + j, base + 2 + j]);
            } else {
                indices.extend([base, base + 2 + j, base + 1 + j]);
            }
        }
    }
    assign_legacy_tangents(&mut vertices, &indices);
    (vertices, indices)
}

/// Generate an axis-aligned box with positions, normals, UVs and tangents
/// (see [`box_data`]), uploading it to `device`.
pub fn create_box(device: &wgpu::Device, size: [f32; 3]) -> Mesh {
    let (vertices, indices) = box_data(size);
    upload_vertices(
        device,
        "box vertex buffer",
        "box index buffer",
        &vertices,
        &indices,
    )
}

/// Camera-facing quad in the local XY plane (`z = 0`) with a caller-supplied
/// shading normal. `size` is `(width, height)`; the quad is centered on the
/// origin. The normal is stored as given (callers pass a unit vector).
#[cfg(test)]
pub(crate) fn create_facing_quad(device: &wgpu::Device, size: [f32; 2], normal: [f32; 3]) -> Mesh {
    let hx = size[0] * HALF;
    let hy = size[1] * HALF;
    let tangent = [0.0, 1.0, 0.0];
    let vertices = [
        Vertex {
            position: [-hx, -hy, 0.0],
            normal,
            uv: [0.0, 1.0],
            tangent,
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, 0.0],
            normal,
            uv: [1.0, 1.0],
            tangent,
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [hx, hy, 0.0],
            normal,
            uv: [1.0, 0.0],
            tangent,
            handedness: [1.0, 0.0],
        },
        Vertex {
            position: [-hx, hy, 0.0],
            normal,
            uv: [0.0, 0.0],
            tangent,
            handedness: [1.0, 0.0],
        },
    ];
    let mut vertices = vertices;
    let last = vertices.len() as u32 - 1;
    let indices = [0, 1, 2, 0, 2, last];
    assign_legacy_tangents(&mut vertices, &indices);
    upload_vertices(
        device,
        "facing quad vertex buffer",
        "facing quad index buffer",
        &vertices,
        &indices,
    )
}

/// Generate a flat quad in the local XZ plane (see [`plane_data`]),
/// uploading it to `device`.
pub fn create_plane(device: &wgpu::Device, size: [f32; 2]) -> Mesh {
    let (vertices, indices) = plane_data(size);
    upload_vertices(
        device,
        "plane vertex buffer",
        "plane index buffer",
        &vertices,
        &indices,
    )
}

/// Generate a flat sprite quad in the local XY plane (see [`quad_data`]),
/// uploading it to `device`.
pub fn create_quad(device: &wgpu::Device, size: [f32; 2]) -> Mesh {
    let (vertices, indices) = quad_data(size);
    upload_vertices(
        device,
        "quad vertex buffer",
        "quad index buffer",
        &vertices,
        &indices,
    )
}

/// Generate a right circular cylinder around `+Y` (see [`cylinder_data`]),
/// uploading it to `device`. `radial_segments` is clamped to at least 3.
pub fn create_cylinder(
    device: &wgpu::Device,
    radius: f32,
    height: f32,
    radial_segments: u32,
) -> Mesh {
    let (vertices, indices) = cylinder_data(radius, height, radial_segments);
    upload_vertices(
        device,
        "cylinder vertex buffer",
        "cylinder index buffer",
        &vertices,
        &indices,
    )
}

/// Usage of a mesh's vertex buffer: vertex input, and storage so the
/// meshlet triangle stream can pull the vertices (#235, see
/// `Renderer3D::set_meshlet_triangle_stream`).
pub const MESH_VERTEX_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::VERTEX.union(wgpu::BufferUsages::STORAGE);

/// Move CPU-side geometry into GPU buffers, exactly like [`create_sphere`].
pub(crate) fn upload_vertices(
    device: &wgpu::Device,
    vertex_label: &str,
    index_label: &str,
    vertices: &[Vertex],
    indices: &[u32],
) -> Mesh {
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(vertex_label),
        contents: bytemuck::cast_slice(vertices),
        usage: MESH_VERTEX_USAGE,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(index_label),
        contents: bytemuck::cast_slice(indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    Mesh {
        vertex_buffer,
        index_buffer,
        num_indices: indices.len() as u32,
        vertex_count: vertices.len() as u32,
        bounding_radius: vertex_radius(vertices),
        lods: Vec::new(),
    }
}

/// Keep the pre-texture tangent calculation for procedural geometry.
fn assign_legacy_tangents(vertices: &mut [Vertex], indices: &[u32]) {
    let positions: Vec<_> = vertices.iter().map(|vertex| vertex.position).collect();
    let normals: Vec<_> = vertices.iter().map(|vertex| vertex.normal).collect();
    let uvs: Vec<_> = vertices.iter().map(|vertex| vertex.uv).collect();
    let tangents = crate::legacy_tangent::tangents(&positions, &normals, &uvs, indices);
    for (vertex, tangent) in vertices.iter_mut().zip(tangents) {
        vertex.tangent = [tangent[0], tangent[1], tangent[2]];
        vertex.handedness = [tangent[3], 0.0];
    }
}

/// Any unit vector orthogonal to `normal` (tangent fallback for analytic
/// per-face normals); degenerate input falls back to `+X` so the vertex
/// stays finite.
fn ortho_tangent(normal: [f32; 3]) -> [f32; 3] {
    let n = glam::Vec3::from_array(normal);
    if n.length_squared() <= f32::EPSILON {
        return [1.0, 0.0, 0.0];
    }
    n.normalize().any_orthonormal_vector().to_array()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_radius_is_the_farthest_corner() {
        let (vertices, _) = box_data([2.0, 2.0, 2.0]);
        assert!((vertex_radius(&vertices) - 3.0_f32.sqrt()).abs() < 1e-5);
        assert_eq!(vertex_radius(&[]), 0.0);
    }

    #[test]
    fn sphere_cluster_dag_covers_the_sphere() {
        const TESSELLATION: (u32, u32) = (32, 24);
        let dag = sphere_cluster_dag(1.0, TESSELLATION.0, TESSELLATION.1);
        assert!(!dag.lods().is_empty());
        assert!(dag.clusters().meshlets.len() > 1);
    }

    #[test]
    fn conflicting_corner_frames_use_legacy_tangents() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
        ];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0]];
        let mut vertices: Vec<_> = positions
            .into_iter()
            .zip(uvs)
            .map(|(position, uv)| Vertex {
                position,
                normal: [0.0, 0.0, 1.0],
                uv,
                tangent: [0.0, 1.0, 0.0],
                handedness: [1.0, 0.0],
            })
            .collect();
        let indices = [0, 1, 2, 0, 2, 3];
        let expected =
            crate::legacy_tangent::tangents(&positions, &[[0.0, 0.0, 1.0]; 4], &uvs, &indices);
        assign_legacy_tangents(&mut vertices, &indices);
        assert_eq!(vertices[0].tangent, [0.0, 1.0, 0.0]);
        assert_eq!(vertices[0].handedness[0], 1.0);
        for (vertex, tangent) in vertices.iter().zip(expected) {
            assert_eq!(vertex.tangent, tangent[..3]);
            assert_eq!(vertex.handedness[0], tangent[3]);
        }
    }

    fn assert_orthogonal_unit_tangents(vertices: &[Vertex]) {
        for vertex in vertices {
            let n = glam::Vec3::from_array(vertex.normal);
            let t = glam::Vec3::from_array(vertex.tangent);
            assert!((n.length() - 1.0).abs() < 1e-6, "normal unit: {n:?}");
            assert!((t.length() - 1.0).abs() < 1e-6, "tangent unit: {t:?}");
            assert!(n.dot(t).abs() < 1e-6, "tangent orthogonal: {t:?}");
        }
    }

    /// Area-weighted face normal of one triangle (unnormalized ×2, sign =
    /// winding).
    fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> glam::Vec3 {
        let ab = glam::Vec3::from_array(b) - glam::Vec3::from_array(a);
        let ac = glam::Vec3::from_array(c) - glam::Vec3::from_array(a);
        ab.cross(ac)
    }

    #[test]
    fn box_has_24_vertices_and_36_indices() {
        let (vertices, indices) = box_data([2.0, 4.0, 6.0]);
        assert_eq!(vertices.len(), 24);
        assert_eq!(indices.len(), 36);
        assert_orthogonal_unit_tangents(&vertices);
        // Positions span exactly ±size/2 per axis.
        for (axis, extent) in [2.0, 4.0, 6.0].iter().enumerate() {
            let min = vertices
                .iter()
                .map(|v| v.position[axis])
                .fold(f32::INFINITY, f32::min);
            let max = vertices
                .iter()
                .map(|v| v.position[axis])
                .fold(f32::NEG_INFINITY, f32::max);
            assert_eq!(min, -extent * HALF, "axis {axis} min");
            assert_eq!(max, extent * HALF, "axis {axis} max");
        }
        // Every triangle winds CCW from outside (face normal agrees with
        // the stored vertex normal).
        let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
        for tri in indices.chunks_exact(3) {
            let n = face_normal(
                positions[tri[0] as usize],
                positions[tri[1] as usize],
                positions[tri[2] as usize],
            );
            let stored = glam::Vec3::from_array(vertices[tri[0] as usize].normal);
            assert!(n.dot(stored) > 0.0, "box winding: {tri:?}");
        }
    }

    #[test]
    fn plane_has_4_vertices_and_faces_up() {
        let (vertices, indices) = plane_data([3.0, 5.0]);
        assert_eq!(vertices.len(), 4);
        assert_eq!(indices, vec![0, 2, 1, 0, 3, 2]);
        assert_orthogonal_unit_tangents(&vertices);
        for vertex in &vertices {
            assert_eq!(vertex.normal, [0.0, 1.0, 0.0]);
            assert_eq!(vertex.tangent, [1.0, 0.0, 0.0]);
        }
        let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
        for tri in indices.chunks_exact(3) {
            let n = face_normal(
                positions[tri[0] as usize],
                positions[tri[1] as usize],
                positions[tri[2] as usize],
            )
            .normalize();
            assert!(
                (n - glam::Vec3::Y).length() < 1e-6,
                "plane winding faces +Y: {tri:?}"
            );
        }
    }

    #[test]
    fn quad_has_4_vertices_and_faces_plus_z() {
        let (vertices, indices) = quad_data([3.0, 5.0]);
        assert_eq!(vertices.len(), 4);
        assert_eq!(indices, vec![0, 3, 2, 0, 2, 1]);
        assert_orthogonal_unit_tangents(&vertices);
        for vertex in &vertices {
            assert_eq!(vertex.normal, [0.0, 0.0, 1.0]);
            assert_eq!(vertex.tangent, [1.0, 0.0, 0.0]);
            assert_eq!(vertex.position[2], 0.0, "quad lies in z = 0");
        }
        // Corners: (−hx, +hy) → (+hx, −hy), UV (0, 0) top-left.
        assert_eq!(
            vertices
                .iter()
                .map(|v| (v.position, v.uv))
                .collect::<Vec<_>>(),
            vec![
                ([-1.5, 2.5, 0.0], [0.0, 0.0]),
                ([1.5, 2.5, 0.0], [1.0, 0.0]),
                ([1.5, -2.5, 0.0], [1.0, 1.0]),
                ([-1.5, -2.5, 0.0], [0.0, 1.0]),
            ]
        );
        let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
        for tri in indices.chunks_exact(3) {
            let n = face_normal(
                positions[tri[0] as usize],
                positions[tri[1] as usize],
                positions[tri[2] as usize],
            )
            .normalize();
            assert!(
                (n - glam::Vec3::Z).length() < 1e-6,
                "quad winding faces +Z: {tri:?}"
            );
        }
    }

    #[test]
    fn cylinder_counts_clamp_and_cap_normals() {
        // Degenerate segment counts clamp to 3: 4*3+6 vertices, 12*3 indices.
        let (degenerate, degenerate_indices) = cylinder_data(1.0, 2.0, 0);
        assert_eq!(degenerate.len(), 18);
        assert_eq!(degenerate_indices.len(), 36);
        let (vertices, indices) = cylinder_data(1.5, 7.0, 8);
        assert_eq!(vertices.len(), 4 * 8 + 6);
        assert_eq!(indices.len(), 12 * 8);
        assert_orthogonal_unit_tangents(&vertices);
        // Side vertices: radial unit normals in XZ; caps: ∓Y.
        let side_count = 2 * (8 + 1);
        for vertex in &vertices[..side_count as usize] {
            let n = glam::Vec3::from_array(vertex.normal);
            assert!(n.y.abs() < 1e-6, "side normal horizontal: {n:?}");
            assert!((n.length() - 1.0).abs() < 1e-6);
        }
        for vertex in &vertices[side_count as usize..] {
            let n = glam::Vec3::from_array(vertex.normal);
            assert!(
                n == glam::Vec3::NEG_Y || n == glam::Vec3::Y,
                "cap normal vertical: {n:?}"
            );
        }
        // Winding: every triangle's face normal agrees with its stored normal.
        let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
        for tri in indices.chunks_exact(3) {
            let n = face_normal(
                positions[tri[0] as usize],
                positions[tri[1] as usize],
                positions[tri[2] as usize],
            );
            let stored = glam::Vec3::from_array(vertices[tri[0] as usize].normal);
            assert!(n.dot(stored) > 0.0, "cylinder winding: {tri:?}");
        }
    }

    #[test]
    fn skinned_vertex_shares_the_classic_prefix() {
        // 52-byte classic prefix (handedness included) + 16-byte joints +
        // 16-byte weights, no padding. The skinned stage reads locations 0–3
        // exactly like the classic input; location 6 is the bitangent sign
        // and the influences stay at 4–5.
        assert_eq!(std::mem::size_of::<Vertex>(), 52);
        assert_eq!(std::mem::size_of::<SkinnedVertex>(), 84);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, position), 0);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, normal), 12);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, uv), 24);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, tangent), 32);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, handedness), 44);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, joints), 52);
        assert_eq!(std::mem::offset_of!(SkinnedVertex, weights), 68);
        let desc = SkinnedVertex::desc();
        assert_eq!(desc.array_stride, 84);
        let attrs = desc.attributes;
        assert_eq!(attrs.len(), 7);
        let expected = [
            (0u64, 0u32, wgpu::VertexFormat::Float32x3),
            (12, 1, wgpu::VertexFormat::Float32x3),
            (24, 2, wgpu::VertexFormat::Float32x2),
            (32, 3, wgpu::VertexFormat::Float32x3),
            (44, 6, wgpu::VertexFormat::Float32x2),
            (52, 4, wgpu::VertexFormat::Uint32x4),
            (68, 5, wgpu::VertexFormat::Float32x4),
        ];
        for (attr, (offset, location, format)) in attrs.iter().zip(expected) {
            assert_eq!(attr.offset, offset, "location {location} offset");
            assert_eq!(attr.shader_location, location);
            assert_eq!(attr.format, format);
        }
    }
}
