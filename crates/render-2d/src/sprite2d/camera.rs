//! Orthographic 2D camera and world/screen coordinate conversion.
//!
//! The 2D world is in the same units the caller chooses (pixels, tiles,
//! metres) with `y` growing down, matching texture space and read-back rows.
//! [`Camera2d`] maps a centred axis-aligned view onto clip space, and its
//! [`world_to_screen`](Camera2d::world_to_screen) /
//! [`screen_to_world`](Camera2d::screen_to_world) pair is the inverse the
//! editor and pointer picking need.

/// Half of a span, to centre a symmetric view.
const HALF: f32 = 0.5;
/// NDC spans `-1..1`, so the scale from a unit interval is `2`.
const NDC_SCALE: f32 = 2.0;
/// Projection scale of the `y` axis (NDC grows up, world `y` grows down).
const Y_SCALE: f32 = -2.0;
/// Lanes of a homogeneous `vec4` / columns of a `mat4`.
const MAT4_LANES: usize = 4;

/// Rejected camera extents.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum Camera2dError {
    /// The view size must be positive and finite on both axes.
    #[error("camera size {0:?} must be positive and finite")]
    InvalidSize([f32; 2]),
    /// The view centre must be finite on both axes.
    #[error("camera center {0:?} must be finite")]
    InvalidCenter([f32; 2]),
}

/// Orthographic camera looking at the 2D world plane.
///
/// `center` is the world point at the middle of the view and `size` the
/// visible extent in world units (both axes positive). Projection is
/// `y`-down: a world point below the centre lands lower on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2d {
    center: [f32; 2],
    size: [f32; 2],
}

impl Camera2d {
    /// Camera centred on `center` showing `size` world units.
    ///
    /// # Errors
    ///
    /// [`Camera2dError::InvalidSize`] when an axis is zero, negative,
    /// infinite or NaN.
    pub fn new(center: [f32; 2], size: [f32; 2]) -> Result<Self, Camera2dError> {
        let valid = size.iter().all(|axis| axis.is_finite() && *axis > 0.0)
            && center.iter().all(|axis| axis.is_finite());
        if !valid {
            return Err(Camera2dError::InvalidSize(size));
        }
        Ok(Self { center, size })
    }

    /// Pixel-perfect camera for a `viewport`-sized frame: one world unit is
    /// one pixel, centred on the middle of the frame.
    ///
    /// # Errors
    ///
    /// [`Camera2dError::InvalidSize`] for a zero-sized viewport.
    pub fn from_viewport(viewport: [u32; 2]) -> Result<Self, Camera2dError> {
        let size = viewport_size(viewport);
        Self::new(view_center(size), size)
    }

    /// World point at the middle of the view.
    pub fn center(&self) -> [f32; 2] {
        self.center
    }

    /// Visible extent in world units.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    /// Moves the view to `center`.
    ///
    /// # Errors
    ///
    /// [`Camera2dError::InvalidCenter`] for a non-finite centre (the camera
    /// keeps its previous centre then).
    // qual:api — host-side view control, not called inside this crate.
    pub fn set_center(&mut self, center: [f32; 2]) -> Result<(), Camera2dError> {
        if !center.iter().all(|axis| axis.is_finite()) {
            return Err(Camera2dError::InvalidCenter(center));
        }
        self.center = center;
        Ok(())
    }

    /// Resizes the view.
    ///
    /// # Errors
    ///
    /// [`Camera2dError::InvalidSize`] for a non-positive or non-finite axis
    /// (the camera keeps its previous size then).
    // qual:api — host-side view control, not called inside this crate.
    pub fn set_size(&mut self, size: [f32; 2]) -> Result<(), Camera2dError> {
        let valid = size.iter().all(|axis| axis.is_finite() && *axis > 0.0);
        if !valid {
            return Err(Camera2dError::InvalidSize(size));
        }
        self.size = size;
        Ok(())
    }

    /// Top-left world corner of the view (smallest `x`, smallest `y`).
    pub fn min(&self) -> [f32; 2] {
        [
            self.center[0] - self.size[0] * HALF,
            self.center[1] - self.size[1] * HALF,
        ]
    }

    /// Bottom-right world corner of the view.
    pub fn max(&self) -> [f32; 2] {
        [
            self.center[0] + self.size[0] * HALF,
            self.center[1] + self.size[1] * HALF,
        ]
    }

    /// View-projection matrix, column-major as the shader uniform expects.
    pub fn view_projection(&self) -> [[f32; 4]; 4] {
        let sx = NDC_SCALE / self.size[0];
        let sy = Y_SCALE / self.size[1];
        [
            [sx, 0.0, 0.0, 0.0],
            [0.0, sy, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [-self.center[0] * sx, -self.center[1] * sy, 0.0, 1.0],
        ]
    }

    /// Clip-space position of world point `point` (`z = 0`, `w = 1`).
    pub fn world_to_clip(&self, point: [f32; 2]) -> [f32; 4] {
        let m = self.view_projection();
        let mut out = [0.0; MAT4_LANES];
        for (lane, slot) in out.iter_mut().enumerate() {
            *slot = m[0][lane] * point[0] + m[1][lane] * point[1] + m[3][lane];
        }
        out
    }

    /// Pixel position of world point `point` in a `viewport`-sized frame.
    ///
    /// The returned coordinate is continuous: a world point at a pixel corner
    /// maps to an integer, a pixel centre to `n + 0.5`. Both `viewport` axes
    /// must be non-zero (a zero axis yields infinite or NaN coordinates).
    // qual:api — editor/picking API, exercised by integration tests.
    pub fn world_to_screen(&self, point: [f32; 2], viewport: [u32; 2]) -> [f32; 2] {
        let clip = self.world_to_clip(point);
        clip_to_screen(clip, viewport)
    }

    /// World point under pixel position `pixel` of a `viewport`-sized frame
    /// (inverse of [`Self::world_to_screen`]). Both `viewport` axes must be
    /// non-zero, as for [`Self::world_to_screen`].
    // qual:api — editor/picking API, exercised by integration tests.
    pub fn screen_to_world(&self, pixel: [f32; 2], viewport: [u32; 2]) -> [f32; 2] {
        let ndc = pixel_to_ndc(pixel, viewport);
        [
            self.center[0] + ndc[0] * self.size[0] * HALF,
            self.center[1] - ndc[1] * self.size[1] * HALF,
        ]
    }
}

/// Viewport extent as floating-point world units.
fn viewport_size(viewport: [u32; 2]) -> [f32; 2] {
    [viewport[0] as f32, viewport[1] as f32]
}

/// World point at the middle of a `size` view.
fn view_center(size: [f32; 2]) -> [f32; 2] {
    [size[0] * HALF, size[1] * HALF]
}

/// Clip-space point to pixel coordinates of a `viewport` frame.
fn clip_to_screen(clip: [f32; 4], viewport: [u32; 2]) -> [f32; 2] {
    let ndc = [clip[0] / clip[3], clip[1] / clip[3]];
    [
        (ndc[0] * HALF + HALF) * viewport[0] as f32,
        (HALF - ndc[1] * HALF) * viewport[1] as f32,
    ]
}

/// Pixel coordinates of a `viewport` frame to NDC (`y` up).
fn pixel_to_ndc(pixel: [f32; 2], viewport: [u32; 2]) -> [f32; 2] {
    [
        pixel[0] / viewport[0] as f32 * NDC_SCALE - 1.0,
        1.0 - pixel[1] / viewport[1] as f32 * NDC_SCALE,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: [u32; 2] = [320, 180];

    fn camera() -> Camera2d {
        Camera2d::from_viewport(VIEWPORT).expect("viewport")
    }

    #[test]
    fn rejects_degenerate_sizes() {
        for size in [[0.0, 1.0], [1.0, -1.0], [1.0, f32::INFINITY]] {
            assert_eq!(
                Camera2d::new([0.0, 0.0], size),
                Err(Camera2dError::InvalidSize(size))
            );
        }
        // NaN never compares equal, so pin the variant instead.
        assert!(matches!(
            Camera2d::new([0.0, 0.0], [f32::NAN, 1.0]),
            Err(Camera2dError::InvalidSize(_))
        ));
        assert!(Camera2d::from_viewport([0, 180]).is_err());
    }

    #[test]
    fn pixel_camera_maps_world_to_pixels_one_to_one() {
        let camera = camera();
        assert_eq!(camera.min(), [0.0, 0.0]);
        assert_eq!(camera.max(), [320.0, 180.0]);
        assert_eq!(camera.world_to_screen([0.0, 0.0], VIEWPORT), [0.0, 0.0]);
        assert_eq!(
            camera.world_to_screen([320.0, 180.0], VIEWPORT),
            [320.0, 180.0]
        );
        for point in [[10.5, 20.25], [319.0, 179.0], [160.0, 90.0]] {
            let screen = camera.world_to_screen(point, VIEWPORT);
            assert!(
                (screen[0] - point[0]).abs() < 1.0e-3,
                "{screen:?} vs {point:?}"
            );
            assert!(
                (screen[1] - point[1]).abs() < 1.0e-3,
                "{screen:?} vs {point:?}"
            );
        }
    }

    #[test]
    fn screen_roundtrip_is_exact() {
        let camera = Camera2d::new([12.5, -3.0], [40.0, 30.0]).expect("camera");
        for pixel in [[0.0, 0.0], [17.0, 4.5], [319.5, 179.5], [80.0, 120.0]] {
            let world = camera.screen_to_world(pixel, VIEWPORT);
            let back = camera.world_to_screen(world, VIEWPORT);
            assert!((back[0] - pixel[0]).abs() < 1.0e-3, "{back:?} vs {pixel:?}");
            assert!((back[1] - pixel[1]).abs() < 1.0e-3, "{back:?} vs {pixel:?}");
        }
    }

    #[test]
    fn y_grows_down_and_clip_is_unit_square() {
        let camera = camera();
        // Top-left world corner is the top-left clip corner (-1, +1).
        let top_left = camera.world_to_clip([0.0, 0.0]);
        assert_eq!(top_left[0], -1.0);
        assert_eq!(top_left[1], 1.0);
        let bottom_right = camera.world_to_clip([320.0, 180.0]);
        assert_eq!(bottom_right[0], 1.0);
        assert_eq!(bottom_right[1], -1.0);
        // A point below the centre has a smaller clip y (lower on screen).
        assert!(camera.world_to_clip([160.0, 100.0])[1] < 0.0);
    }

    #[test]
    fn resizing_and_recentering_moves_the_view() {
        let mut camera = camera();
        camera.set_center([100.0, 50.0]).expect("finite centre");
        assert_eq!(camera.min(), [-60.0, -40.0]);
        camera.set_size([100.0, 100.0]).expect("valid size");
        assert_eq!(camera.max(), [150.0, 100.0]);
        assert_eq!(
            camera.set_size([0.0, 1.0]),
            Err(Camera2dError::InvalidSize([0.0, 1.0]))
        );
        assert_eq!(
            camera.size(),
            [100.0, 100.0],
            "failed resize keeps the view"
        );
        // NaN never compares equal, so pin the variant and payload separately.
        let rejected = camera.set_center([f32::NAN, 0.0]);
        assert!(matches!(
            rejected,
            Err(Camera2dError::InvalidCenter([x, 0.0])) if x.is_nan()
        ));
        assert_eq!(camera.center(), [100.0, 50.0], "failed move keeps the view");
    }
}
