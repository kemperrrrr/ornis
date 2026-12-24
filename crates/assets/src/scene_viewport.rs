//! Camera viewport regions: authored relative or pixel rectangles and their
//! resolved pixel bounds on an output surface (#490).

use serde::{Deserialize, Deserializer, Serialize};

/// Region of a window (or camera output) a camera draws into.
///
/// Authored either as fractions of the output ([`Self::Relative`], resolution
/// independent) or in physical pixels ([`Self::Pixels`]). The origin is the
/// top-left corner, like the wgpu viewport: a horizontal split screen is two
/// cameras at `(0, 0, 0.5, 1)` and `(0.5, 0, 0.5, 1)`. A camera without a
/// viewport draws over the whole output, so existing scenes are unchanged.
///
/// Deserialization rejects a non-finite or negative origin and a non-positive
/// extent; a region reaching past the output is clamped by
/// [`Self::resolve`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraViewport {
    /// Fractions of the output: every value in `0..=1` is meaningful,
    /// larger ones clamp at resolve time.
    Relative {
        /// Left edge, as a fraction of the output width.
        x: f32,
        /// Top edge, as a fraction of the output height.
        y: f32,
        /// Width, as a fraction of the output width.
        width: f32,
        /// Height, as a fraction of the output height.
        height: f32,
    },
    /// Physical pixels from the top-left corner.
    Pixels {
        /// Left edge in pixels.
        x: u32,
        /// Top edge in pixels.
        y: u32,
        /// Width in pixels (non-zero).
        width: u32,
        /// Height in pixels (non-zero).
        height: u32,
    },
}

/// Wire form of [`CameraViewport`]: deserialization validates it.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CameraViewportWire {
    Relative {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    Pixels {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
}

impl CameraViewport {
    /// A relative viewport, `None` unless every value is finite,
    /// non-negative and the extent is positive.
    pub fn relative(x: f32, y: f32, width: f32, height: f32) -> Option<Self> {
        let values = [x, y, width, height];
        let valid =
            values.iter().all(|v| v.is_finite() && *v >= 0.0) && width > 0.0 && height > 0.0;
        valid.then_some(Self::Relative {
            x,
            y,
            width,
            height,
        })
    }

    /// A pixel viewport, `None` for a zero extent.
    pub fn pixels(x: u32, y: u32, width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self::Pixels {
            x,
            y,
            width,
            height,
        })
    }

    /// Validated viewport of its wire form: one delegation per variant.
    fn checked(wire: CameraViewportWire) -> Option<Self> {
        match wire {
            CameraViewportWire::Relative {
                x,
                y,
                width,
                height,
            } => Self::relative(x, y, width, height),
            CameraViewportWire::Pixels {
                x,
                y,
                width,
                height,
            } => Self::pixels(x, y, width, height),
        }
    }

    /// Resolved pixel rectangle on an output of `size`, clamped into it,
    /// `None` when nothing of the region remains or the authored values are
    /// invalid.
    pub fn resolve(self, size: (u32, u32)) -> Option<ViewportRect> {
        let (limit_x, limit_y) = size;
        if limit_x == 0 || limit_y == 0 {
            return None;
        }
        // Both spaces reduce to edges first; the rect is built once.
        let (x, y, width, height) = match self {
            Self::Relative {
                x,
                y,
                width,
                height,
            } => {
                let (x0, x1) = relative_span(x, width, limit_x);
                let (y0, y1) = relative_span(y, height, limit_y);
                (x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
            }
            Self::Pixels {
                x,
                y,
                width,
                height,
            } => {
                let x = x.min(limit_x);
                let y = y.min(limit_y);
                (x, y, width.min(limit_x - x), height.min(limit_y - y))
            }
        };
        (width > 0 && height > 0).then_some(ViewportRect {
            x,
            y,
            width,
            height,
        })
    }
}

/// Start and end pixel of one relative axis span, rounded and clamped.
///
/// Rejects non-finite, negative origins and non-positive extents so direct
/// enum construction cannot underflow `resolve`.
fn relative_span(origin: f32, extent: f32, limit: u32) -> (u32, u32) {
    if !origin.is_finite() || !extent.is_finite() || origin < 0.0 || extent <= 0.0 {
        return (0, 0);
    }
    let limit_f = limit as f32;
    let start = (origin * limit_f).round().clamp(0.0, limit_f);
    let end = ((origin + extent) * limit_f).round().clamp(0.0, limit_f);
    (start as u32, end as u32)
}

impl<'de> Deserialize<'de> for CameraViewport {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::checked(CameraViewportWire::deserialize(deserializer)?).ok_or_else(|| {
            serde::de::Error::custom(
                "camera viewport needs a finite, non-negative origin and a positive extent",
            )
        })
    }
}

/// A camera viewport resolved to pixels: where on the output it draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportRect {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Width in pixels (non-zero).
    pub width: u32,
    /// Height in pixels (non-zero).
    pub height: u32,
}

impl ViewportRect {
    /// Width and height in pixels.
    pub fn size(self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Width / height, `1.0` for a zero height (never produced by
    /// [`CameraViewport::resolve`], but the projection helper takes any
    /// rect).
    pub fn aspect(self) -> f32 {
        if self.height == 0 {
            1.0
        } else {
            self.width as f32 / self.height as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_viewport_resolves_halves_and_corners() {
        // Halves of a 1280x720 window tile it exactly.
        let left = CameraViewport::relative(0.0, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((1280, 720))
            .expect("resolves");
        let right = CameraViewport::relative(0.5, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((1280, 720))
            .expect("resolves");
        assert_eq!(
            left,
            ViewportRect {
                x: 0,
                y: 0,
                width: 640,
                height: 720
            }
        );
        assert_eq!(
            right,
            ViewportRect {
                x: 640,
                y: 0,
                width: 640,
                height: 720
            }
        );
        assert_eq!(left.x + left.width, right.x, "the halves meet with no gap");
        // Aspect comes from the region, not from the surface: the same
        // left-half region is wide on a landscape window and tall on a
        // portrait one.
        assert_eq!(left.aspect(), 640.0 / 720.0);
        let portrait = CameraViewport::relative(0.0, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((720, 1280))
            .expect("resolves");
        assert_eq!(portrait.aspect(), 360.0 / 1280.0);

        // A corner overlay.
        let corner = CameraViewport::relative(0.75, 0.75, 0.25, 0.25)
            .expect("valid")
            .resolve((800, 600))
            .expect("resolves");
        assert_eq!(
            corner,
            ViewportRect {
                x: 600,
                y: 450,
                width: 200,
                height: 150
            }
        );
    }

    #[test]
    fn camera_viewport_clamps_pixel_regions_to_the_surface() {
        // Pixel regions clamp into the surface; a region fully outside is gone.
        let px = CameraViewport::pixels(10, 20, 100, 50)
            .expect("valid")
            .resolve((800, 600));
        assert_eq!(
            px,
            Some(ViewportRect {
                x: 10,
                y: 20,
                width: 100,
                height: 50
            })
        );
        assert_eq!(
            CameraViewport::pixels(790, 590, 100, 100)
                .expect("valid")
                .resolve((800, 600)),
            Some(ViewportRect {
                x: 790,
                y: 590,
                width: 10,
                height: 10
            })
        );
        assert_eq!(
            CameraViewport::pixels(800, 0, 10, 10)
                .expect("valid")
                .resolve((800, 600)),
            None
        );
        assert_eq!(
            CameraViewport::pixels(0, 0, 10, 10)
                .expect("valid")
                .resolve((0, 0)),
            None,
            "a zero surface has no region"
        );
    }

    #[test]
    fn camera_viewport_resolve_handles_invalid_direct_relative_values() {
        for bad in [
            CameraViewport::Relative {
                x: 0.8,
                y: 0.0,
                width: -0.5,
                height: 1.0,
            },
            CameraViewport::Relative {
                x: -0.2,
                y: 0.0,
                width: 0.5,
                height: 1.0,
            },
            CameraViewport::Relative {
                x: 0.5,
                y: 0.0,
                width: f32::NAN,
                height: 1.0,
            },
            CameraViewport::Relative {
                x: 0.0,
                y: 0.0,
                width: f32::INFINITY,
                height: 1.0,
            },
        ] {
            assert_eq!(bad.resolve((800, 600)), None, "{bad:?} must not resolve");
        }
    }
}
