//! Immediate-mode debug geometry (#163): lines, AABBs, spheres and frusta
//! queued from any code and drained once per frame by the renderer.
//!
//! [`crate::debug_draw::DebugDraw`] is a cheap handle over shared state: clone it into an ECS
//! [`Resources`](ornis_core::Resources) map (see [`crate::debug_draw::install_debug_draw`])
//! and hand one clone to the renderer
//! (`Renderer3D::set_debug_draw`).
//! Calls from systems and the render loop then feed the same queue.
//!
//! Geometry is collected only while the handle is enabled: a disabled
//! [`crate::debug_draw::DebugDraw`] (the default) allocates nothing and the renderer records
//! no pass, so the frame stays bit-for-bit identical to one without debug
//! draw. Queued lines carry a color, a depth-test mode and a lifetime
//! ([`crate::debug_draw::DebugStyle`]); [`crate::debug_draw::DebugDraw::advance`] expires them, which the
//! renderer does once per rendered frame.
//!
//! The primitive generators ([`crate::debug_draw::aabb_edges`], [`crate::debug_draw::frustum_corners`],
//! [`crate::debug_draw::frustum_edges`], [`crate::debug_draw::sphere_edges`]) are pure functions, so the CPU
//! reference of the debug geometry is testable without a GPU.

mod geometry;

use glam::{Mat4, Vec3};
use std::sync::{Arc, Mutex, MutexGuard};

pub use geometry::{
    AABB_EDGES, BOX_CORNERS, FRUSTUM_EDGES, SPHERE_CIRCLES, SPHERE_SEGMENTS, aabb_edges,
    frustum_corners, frustum_corners_ex, frustum_edges, sphere_edges,
};

/// Depth behavior of one debug primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebugDepth {
    /// Test against the opaque depth buffer: geometry behind the scene is
    /// hidden. Needs a single-sample depth view of the target size (the
    /// renderer skips these lines under MSAA, where no depth resolve
    /// exists).
    Tested,
    /// Draw over everything, ignoring depth.
    Always,
}

/// How long queued debug geometry stays in the queue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DebugLifetime {
    /// Drawn by the next rendered frame, then dropped.
    Frame,
    /// Kept for `n` rendered frames (`0` drops it immediately).
    Frames(u32),
    /// Kept for `seconds` of frame time (`<= 0` drops it immediately).
    Seconds(f32),
}

impl DebugLifetime {
    /// The expiry state of this lifetime.
    fn expiry(self) -> Expiry {
        match self {
            Self::Frame => Expiry::Frames(1),
            Self::Frames(frames) => Expiry::Frames(frames),
            Self::Seconds(seconds) => Expiry::Seconds(seconds),
        }
    }
}

/// Style of one queued debug primitive: color, lifetime and depth mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugStyle {
    /// Linear RGBA color written to the target.
    pub color: [f32; 4],
    /// How long the primitive stays queued.
    pub lifetime: DebugLifetime,
    /// Whether it is depth-tested or drawn over everything.
    pub depth: DebugDepth,
}

impl DebugStyle {
    /// A one-frame style of `color`, drawn over everything.
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            lifetime: DebugLifetime::Frame,
            depth: DebugDepth::Always,
        }
    }

    /// The same style with another lifetime.
    // qual:api — host builder; in-tree callers are the pixel gate and unit tests.
    pub const fn with_lifetime(mut self, lifetime: DebugLifetime) -> Self {
        self.lifetime = lifetime;
        self
    }

    /// The same style with another depth mode.
    pub const fn with_depth(mut self, depth: DebugDepth) -> Self {
        self.depth = depth;
        self
    }
}

/// One queued debug segment with its resolved style (no lifetime: that is
/// the queue's business).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugLine {
    /// World-space start point.
    pub from: Vec3,
    /// World-space end point.
    pub to: Vec3,
    /// Linear RGBA color.
    pub color: [f32; 4],
    /// Depth behavior of the segment.
    pub depth: DebugDepth,
}

/// Remaining life of a queued primitive.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Expiry {
    /// Rendered frames left.
    Frames(u32),
    /// Frame-time seconds left.
    Seconds(f32),
}

impl Expiry {
    /// Whether there is life left before the first advance.
    fn alive(self) -> bool {
        match self {
            Self::Frames(frames) => frames > 0,
            Self::Seconds(seconds) => seconds > 0.0,
        }
    }

    /// Ages by `dt_seconds`; the surviving expiry, or `None` when the
    /// primitive expired.
    fn advance(self, dt_seconds: f32) -> Option<Self> {
        match self {
            Self::Frames(frames) => {
                let frames = frames.saturating_sub(1);
                (frames > 0).then_some(Self::Frames(frames))
            }
            Self::Seconds(seconds) => {
                let seconds = seconds - dt_seconds.max(0.0);
                (seconds > 0.0).then_some(Self::Seconds(seconds))
            }
        }
    }
}

/// A queued segment and its remaining life.
#[derive(Debug, Clone, Copy)]
struct StoredLine {
    line: DebugLine,
    expiry: Expiry,
}

/// Built-in visualizations layered on top of the queued primitives.
#[derive(Debug, Clone, Copy)]
struct Visuals {
    camera_frustum: bool,
    csm_cascades: bool,
    cull_aabbs: bool,
}

impl Default for Visuals {
    fn default() -> Self {
        Self {
            camera_frustum: true,
            csm_cascades: true,
            cull_aabbs: true,
        }
    }
}

/// Shared state behind a [`DebugDraw`] handle.
#[derive(Debug, Default)]
struct State {
    enabled: bool,
    visuals: Visuals,
    lines: Vec<StoredLine>,
}

/// Immediate-mode debug geometry queue (see the module docs).
///
/// Cheap to clone: every clone shares one queue, so an ECS resource and the
/// renderer see the same lines. Disabled by default.
#[derive(Clone, Default)]
pub struct DebugDraw {
    state: Arc<Mutex<State>>,
}

impl DebugDraw {
    /// A disabled queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether queued geometry is collected and drawn.
    pub fn enabled(&self) -> bool {
        self.lock().enabled
    }

    /// Turns collection on or off; turning it off also clears the queue
    /// (nothing stale reappears on the next enable). Installation applies
    /// `DEBUG_DRAW_ENV`; hosts and
    /// systems also flip it through the ECS resource.
    pub fn set_enabled(&self, enabled: bool) {
        let mut state = self.lock();
        state.enabled = enabled;
        if !enabled {
            state.lines.clear();
        }
    }

    /// Appends one world-space segment.
    pub fn line(&self, from: Vec3, to: Vec3, style: DebugStyle) {
        self.push(
            DebugLine {
                from,
                to,
                color: style.color,
                depth: style.depth,
            },
            style.lifetime,
        );
    }

    /// Appends the twelve edges of the axis-aligned box `min..max`.
    pub fn aabb(&self, min: Vec3, max: Vec3, style: DebugStyle) {
        for [from, to] in aabb_edges(min, max) {
            self.line(from, to, style);
        }
    }

    /// Appends the three great circles of the wire sphere.
    pub fn sphere(&self, center: Vec3, radius: f32, style: DebugStyle) {
        for [from, to] in sphere_edges(center, radius, SPHERE_SEGMENTS) {
            self.line(from, to, style);
        }
    }

    /// Appends the twelve edges of `view_proj`'s frustum; returns `false`
    /// and appends nothing for a singular or non-finite matrix.
    pub fn frustum(&self, view_proj: &Mat4, style: DebugStyle) -> bool {
        let Some(corners) = frustum_corners(view_proj) else {
            return false;
        };
        for [from, to] in frustum_edges(&corners) {
            self.line(from, to, style);
        }
        true
    }

    /// Drops every queued primitive.
    pub fn clear(&self) {
        self.lock().lines.clear();
    }

    /// Number of queued primitives.
    pub fn len(&self) -> usize {
        self.lock().lines.len()
    }

    /// Whether the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A snapshot of the queued primitives, in insertion order.
    pub fn lines(&self) -> Vec<DebugLine> {
        self.lock().lines.iter().map(|stored| stored.line).collect()
    }

    /// Ages every queued primitive by one rendered frame of `dt_seconds`
    /// and drops the expired ones. The renderer calls this after recording
    /// the frame; a disabled queue only discards what is left.
    pub fn advance(&self, dt_seconds: f32) {
        let mut state = self.lock();
        if !state.enabled {
            state.lines.clear();
            return;
        }
        state.lines.retain_mut(|stored| {
            let Some(expiry) = stored.expiry.advance(dt_seconds) else {
                return false;
            };
            stored.expiry = expiry;
            true
        });
    }

    /// Whether the built-in camera frustum is drawn while enabled.
    pub fn shows_camera_frustum(&self) -> bool {
        self.lock().visuals.camera_frustum
    }

    /// Toggles the built-in camera frustum.
    // qual:api — host switch of the ECS resource; the pixel gate turns it off.
    pub fn set_camera_frustum(&self, shown: bool) {
        self.lock().visuals.camera_frustum = shown;
    }

    /// Whether the built-in CSM/shadow cascade frusta are drawn.
    pub fn shows_csm_cascades(&self) -> bool {
        self.lock().visuals.csm_cascades
    }

    /// Toggles the built-in CSM/shadow cascade frusta.
    // qual:api — host switch of the ECS resource; the pixel gate turns it off.
    pub fn set_csm_cascades(&self, shown: bool) {
        self.lock().visuals.csm_cascades = shown;
    }

    /// Whether the built-in culled/visible AABBs are drawn.
    pub fn shows_cull_aabbs(&self) -> bool {
        self.lock().visuals.cull_aabbs
    }

    /// Toggles the built-in culled/visible AABBs.
    // qual:api — host switch of the ECS resource; the pixel gate turns it off.
    pub fn set_cull_aabbs(&self, shown: bool) {
        self.lock().visuals.cull_aabbs = shown;
    }

    /// The shared state, recovered from a poisoned lock.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Queues `line` with `lifetime` while enabled.
    fn push(&self, line: DebugLine, lifetime: DebugLifetime) {
        let mut state = self.lock();
        let enabled = state.enabled;
        let stored = enabled
            .then_some(StoredLine {
                line,
                expiry: lifetime.expiry(),
            })
            .filter(|stored| stored.expiry.alive());
        state.lines.extend(stored);
    }
}

/// Inserts a disabled [`DebugDraw`] into `resources` and returns the handle
/// (the ECS side of the API). Clone it to the renderer and to systems that
/// want to queue geometry; one shared queue backs every clone.
pub fn install_debug_draw(resources: &mut ornis_core::Resources) -> DebugDraw {
    let draw = DebugDraw::new();
    let _ = resources.insert(draw.clone());
    draw
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red() -> DebugStyle {
        DebugStyle::new([1.0, 0.0, 0.0, 1.0])
    }

    #[test]
    fn an_aabb_has_twelve_axis_edges_between_its_corners() {
        let min = Vec3::new(-1.0, 2.0, 3.0);
        let max = Vec3::new(4.0, 5.0, 6.0);
        let edges = aabb_edges(min, max);
        assert_eq!(edges.len(), AABB_EDGES);
        let size = max - min;
        for [from, to] in edges {
            for point in [from, to] {
                assert!(
                    (0..3).all(|axis| { point[axis] == min[axis] || point[axis] == max[axis] })
                );
            }
            let delta = (to - from).abs();
            let differing = (0..3).filter(|&axis| delta[axis] > 0.0).count();
            assert_eq!(differing, 1, "one axis per edge: {from:?}..{to:?}");
            let axis = (0..3).find(|&axis| delta[axis] > 0.0).unwrap();
            assert_eq!(delta[axis], size[axis]);
        }
    }

    #[test]
    fn a_frustum_has_twelve_edges_from_eight_corners() {
        let view_proj =
            glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -2.0, 2.0, 0.0, 4.0);
        let corners = frustum_corners(&view_proj).expect("invertible");
        assert_eq!(corners.len(), BOX_CORNERS);
        for corner in corners {
            assert!((corner.x.abs() - 1.0).abs() < 1e-5);
            assert!((corner.y.abs() - 2.0).abs() < 1e-5);
            assert!(
                corner.z.abs() < 1e-5 || (corner.z + 4.0).abs() < 1e-5,
                "near 0, far -4 (right-handed view): {}",
                corner.z
            );
        }
        let edges = frustum_edges(&corners);
        assert_eq!(edges.len(), FRUSTUM_EDGES);
        for [from, to] in edges {
            let delta = (to - from).abs();
            let differing = (0..3).filter(|&axis| delta[axis] > 0.0).count();
            assert_eq!(differing, 1, "one axis per edge: {from:?}..{to:?}");
        }
        assert!(frustum_corners(&Mat4::ZERO).is_none(), "singular");
    }

    #[test]
    fn an_infinite_reverse_z_frustum_stays_finite() {
        let view =
            glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let proj = crate::large_world::perspective_infinite_reverse_z(1.0, 1.0, 0.1);
        let corners = frustum_corners_ex(&(proj * view), true, true).expect("finite corners");
        assert!(corners.iter().all(|corner| corner.is_finite()));
        assert!(frustum_corners(&(proj * view)).is_none());
    }

    #[test]
    fn a_wire_sphere_is_three_closed_circles_at_the_radius() {
        let center = Vec3::new(1.0, -2.0, 0.5);
        let radius = 2.0;
        let edges = sphere_edges(center, radius, 8);
        assert_eq!(edges.len(), SPHERE_CIRCLES * 8);
        for [from, to] in &edges {
            for point in [from, to] {
                assert!(((point.distance(center)) - radius).abs() < 1e-5);
            }
        }
        for circle in edges.chunks(8) {
            assert!(circle[0][0].distance(circle[7][1]) < 1e-5, "closes");
        }
    }

    #[test]
    fn debug_draw_is_disabled_by_default_and_collects_only_when_enabled() {
        let draw = DebugDraw::new();
        assert!(!draw.enabled());
        draw.line(Vec3::ZERO, Vec3::X, red());
        assert!(draw.is_empty(), "disabled collects nothing");

        draw.set_enabled(true);
        draw.line(Vec3::ZERO, Vec3::X, red());
        draw.aabb(Vec3::ZERO, Vec3::ONE, red());
        draw.sphere(Vec3::ZERO, 1.0, red());
        assert_eq!(
            draw.len(),
            1 + AABB_EDGES + SPHERE_CIRCLES * SPHERE_SEGMENTS as usize
        );
        assert_eq!(draw.lines()[0].from, Vec3::ZERO);
        assert_eq!(draw.lines()[0].to, Vec3::X);

        draw.set_enabled(false);
        assert!(draw.is_empty(), "disabling clears the queue");
    }

    #[test]
    fn lifetimes_expire_after_their_frames_or_seconds() {
        let draw = DebugDraw::new();
        draw.set_enabled(true);
        draw.line(Vec3::ZERO, Vec3::X, red());
        draw.line(
            Vec3::ZERO,
            Vec3::Y,
            red().with_lifetime(DebugLifetime::Frames(3)),
        );
        draw.line(
            Vec3::ZERO,
            Vec3::Z,
            red().with_lifetime(DebugLifetime::Seconds(0.5)),
        );
        draw.line(
            Vec3::ZERO,
            Vec3::ONE,
            red().with_lifetime(DebugLifetime::Frames(0)),
        );
        draw.line(
            Vec3::ZERO,
            Vec3::ONE,
            red().with_lifetime(DebugLifetime::Seconds(0.0)),
        );
        assert_eq!(draw.len(), 3, "zero lifetimes queue nothing");
        draw.advance(0.25);
        assert_eq!(draw.len(), 2, "the one-frame line is gone");
        draw.advance(0.25);
        assert_eq!(draw.len(), 1, "the timed line expired, two frames left");
        draw.advance(0.0);
        assert!(draw.is_empty(), "the third frame consumed the last line");
    }

    #[test]
    fn a_frustum_appends_nothing_for_a_singular_matrix() {
        let draw = DebugDraw::new();
        draw.set_enabled(true);
        assert!(!draw.frustum(&Mat4::ZERO, red()));
        assert!(draw.is_empty());
        let perspective = glam::camera::rh::proj::directx::perspective(1.0, 1.0, 0.1, 100.0);
        assert!(draw.frustum(&perspective, red()));
        assert_eq!(draw.len(), FRUSTUM_EDGES);
    }

    #[test]
    fn install_debug_draw_is_an_ecs_resource_disabled_by_default() {
        let mut resources = ornis_core::Resources::new();
        let draw = install_debug_draw(&mut resources);
        let stored = resources.get::<DebugDraw>().expect("inserted");
        assert!(!stored.enabled());
        draw.set_enabled(true);
        assert!(resources.get::<DebugDraw>().expect("inserted").enabled());
        assert_eq!(draw.len(), 0);
    }
}
