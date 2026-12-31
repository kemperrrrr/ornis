//! Records every IK solve, then every attach, in one compute pass each.
//!
//! One compute pass per root inflates the command buffer. At a few thousand
//! roots the queue drops the submit, and the frame never reaches the GPU.

use super::stage::IkBuffers;
use super::{
    EFFECTORS_BINDING, IkCompute, IkDraw, LOCALS_BINDING, PALETTES_BINDING, PER_OBJECTS_BINDING,
    ROOTS_BINDING, SCRATCH_BINDING, SKELETON_BINDING, SLOTS_BINDING, WORKGROUP, bind_entry,
    dispatch,
};

/// One cached bind group keyed by every buffer it binds.
struct CachedBind {
    buffers: IkBuffers,
    palette: wgpu::Buffer,
    per_object: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

impl CachedBind {
    fn matches(
        &self,
        buffers: &IkBuffers,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) -> bool {
        self.buffers.roots == buffers.roots
            && self.buffers.locals == buffers.locals
            && self.buffers.skeleton == buffers.skeleton
            && self.buffers.effectors == buffers.effectors
            && self.buffers.scratch == buffers.scratch
            && self.buffers.slots == buffers.slots
            && self.palette == *palette
            && self.per_object == *per_object
    }
}

/// Last crowd bind group, created once per distinct buffer set.
#[derive(Default)]
pub(super) struct CrowdBindCache(std::sync::Mutex<Option<CachedBind>>);

impl CrowdBindCache {
    fn bind(
        &self,
        buffers: &IkBuffers,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
        create: impl FnOnce() -> wgpu::BindGroup,
    ) -> wgpu::BindGroup {
        let mut cache = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(cached) = cache.as_ref()
            && cached.matches(buffers, palette, per_object)
        {
            return cached.bind.clone();
        }
        let bind = create();
        *cache = Some(CachedBind {
            buffers: buffers.clone(),
            palette: palette.clone(),
            per_object: per_object.clone(),
            bind: bind.clone(),
        });
        bind
    }
}

impl IkCompute {
    /// Records every solve in one compute pass.
    ///
    /// Each draw still binds its own buffers. A draw with no roots is skipped.
    pub fn record_solves(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&IkDraw],
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) {
        self.record_draws(device, encoder, draws, palette, per_object, false);
    }

    /// Records every attach dispatch in one compute pass, after every solve.
    pub fn record_attaches(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&IkDraw],
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) {
        let live = draws
            .iter()
            .filter(|draw| draw.root_count > 0 && draw.palette_attaches)
            .count();
        if live == 1 {
            if let Some(draw) = draws
                .iter()
                .find(|draw| draw.root_count > 0 && draw.palette_attaches)
            {
                self.record_attach(device, encoder, draw, palette, per_object);
            }
            return;
        }
        self.record_draws(device, encoder, draws, palette, per_object, true);
    }

    /// Records the crowd solve, then the attach pass when any root patches a
    /// palette. Both passes bind the same shared buffers.
    pub fn record_crowd(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        crowd: &super::IkCrowd,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) {
        if crowd.root_count == 0 {
            return;
        }
        let bind = self
            .crowd_bind
            .bind(crowd.buffers(), palette, per_object, || {
                self.bind_buffers(device, crowd.buffers(), palette, per_object)
            });
        dispatch(encoder, &self.pipeline, &bind, crowd.root_count);
        if crowd.palette_attaches {
            dispatch(encoder, &self.attach_pipeline, &bind, crowd.root_count);
        }
    }

    /// One bind group over a shared buffer set: the crowd pass binds every
    /// root through this group.
    pub(super) fn bind_buffers(
        &self,
        device: &wgpu::Device,
        buffers: &IkBuffers,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ik pre-pass bind group"),
            layout: &self.layout,
            entries: &[
                bind_entry(ROOTS_BINDING, buffers.roots.as_entire_binding()),
                bind_entry(LOCALS_BINDING, buffers.locals.as_entire_binding()),
                bind_entry(SKELETON_BINDING, buffers.skeleton.as_entire_binding()),
                bind_entry(EFFECTORS_BINDING, buffers.effectors.as_entire_binding()),
                bind_entry(SCRATCH_BINDING, buffers.scratch.as_entire_binding()),
                bind_entry(PALETTES_BINDING, palette.as_entire_binding()),
                bind_entry(SLOTS_BINDING, buffers.slots.as_entire_binding()),
                bind_entry(PER_OBJECTS_BINDING, per_object.as_entire_binding()),
            ],
        })
    }

    fn record_draws(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&IkDraw],
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
        attach: bool,
    ) {
        let pipeline = if attach {
            &self.attach_pipeline
        } else {
            &self.pipeline
        };
        let selected: Vec<&IkDraw> = draws
            .iter()
            .filter(|draw| draw.root_count > 0 && (!attach || draw.palette_attaches))
            .copied()
            .collect();
        if selected.is_empty() {
            return;
        }
        let binds: Vec<wgpu::BindGroup> = selected
            .iter()
            .map(|draw| self.bind_group(device, draw, palette, per_object))
            .collect();
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(pipeline);
        for (draw, bind) in selected.iter().zip(&binds) {
            pass.set_bind_group(0, bind, &[]);
            pass.dispatch_workgroups(draw.root_count.div_ceil(WORKGROUP), 1, 1);
        }
    }
}
