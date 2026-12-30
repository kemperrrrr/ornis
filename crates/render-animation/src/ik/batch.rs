//! Records every IK solve, then every attach, in one compute pass each.
//!
//! One compute pass per root inflates the command buffer. At a few thousand
//! roots the queue drops the submit, and the frame never reaches the GPU.

use super::{IkCompute, IkDraw, WORKGROUP};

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
