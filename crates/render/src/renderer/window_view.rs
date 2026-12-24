//! Output region of a window camera pass: which part of the presented
//! target it draws into, and whether it keeps what earlier cameras drew
//! (#490).
//!
//! The state is scoped like [`Renderer3D::set_output_format`]: a render
//! path sets it before recording one camera pass and resets it after, so
//! texture-camera passes (whole texture, cleared) and window passes
//! (region, first one cleared) never inherit each other's settings.
//!
//! Setting the wgpu viewport is what makes the region meaningful: the
//! fullscreen passes map the whole image into the region instead of
//! cropping it, and the scissor keeps the write inside it.

use super::{Renderer3D, read_lock, write_lock};
use ornis_assets::scene::ViewportRect;

/// Region and load policy of the next target write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowView {
    /// Pixel region, `None` for the whole target.
    pub viewport: Option<ViewportRect>,
    /// Keep the target's content instead of clearing it: a later camera
    /// draws over earlier views instead of erasing them.
    pub load: bool,
}

impl Renderer3D {
    /// Sets the region and load policy of the following target writes.
    ///
    /// `(None, false)` is the default: the whole target, cleared. A host
    /// rendering several window cameras calls this before each pass with
    /// the camera's region and `load = true` for every pass after the
    /// first, then resets it.
    pub fn set_window_view(&self, viewport: Option<ViewportRect>, load: bool) {
        *write_lock(&self.window_view) = WindowView { viewport, load };
    }

    /// The current region and load policy.
    pub(crate) fn window_view(&self) -> WindowView {
        *read_lock(&self.window_view)
    }

    /// Color attachment of a pass writing the presented target under the
    /// current window view: clears it for the first view, loads it for the
    /// following ones.
    pub(crate) fn window_color_attachment<'a>(
        &self,
        view: &'a wgpu::TextureView,
    ) -> wgpu::RenderPassColorAttachment<'a> {
        let window = self.window_view();
        wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: if window.load {
                    wgpu::LoadOp::Load
                } else {
                    wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 1.0,
                    })
                },
                store: wgpu::StoreOp::Store,
            },
        }
    }

    /// Confines `pass` to the window view's region when one is set.
    pub(crate) fn confine_to_window_view(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(viewport) = self.window_view().viewport {
            pass.set_viewport(
                viewport.x as f32,
                viewport.y as f32,
                viewport.width as f32,
                viewport.height as f32,
                0.0,
                1.0,
            );
            pass.set_scissor_rect(viewport.x, viewport.y, viewport.width, viewport.height);
        }
    }

    /// Runs `f` with the window view temporarily reset to the full target
    /// (cleared), restoring the previous view afterwards.
    ///
    /// Anti-aliasing plans composite into an intermediate `LdrLayer` before
    /// the final pass writes the presented target: the intermediate pass must
    /// fill `LdrLayer` instead of confining it twice.
    pub(crate) fn with_full_target<R>(&self, f: impl FnOnce() -> R) -> R {
        let saved = self.window_view();
        if saved.viewport.is_none() && !saved.load {
            return f();
        }
        struct Restore<'a>(&'a Renderer3D, WindowView);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set_window_view(self.1.viewport, self.1.load);
            }
        }
        self.set_window_view(None, false);
        let _restore = Restore(self, saved);
        f()
    }
}
