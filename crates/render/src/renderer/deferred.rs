// qual:allow(srp, file_length=340) reason: "legacy and textured deferred lighting share one bind-group encoder"
//! Deferred frame assembly: the fullscreen lighting pass plus `render_deferred_frame`/`render_scene`, the all-in-one frame drivers.
use super::*;

/// Black HDR so a missing textured pipeline does not leave the previous frame.
fn clear_hdr_target(encoder: &mut wgpu::CommandEncoder, output: &wgpu::TextureView) {
    let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("lighting clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: output,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

enum LightingAo<'a> {
    Legacy(Option<&'a wgpu::TextureView>),
    Textured {
        material: Option<&'a wgpu::TextureView>,
        screen: Option<&'a wgpu::TextureView>,
    },
}

/// The lighting pipeline and the bind-group layout it was created with.
///
/// Passed as one value so a call site cannot pair a pipeline with the other
/// variant's layout.
struct LightingPipeline<'a> {
    pipeline: &'a wgpu::RenderPipeline,
    layout: &'a wgpu::BindGroupLayout,
}
/// Full-screen deferred lighting pass: reads the five g-buffer targets +
/// depth, evaluates the PBR BRDF, writes the HDR color image.
pub struct LightingPass {
    /// Full-screen triangle-strip pipeline writing Rgba16Float HDR.
    pipeline: wgpu::RenderPipeline,
    /// Opt-in pipeline reading textured material data at this sample count.
    textured_pipeline: Option<wgpu::RenderPipeline>,
    /// Bindings: camera/lighting/material buffers, 5 gbuffer views, depth, sampler.
    bind_group_layout: wgpu::BindGroupLayout,
    /// Textured bindings include the emissive-factor layer.
    textured_bind_group_layout: Option<wgpu::BindGroupLayout>,
    /// Linear sampler for gbuffer fetches (MSAA resolve handled upstream).
    sampler: wgpu::Sampler,
}

impl Renderer3D {
    // qual:allow(complexity, max_function_lines=145) reason: "legacy and textured layouts plus their shared pipeline descriptor"
    // qual:allow(dry, boilerplate) reason: "the textured pipeline copies the legacy descriptor and replaces the shader and the layout"
    pub(super) fn create_lighting_pass(
        device: &wgpu::Device,
        output_view: &wgpu::TextureView,
        sample_count: u32,
    ) -> LightingPass {
        // Layout entries come from the pass resource table — the same table
        // that generates the WGSL declarations, so shader and layout agree.
        // Depth, material-id and the normal stay multisampled at 4x (the
        // normal must not box-filter the octahedral clear into +Z). Other
        // float layers bind the single-sample resolve.
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> =
            shaders::lighting_generated::LIGHTING_RESOURCES
                .iter()
                .map(|r| {
                    shaders::bgl_entry(
                        r,
                        shaders::lighting_generated::per_sample_flag(
                            sample_count,
                            shaders::lighting_generated::keeps_per_sample(r.name, &r.kind),
                        ),
                    )
                })
                .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lighting bind group layout"),
            entries: &bgl_entries,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lighting sampler"),
            ..crate::flags::SamplerKind::LinearClamp.descriptor()
        });

        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lighting vertex (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(
                shaders::lighting_generated::wgsl_vertex_source(),
            )),
        });

        let fs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lighting fragment (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(
                shaders::lighting_generated::wgsl_source_for_samples(sample_count),
            )),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lighting pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let make_pipeline =
            |fragment_module: &wgpu::ShaderModule, entry: &str, layout: &wgpu::PipelineLayout| {
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("lighting pipeline"),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module: &vs_module,
                        entry_point: Some(shaders::lighting_generated::VS_ENTRY),
                        buffers: &[],
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: fragment_module,
                        entry_point: Some(entry),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: output_view.texture().format(),
                            blend: Some(wgpu::BlendState::REPLACE),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                    }),
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleStrip,
                        strip_index_format: None,
                        front_face: wgpu::FrontFace::Ccw,
                        cull_mode: None,
                        unclipped_depth: false,
                        polygon_mode: wgpu::PolygonMode::Fill,
                        conservative: false,
                    },
                    depth_stencil: None,
                    // Fullscreen pass over resolved layers: single-sample in all
                    // modes (the output target is single-sample; see `new`).
                    multisample: wgpu::MultisampleState {
                        count: SINGLE_SAMPLE_COUNT,
                        mask: !0,
                        alpha_to_coverage_enabled: false,
                    },
                    multiview_mask: None,
                    cache: None,
                })
            };
        let pipeline = make_pipeline(
            &fs_module,
            if sample_count <= 1 {
                shaders::lighting_generated::LIGHTING_1X_ENTRY
            } else {
                shaders::lighting_generated::LIGHTING_MSAA_ENTRY
            },
            &pipeline_layout,
        );
        let (textured_source, textured_entry) = if sample_count <= 1 {
            (
                shaders::lighting_generated::LIGHTING_TEXTURED_1X,
                shaders::lighting_generated::LIGHTING_TEXTURED_1X_ENTRY,
            )
        } else {
            (
                shaders::lighting_generated::LIGHTING_TEXTURED_MSAA,
                shaders::lighting_generated::LIGHTING_TEXTURED_MSAA_ENTRY,
            )
        };
        let mut textured_entries = bgl_entries.clone();
        textured_entries.push(shaders::bgl_entry(
            &shaders::lighting_generated::TEXTURED_EMISSIVE_RESOURCE,
            false,
        ));
        let textured_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textured lighting bind group layout"),
            entries: &textured_entries,
        });
        let textured_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("textured lighting pipeline layout"),
            bind_group_layouts: &[Some(&textured_bgl)],
            immediate_size: 0,
        });
        let textured_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("textured lighting fragment (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(textured_source)),
        });
        let textured_pipeline = Some(make_pipeline(
            &textured_module,
            textured_entry,
            &textured_layout,
        ));
        let textured_bind_group_layout = Some(textured_bgl);

        LightingPass {
            pipeline,
            textured_pipeline,
            bind_group_layout,
            textured_bind_group_layout,
            sampler,
        }
    }

    /// Record the deferred lighting pass: reconstructs surface data from the
    /// g-buffer in `g`, evaluates the OpenPBR BRDF and writes HDR color into `output`.
    ///
    /// `ao` is the blurred half-res occlusion factor (sampled with the
    /// lighting sampler, so it bilinearly upsamples): it modulates only the
    /// ambient and IBL terms. `None` binds the white fallback (exact
    /// identity), so AO-free frames render pixel-identical to before.
    ///
    /// In MSAA mode albedo, world position and material params are sampled
    /// from the renderer's stored resolve textures. Depth, material-id and
    /// the normal bind the multisampled `g` views: interior pixels shade
    /// sample 0, and edge pixels average only covered samples so a cleared
    /// octahedral `(0, 0)` (which decodes to +Z) cannot fringe the
    /// silhouette. `g` must be the renderer's own MSAA views in that mode,
    /// as [`render_scene`](Self::render_scene) passes. At 1x every binding
    /// is `g` itself.
    pub fn render_lighting(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        output: &wgpu::TextureView,
        ao: Option<&wgpu::TextureView>,
    ) {
        self.render_lighting_impl(
            device,
            encoder,
            g,
            output,
            LightingAo::Legacy(ao),
            LightingPipeline {
                pipeline: &self.lighting_pass.pipeline,
                layout: &self.lighting_pass.bind_group_layout,
            },
        );
    }

    /// Shade a 1x g-buffer written by [`Self::render_gbuffer_textured`] or
    /// [`Self::render_gbuffer_mixed`].
    ///
    /// The caller supplies material AO; absent AO binds white. For separate
    /// screen-space AO use [`Self::render_lighting_textured_with_ao`].
    /// The g-buffer's unorm base colour is clamped and quantized.
    /// Its world-position XY and material-params Z contain linear emissive
    /// texture factors; material emission remains HDR and is not occluded.
    /// For mixed draws the same quantization applies to untextured geometry;
    /// use [`Self::render_lighting`] for the unchanged texture-off path.
    /// At 4×, normals, depth and material ids stay per sample. Colour,
    /// emissive factors and occlusion use the renderer's resolves. TAA motion
    /// targets are not part of this path.
    ///
    /// # Errors
    /// Returns an error if the textured pipeline was not created.
    pub fn render_lighting_textured(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        output: &wgpu::TextureView,
        ao: Option<&wgpu::TextureView>,
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        self.render_lighting_textured_with_ao(device, encoder, g, output, ao, None)
    }

    /// Shade a textured 1x g-buffer with independent material and
    /// screen-space AO. Each missing factor binds white; the shader multiplies
    /// both and applies the result to ambient and IBL, not direct light.
    ///
    /// # Errors
    /// Returns an error if the textured pipeline was not created. The output
    /// is cleared to black before that error returns.
    #[allow(clippy::too_many_arguments)]
    // qual:allow(srp, max_parameters=6) reason: "the device, the encoder, the g-buffer, the output and the two AO views"
    pub fn render_lighting_textured_with_ao(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        output: &wgpu::TextureView,
        material_ao: Option<&wgpu::TextureView>,
        screen_ao: Option<&wgpu::TextureView>,
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        let Some((pipeline, layout)) = self
            .lighting_pass
            .textured_pipeline
            .as_ref()
            .zip(self.lighting_pass.textured_bind_group_layout.as_ref())
        else {
            clear_hdr_target(encoder, output);
            return Err(crate::frame_exec::TexturedFrameError::PipelineNotInitialized);
        };
        self.render_lighting_impl(
            device,
            encoder,
            g,
            output,
            LightingAo::Textured {
                material: material_ao,
                screen: screen_ao,
            },
            LightingPipeline { pipeline, layout },
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    // qual:allow(complexity, max_function_lines=123) reason: "two binding tables and one render pass"
    // qual:allow(srp, max_parameters=6) reason: "pass resources plus the pipeline and its layout"
    fn render_lighting_impl(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        output: &wgpu::TextureView,
        ao: LightingAo<'_>,
        pipeline: LightingPipeline<'_>,
    ) {
        // The bind group is rebuilt per frame: gbuffer views come from the
        // render-plan pool (transient) or from persistent textures, and the
        // material buffer may have grown since the last frame.
        // Binding numbers come from the table; only the name → live
        // resource mapping is written out here.
        let material = read_lock(&self.material_buffer);
        // Resolve views in MSAA mode, pass-through views at 1x (the helper
        // returns `g`'s own view there, so the 1x bind group is unchanged).
        // The normal stays on the multisampled view: lighting loads each
        // sample instead of the hardware box filter.
        let resolves = self.gbuffer.resolves.as_ref();
        let albedo_view = resolves.map_or(g.albedo, |r| &r.albedo_view);
        let normal_view = g.normal;
        // The textured shader reconstructs world position from depth and
        // repurposes binding 6 for material AO; the legacy binding is unchanged.
        let is_textured = matches!(ao, LightingAo::Textured { .. });
        let (world_position_view, screen_ao) = match ao {
            LightingAo::Legacy(screen) => (
                resolves.map_or(g.world_position, |r| &r.world_position_view),
                screen,
            ),
            LightingAo::Textured { material, screen } => {
                let resolved = resolves.map(|resolves| &resolves.occlusion_view);
                (
                    resolved.unwrap_or_else(|| material.unwrap_or_else(|| self.ao_white_view())),
                    screen,
                )
            }
        };
        let material_params_view = resolves.map_or(g.material_params, |r| &r.material_params_view);
        let mut resources = shaders::lighting_generated::LIGHTING_RESOURCES.to_vec();
        if is_textured {
            resources.push(shaders::lighting_generated::TEXTURED_EMISSIVE_RESOURCE);
        }
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lighting bind group (frame)"),
            layout: pipeline.layout,
            entries: &shaders::bind_group_entries(&resources, |r| match r.name {
                "camera" => Some(self.camera_buffer.as_entire_binding()),
                "lighting" => Some(self.lighting_buffer.as_entire_binding()),
                "materials" => Some(material.as_entire_binding()),
                "albedo_tex" => Some(wgpu::BindingResource::TextureView(albedo_view)),
                "normal_tex" => Some(wgpu::BindingResource::TextureView(normal_view)),
                "material_id_tex" => Some(wgpu::BindingResource::TextureView(g.material_id)),
                "world_pos_tex" => Some(wgpu::BindingResource::TextureView(world_position_view)),
                "mat_params_tex" => Some(wgpu::BindingResource::TextureView(material_params_view)),
                "emissive_rg_tex" => Some(wgpu::BindingResource::TextureView(
                    resolves.map_or(g.world_position, |resolves| &resolves.world_position_view),
                )),
                "depth_tex" => Some(wgpu::BindingResource::TextureView(g.depth)),
                "lighting_sampler" => {
                    Some(wgpu::BindingResource::Sampler(&self.lighting_pass.sampler))
                }
                "shadow_tex" => Some(wgpu::BindingResource::TextureView(
                    self.shadow_sample_view(),
                )),
                "csm_tex" => Some(wgpu::BindingResource::TextureView(&self.csm_array_view)),
                "shadow_sampler" => Some(wgpu::BindingResource::Sampler(&self.shadow_sampler)),
                "shadow_cube_tex" => Some(wgpu::BindingResource::TextureView(
                    &self.shadow_cube_array_view,
                )),
                "prefilter_cube" | "irradiance_cube" | "brdf_lut" | "ibl_sampler" => {
                    self.ibl.binding(r.name)
                }
                "ao_tex" => Some(wgpu::BindingResource::TextureView(
                    screen_ao.unwrap_or_else(|| self.ao_white_view()),
                )),
                "ies_atlas" => Some(wgpu::BindingResource::TextureView(self.ies_atlas.view())),
                _ => self.clusters.entry(r.name),
            })
            .unwrap_or_default(),
        });

        self.encode_ibl_if_needed(encoder);
        self.dispatch_light_clusters(encoder);
        self.encode_ao_white_if_needed(encoder);
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("lighting pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        rpass.set_pipeline(pipeline.pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }

    /// Deferred frame whose CSM layers are constant depths instead of a
    /// shadow pre-pass. `depths[i]` is cleared into cascade `i` after the
    /// g-buffer and before lighting, so a probe can tell which layer the
    /// shader sampled.
    #[cfg(test)]
    pub(crate) fn render_deferred_with_csm_depths(
        &self,
        context: crate::render_backend::RenderContext<'_>,
        mesh: &Mesh,
        instance_count: u32,
        depths: [f32; CSM_CASCADES],
    ) {
        let g = self.scene_gbuffer_targets();
        self.render_gbuffer(context.device, context.encoder, &g, mesh, instance_count);
        self.mark_csm_depths(context.encoder, depths);
        self.render_lighting(
            context.device,
            context.encoder,
            &g,
            &self.pbr_texture_view,
            None,
        );
        self.render_composite(
            context.device,
            context.queue,
            context.encoder,
            CompositeInputs {
                target: context.target,
                hdr: &self.pbr_texture_view,
                hdr_fwd: &self.pbr_texture_view,
                bloom: &self.pbr_texture_view,
                bloom_intensity: 0.0,
                mode: 0,
                depth: Some(g.depth),
            },
            self.frame_dt_seconds(),
        );
    }

    /// Clear every cascade layer to the matching constant depth.
    #[cfg(test)]
    fn mark_csm_depths(&self, encoder: &mut wgpu::CommandEncoder, depths: [f32; CSM_CASCADES]) {
        for (layer, depth) in depths.iter().enumerate() {
            self.clear_csm_layer_for_tests(encoder, layer as u32, *depth);
        }
    }

    /// Deferred g-buffer plus lighting into `target`, without the forward
    /// pass. Test-only: the edge probe needs the deferred term alone.
    #[cfg(test)]
    pub(crate) fn render_deferred_frame(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        mesh: &Mesh,
    ) {
        let g = self.scene_gbuffer_targets();
        self.render_gbuffer(device, encoder, &g, mesh, 1);
        self.render_lighting(device, encoder, &g, &self.pbr_texture_view, None);
        self.render_composite(
            device,
            queue,
            encoder,
            CompositeInputs {
                target,
                hdr: &self.pbr_texture_view,
                hdr_fwd: &self.pbr_texture_view,
                bloom: &self.pbr_texture_view,
                bloom_intensity: 0.0,
                mode: 0,
                depth: Some(g.depth),
            },
            self.frame_dt_seconds(),
        );
    }

    /// Test-only profiling hook: the g-buffer targets
    /// [`render_scene`](Self::render_scene) draws into (no motion, no
    /// previous depth), so the frame-culling A/B (#337 review F-02) submits
    /// the g-buffer and shadow passes apart and times each.
    // qual:api — external consumer is the frame-culling A/B test (separate crate root), invisible to the in-crate call graph.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn profile_gbuffer_targets(&self) -> GbufferTargets<'_> {
        self.scene_gbuffer_targets()
    }

    /// The renderer's persistent g-buffer targets without motion or
    /// previous depth: the targets of the legacy all-in-one frames.
    fn scene_gbuffer_targets(&self) -> GbufferTargets<'_> {
        GbufferTargets {
            albedo: &self.gbuffer.albedo_view,
            normal: &self.gbuffer.normal_view,
            material_id: &self.gbuffer.material_id_view,
            world_position: &self.gbuffer.world_position_view,
            material_params: &self.gbuffer.material_params_view,
            depth: &self.gbuffer.depth_view,
            motion: None,
            previous_depth: None,
        }
    }

    /// All-in-one legacy frame on the renderer's persistent targets:
    /// gbuffer -> lighting -> forward -> composite straight into `target`.
    /// The render-graph path (`frame_exec`) supersedes this for plan-driven
    /// execution, but it remains the reference hybrid pipeline.
    pub fn render_scene(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
    ) {
        // One non-blocking reap per frame: the previous frame's occupancy
        // publishes here when its map is done; this frame arms the next.
        self.poll_cluster_stats(device);
        let g = self.scene_gbuffer_targets();
        self.render_gbuffer(device, encoder, &g, mesh, instance_count);
        // Depth pre-passes for shadowed lights (no-op when none).
        self.render_shadows(device, encoder, mesh, instance_count);
        self.render_lighting(device, encoder, &g, &self.pbr_texture_view, None);
        self.render_sky(device, encoder, &self.pbr_texture_view, g.depth);
        self.render_forward(
            encoder,
            &self.gbuffer.depth_view,
            &self.forward_pass.color_view,
            mesh,
            instance_count,
            false,
        );
        self.render_composite(
            device,
            queue,
            encoder,
            CompositeInputs {
                target,
                hdr: &self.pbr_texture_view,
                // In MSAA mode the forward pass resolved into the stored
                // single-sample view; at 1x that view does not exist and the
                // color view is sampled directly (unchanged).
                hdr_fwd: self
                    .forward_pass
                    .resolve_view
                    .as_ref()
                    .unwrap_or(&self.forward_pass.color_view),
                bloom: &self.pbr_texture_view,
                bloom_intensity: 0.0,
                // Legacy path always runs the hybrid mix.
                mode: 2,
                depth: Some(g.depth),
            },
            self.frame_dt_seconds(),
        );
    }
}

#[cfg(test)]
mod lighting_clear_tests {
    use super::GbufferTargets;

    #[test]
    fn a_missing_textured_pipeline_clears_the_hdr_target() {
        let Some((device, queue)) = crate::try_headless_device() else {
            return;
        };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: 4,
            height: 4,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let mut renderer = super::Renderer3D::new(&device, &config, 1);
        renderer.lighting_pass.textured_pipeline = None;
        renderer.lighting_pass.textured_bind_group_layout = None;
        let output = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hdr probe"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = output.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("paint hdr red"),
        });
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("red"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::RED),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        queue.submit(std::iter::once(encoder.finish()));
        let g = GbufferTargets {
            albedo: &view,
            normal: &view,
            material_id: &view,
            world_position: &view,
            material_params: &view,
            depth: &view,
            motion: None,
            previous_depth: None,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("missing lighting"),
        });
        let error = renderer
            .render_lighting_textured(&device, &mut encoder, &g, &view, None)
            .expect_err("the default renderer has no textured lighting pipeline");
        assert!(matches!(
            error,
            crate::frame_exec::TexturedFrameError::PipelineNotInitialized
        ));
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hdr readback"),
            size: 256,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &output,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: Some(1),
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));
        let slice = readback.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("readback poll");
        rx.recv().unwrap().expect("map");
        let bytes = slice.get_mapped_range().expect("mapped range");
        assert_eq!(&bytes[..6], &[0, 0, 0, 0, 0, 0]);
        assert_eq!(&bytes[6..8], &[0x00, 0x3C]);
    }
}
