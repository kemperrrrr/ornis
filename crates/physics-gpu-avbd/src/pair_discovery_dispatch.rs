//! Staging, dispatch, and readback execution for [`GpuPairDiscovery`].

use ornis_gpu_avbd::broadphase::{COUNTER_HEADER, DISCOVERED_WORDS, PIN_EDGE_WORDS};

use super::codec::{bitonic_stage_shifts, pack_existing_table};
use super::pipeline::{
    KEY_RECORD_BYTES, NARROW_PIPELINE_INDEX, SHADER_ENTRIES, SORT_INIT_PIPELINE_INDEX,
    SORT_PIPELINE_INDEX, WORD_BYTES, check_buffer_bytes, create_bind_group, create_storage_buffer,
};
use super::types::{
    ENTRY_BINDINGS, GpuPairBody, GpuPairDiscoveryError, GpuPairDiscoveryInput, WORKGROUP,
    next_power_of_two,
};
use super::{GpuPairDiscovery, PinEdgesState, ReadbackBuffers};
use crate::runtime::{GpuDispatchError, await_map};

impl GpuPairDiscovery {
    pub(super) fn ensure_pin_edges(
        &self,
        pin_count: u32,
    ) -> Result<std::sync::MutexGuard<'_, PinEdgesState>, GpuPairDiscoveryError> {
        let mut state = self
            .pin_edges
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if pin_count > state.capacity {
            let new_cap = next_power_of_two(pin_count);
            let bytes = check_buffer_bytes(
                "pin edge buffer size",
                new_cap as u64 * PIN_EDGE_WORDS as u64 * WORD_BYTES,
                self.buffer_limit,
            )?;
            let buf = create_storage_buffer(&self.device, "physics_avbd_bp_pin_edges", bytes);
            let buffers = [
                &self.counters_buf,
                &self.bodies_buf,
                &self.grid_buf,
                &self.candidates_buf,
                &buf,
                &self.existing_buf,
                &self.discovered_buf,
            ];
            let bind_group = create_bind_group(
                &self.device,
                SHADER_ENTRIES[NARROW_PIPELINE_INDEX],
                &self.narrow_bind_group_layout,
                &self.uniform_buf,
                &buffers,
                ENTRY_BINDINGS[NARROW_PIPELINE_INDEX],
            );
            state.buf = buf;
            state.bind_group = bind_group;
            state.capacity = new_cap;
        }
        Ok(state)
    }

    pub(super) fn validate_counts(
        &self,
        input: &GpuPairDiscoveryInput,
    ) -> Result<(u32, u32), GpuPairDiscoveryError> {
        let bodies =
            u32::try_from(input.bodies.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: input.bodies.len() as u64,
                capacity: self.max_bodies as u64,
            })?;
        if bodies > self.max_bodies {
            return Err(GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: bodies as u64,
                capacity: self.max_bodies as u64,
            });
        }
        let pin_count =
            u32::try_from(input.pin_edges.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "pin edge count",
                needed: input.pin_edges.len() as u64,
                capacity: u32::MAX as u64,
            })?;
        Ok((bodies, pin_count))
    }

    pub(super) fn check_workgroup_limits(&self) -> Result<(), GpuPairDiscoveryError> {
        let actual = self.device.limits().max_compute_workgroups_per_dimension;
        for required in [
            self.candidates_cap.div_ceil(WORKGROUP),
            (self.sort_capacity / 2).div_ceil(WORKGROUP),
        ] {
            if required > actual {
                return Err(GpuDispatchError::WorkgroupLimit { required, actual }.into());
            }
        }
        Ok(())
    }

    pub(super) fn stage_and_submit(
        &self,
        input: &GpuPairDiscoveryInput,
        bodies: u32,
        pin_count: u32,
        pin_state: &PinEdgesState,
    ) -> Result<(), GpuPairDiscoveryError> {
        let (table_words, existing_words) =
            pack_existing_table(&input.existing, self.sort_capacity)?;
        let body_words: Vec<f32> = input
            .bodies
            .iter()
            .flat_map(GpuPairBody::to_words)
            .collect();
        let pin_words: Vec<u32> = input.pin_edges.iter().flat_map(|&(a, b)| [a, b]).collect();
        self.queue
            .write_buffer(&self.bodies_buf, 0, bytemuck::cast_slice(&body_words));
        self.queue
            .write_buffer(&pin_state.buf, 0, bytemuck::cast_slice(&pin_words));
        self.queue
            .write_buffer(&self.existing_buf, 0, bytemuck::cast_slice(&existing_words));

        let mut uniforms = [
            bodies,
            pin_count,
            table_words,
            self.cells,
            self.slot_cap,
            self.candidates_cap,
            self.sort_capacity,
            0u32,
        ];
        self.queue
            .write_buffer(&self.uniform_buf, 0, bytemuck::cast_slice(&uniforms));
        let stage_shifts = bitonic_stage_shifts(self.sort_capacity, self.uniform_align);
        for &(offset, packed) in &stage_shifts {
            uniforms[7] = packed;
            self.queue
                .write_buffer(&self.uniform_buf, offset, bytemuck::cast_slice(&uniforms));
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_bp_encoder"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_bp_pass"),
                timestamp_writes: None,
            });
            let mut dispatch = |index: usize, groups: u32, offset: u32| {
                let group = if index == NARROW_PIPELINE_INDEX {
                    &pin_state.bind_group
                } else {
                    &self.bind_groups[index]
                };
                pass.set_pipeline(&self.pipelines[index]);
                pass.set_bind_group(0, group, &[offset]);
                pass.dispatch_workgroups(groups, 1, 1);
            };
            let body_groups = bodies.max(1).div_ceil(WORKGROUP);
            dispatch(0, 1, 0);
            dispatch(1, body_groups, 0);
            dispatch(2, body_groups, 0);
            dispatch(
                NARROW_PIPELINE_INDEX,
                self.candidates_cap.div_ceil(WORKGROUP),
                0,
            );
            dispatch(
                SORT_INIT_PIPELINE_INDEX,
                self.sort_capacity.div_ceil(WORKGROUP),
                0,
            );
            let sort_groups = (self.sort_capacity / 2).div_ceil(WORKGROUP);
            for &(offset, _) in &stage_shifts {
                dispatch(SORT_PIPELINE_INDEX, sort_groups, offset as u32);
            }
        }
        encoder.copy_buffer_to_buffer(
            &self.counters_buf,
            0,
            &self.readback_counters,
            0,
            COUNTER_HEADER as u64 * WORD_BYTES,
        );
        encoder.copy_buffer_to_buffer(
            &self.candidates_buf,
            0,
            &self.readback_keys,
            0,
            self.sort_capacity as u64 * KEY_RECORD_BYTES,
        );
        encoder.copy_buffer_to_buffer(
            &self.discovered_buf,
            0,
            &self.readback_discovered,
            0,
            self.sort_capacity as u64 * DISCOVERED_WORDS as u64 * WORD_BYTES,
        );
        self.queue.submit(Some(encoder.finish()));
        Ok(())
    }

    pub(super) fn readback_buffers(&self) -> Result<ReadbackBuffers, GpuDispatchError> {
        let counters_view = self.readback_counters.slice(..);
        let keys_view = self.readback_keys.slice(..);
        let discovered_view = self.readback_discovered.slice(..);
        await_map(&self.device, &counters_view)?;
        await_map(&self.device, &keys_view)?;
        await_map(&self.device, &discovered_view)?;
        let res = (|| -> Result<ReadbackBuffers, GpuDispatchError> {
            let cm = counters_view.get_mapped_range()?;
            let km = keys_view.get_mapped_range()?;
            let dm = discovered_view.get_mapped_range()?;
            Ok((
                bytemuck::cast_slice(&cm).to_vec(),
                bytemuck::cast_slice(&km).to_vec(),
                bytemuck::cast_slice(&dm).to_vec(),
            ))
        })();
        self.readback_counters.unmap();
        self.readback_keys.unmap();
        self.readback_discovered.unmap();
        res
    }
}
