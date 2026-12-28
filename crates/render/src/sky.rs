//! Sky and environment maps: re-exported from `ornis-render-sky`.

pub use ornis_render_sky::sky::*;

#[cfg(test)]
mod tests {
    fn sky_bytes_renderer() -> Option<crate::Renderer3D> {
        let (device, _queue) = crate::try_headless_device()?;
        let edge = 8;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: edge,
            height: edge,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            view_formats: Vec::new(),
            desired_maximum_frame_latency: 1,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        Some(crate::Renderer3D::new(&device, &config, 1))
    }

    #[test]
    fn registered_hdri_bytes_round_trip_on_the_renderer() {
        let Some(mut renderer) = sky_bytes_renderer() else {
            return;
        };
        renderer.set_sky_scene_dir(Some(std::env::temp_dir()));
        assert_eq!(
            renderer.sky_scene_dir(),
            Some(std::env::temp_dir().as_path())
        );
        renderer.set_sky_hdri_bytes("studio.hdr", vec![1, 2, 3]);
        assert_eq!(renderer.sky_hdri_bytes("studio.hdr"), Some(&[1, 2, 3][..]));
        assert!(renderer.sky_hdri_bytes("other.hdr").is_none());
    }
}
