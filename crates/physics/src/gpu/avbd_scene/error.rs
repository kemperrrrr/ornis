/// Why a contact scene cannot cross the packed `f32`/`u32` device ABI.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GpuContactSceneError {
    /// An index would be rounded when stored in an `f32` lane.
    #[error("{field} index {value} exceeds the exact f32 integer range")]
    IndexNotExact {
        /// Name of the invalid index.
        field: &'static str,
        /// Invalid value.
        value: usize,
    },
    /// A pair references points outside the packed point region.
    #[error("point range starting at {start} with count {count} is outside 0..{points}")]
    PointRangeOutOfBounds {
        /// First point index.
        start: u32,
        /// Number of points.
        count: u32,
        /// Available point count.
        points: usize,
    },
    /// Packed words or the point-region offset do not fit the `u32` shader ABI.
    #[error("packed scene word offset {0} does not fit the u32 shader ABI")]
    WordOffsetOverflow(usize),
    /// A host-side body index or element count does not fit the `u32` shader ABI.
    #[error("{field} value {value} does not fit the u32 shader ABI")]
    IndexOverflow {
        /// Name of the invalid index or count.
        field: &'static str,
        /// Invalid value.
        value: usize,
    },
    /// The point-region offset exceeds the packed word buffer.
    #[error("point-region word offset {points_off} exceeds packed scene length {words}")]
    MalformedPointRegion {
        /// Declared word offset of the point region.
        points_off: usize,
        /// Actual packed word count.
        words: usize,
    },
    /// A packed joint record is truncated or contains a non-integer endpoint.
    #[error("packed joint record {joint} is malformed")]
    MalformedJoint {
        /// Joint record index.
        joint: usize,
    },
    /// A gear side references a joint record outside the packed joint list.
    #[error(
        "gear joint {joint} side {side} references joint {referenced}, outside the packed joint list"
    )]
    GearReferenceOutOfRange {
        /// Gear record index.
        joint: usize,
        /// Gear side (0 or 1).
        side: usize,
        /// Referenced joint index.
        referenced: u32,
    },
    /// A gear side references a joint kind that has no gear coordinate.
    #[error(
        "gear joint {joint} side {side} references joint {referenced}, which is not a revolute/prismatic joint"
    )]
    GearReferenceKind {
        /// Gear record index.
        joint: usize,
        /// Gear side (0 or 1).
        side: usize,
        /// Referenced joint index.
        referenced: u32,
    },
    /// A joint endpoint is outside the staged body roster.
    #[error("joint {joint} endpoints ({a}, {b}) exceed the staged body count {bodies}")]
    JointBodyIndexOutOfBounds {
        /// Joint record index.
        joint: usize,
        /// Body A index.
        a: u32,
        /// Body B index.
        b: u32,
        /// Number of staged systems.
        bodies: usize,
    },
    /// A packed pair record is truncated or contains a non-integer endpoint.
    #[error("packed pair record {pair} is malformed")]
    MalformedPair {
        /// Pair incidence record index.
        pair: usize,
    },
    /// A contact endpoint is outside the staged body roster.
    #[error("pair {pair} endpoints ({a}, {b}) exceed the staged body count {bodies}")]
    BodyIndexOutOfBounds {
        /// Pair incidence record index.
        pair: usize,
        /// Body A index.
        a: u32,
        /// Body B index.
        b: u32,
        /// Number of staged systems.
        bodies: usize,
    },
    /// A body's CSR range is not an exact non-negative `f32` integer range.
    #[error("body {body} has a non-integer or negative pair range")]
    PairRangeNotExact {
        /// Body whose range is malformed.
        body: usize,
    },
    /// A body's CSR range exceeds the packed pair region.
    #[error("body {body} pair range starting at {start} with count {count} exceeds 0..{pairs}")]
    PairRangeOutOfBounds {
        /// Body whose range is invalid.
        body: usize,
        /// First pair incidence record.
        start: u32,
        /// Number of records.
        count: u32,
        /// Available incidence records.
        pairs: usize,
    },
    /// A body's CSR range names a pair that does not contain that body.
    #[error("body {body} owns pair {pair} with endpoints ({a}, {b})")]
    PairBodyMismatch {
        /// Body whose CSR range is invalid.
        body: usize,
        /// Pair incidence record index.
        pair: usize,
        /// Body A index.
        a: u32,
        /// Body B index.
        b: u32,
    },
    /// A body's CSR joint range is not an exact non-negative `f32` integer range.
    #[error("body {body} has a non-integer or negative joint range")]
    JointRangeNotExact {
        /// Body whose range is malformed.
        body: usize,
    },
    /// A body's CSR joint range exceeds the joint incidence list.
    #[error(
        "body {body} joint range starting at {start} with count {count} exceeds 0..{incidence}"
    )]
    JointRangeOutOfBounds {
        /// Body whose range is invalid.
        body: usize,
        /// First incidence entry.
        start: u32,
        /// Number of entries.
        count: u32,
        /// Available incidence entries.
        incidence: usize,
    },
    /// A body's CSR joint range names a joint that does not contain that body.
    #[error("body {body} owns joint {joint} with endpoints ({a}, {b})")]
    JointBodyMismatch {
        /// Body whose CSR range is invalid.
        body: usize,
        /// Joint record index.
        joint: u32,
        /// Body A index.
        a: u32,
        /// Body B index.
        b: u32,
    },
    /// A contact would constrain a body against itself.
    #[error("self-contact on body {body} is not supported")]
    SelfContact {
        /// Body named by both endpoints.
        body: u32,
    },
    /// The endpoint-to-CSR conversion failed.
    #[error(transparent)]
    Adjacency(#[from] ornis_wgpu_backend::CsrError),
    /// The element-region offset exceeds the packed word buffer.
    #[error("element-region word offset {elements_off} exceeds packed scene length {words}")]
    MalformedElementRegion {
        /// Declared word offset of the element region.
        elements_off: usize,
        /// Actual packed word count.
        words: usize,
    },
    /// An element names a vertex count outside the supported `2..=4`.
    #[error("element {element} has {vertex_count} vertices, supported is 2..=4")]
    ElementVertexCount {
        /// Element record index.
        element: usize,
        /// The invalid vertex count.
        vertex_count: u32,
    },
    /// An element names a duplicate or out-of-roster vertex.
    #[error("element {element} names vertex {vertex}, duplicated or outside 0..{bodies}")]
    ElementVertex {
        /// Element record index.
        element: usize,
        /// The invalid vertex index.
        vertex: u32,
        /// Number of staged systems.
        bodies: usize,
    },
    /// A body's CSR element range is not an exact non-negative `f32` range.
    #[error("body {body} has a non-integer or negative element range")]
    ElementRangeNotExact {
        /// Body whose range is malformed.
        body: usize,
    },
    /// A body's CSR element range exceeds the element incidence list.
    #[error(
        "body {body} element range starting at {start} with count {count} exceeds 0..{incidence}"
    )]
    ElementRangeOutOfBounds {
        /// Body whose range is invalid.
        body: usize,
        /// First incidence entry.
        start: u32,
        /// Number of entries.
        count: u32,
        /// Available incidence entries.
        incidence: usize,
    },
    /// A body's CSR element range names an element that does not contain it.
    #[error("body {body} owns element {element}")]
    ElementVertexMismatch {
        /// Body whose CSR range is invalid.
        body: usize,
        /// Element record index.
        element: u32,
    },
    /// The element kind is not ported to the device kernel.
    #[error("element {element} has kind {kind}, not stamped by this kernel")]
    UnsupportedElementKind {
        /// Element record index.
        element: usize,
        /// The unported kind code.
        kind: u32,
    },
    /// A weighted-side range is outside the packed participant list, or the
    /// side list was attached after the element region.
    #[error("pair {pair} side range starting at {start} with count {count} is outside 0..{sides}")]
    MalformedSideRegion {
        /// Pair index.
        pair: usize,
        /// First participant index.
        start: u32,
        /// Participant count.
        count: u32,
        /// Available participant entries.
        sides: usize,
    },
}
