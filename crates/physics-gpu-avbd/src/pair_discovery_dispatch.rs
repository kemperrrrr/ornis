// qual:allow(srp, file_length=341) reason: "one dispatch path: staging, submission, readback windowing and tail fetch share one staging state"
//! Staging, dispatch, and readback execution for [`GpuPairDiscovery`].

use ornis_gpu_avbd::broadphase::{
    BODY_WORDS, COUNTER_CANDIDATES, COUNTER_DISCOVERED, COUNTER_HEADER, COUNTER_OVERFLOW,
    DISCOVERED_WORDS, EXISTING_WORDS, GEN_MARGIN, P_BODIES, P_CELL_WIDTH, P_CELLS, P_DIM_X,
    P_DIM_Y, P_DIM_Z, P_DISCOVERED_CAP, P_MAX_REACH, P_ORIGIN_X, P_ORIGIN_Y, P_ORIGIN_Z,
    P_PIN_EDGES, P_SLOT_CAP, P_TABLE_WORDS, PIN_EDGE_WORDS,
};

use super::codec::{
    collect_record_keys, decode_record, decode_sorted, existing_table_words, pack_existing_table,
};
use super::pipeline::{
    DiscoveryBuffers, NARROW_PIPELINE_INDEX, SHADER_ENTRIES, WORD_BYTES, check_buffer_bytes,
    create_bind_group, create_storage_buffer,
};
use super::types::{
    ENTRY_BINDINGS, GpuPairDiscoveryError, GpuPairDiscoveryInput, GpuPairDiscoveryOutput,
    UNIFORM_WORDS, WORKGROUP, next_power_of_two,
};
use super::{GpuPairDiscovery, PinEdgesState};
use crate::runtime::GpuDispatchError;
use crate::runtime::await_map;

fn workgroups(lanes: u32) -> u32 {
    lanes.div_ceil(WORKGROUP)
}

/// Median of a non-empty slice (sorts in place), or `None` when empty.
/// Used for the outlier-robust typical body radius that sizes grid cells.
fn median_f32(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

impl GpuPairDiscovery {
    pub(super) fn ensure_pin_edges(
        &self,
        pin_count: u32,
    ) -> Result<std::sync::MutexGuard<'_, PinEdgesState>, GpuPairDiscoveryError> {
        let mut state = self
            .resources
            .pin_edges
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if pin_count > state.capacity {
            let new_cap = next_power_of_two(pin_count);
            let bytes = check_buffer_bytes(
                "pin edge buffer size",
                new_cap as u64 * PIN_EDGE_WORDS as u64 * WORD_BYTES,
                self.layout.buffer_limit,
            )?;
            let buf = create_storage_buffer(&self.device, "physics_avbd_bp_pin_edges", bytes);
            let buffers = DiscoveryBuffers {
                ro: &self.resources.ro_buf,
                rw: &self.resources.rw_buf,
                occupancy: &self.resources.occupancy_buf,
                grid: &self.resources.grid_buf,
                pin: &buf,
            };
            let bind_group = create_bind_group(
                &self.device,
                SHADER_ENTRIES[NARROW_PIPELINE_INDEX],
                &self.resources.narrow_bind_group_layout,
                &buffers,
                &self.layout,
                ENTRY_BINDINGS[NARROW_PIPELINE_INDEX],
            );
            state.buf = buf;
            state.bind_group = bind_group;
            state.capacity = new_cap;
        }
        Ok(state)
    }

    pub(super) fn check_workgroup_limits(&self, bodies: u32) -> Result<(), GpuPairDiscoveryError> {
        let actual = self.device.limits().max_compute_workgroups_per_dimension;
        for required in [
            workgroups(bodies.max(1)),
            workgroups(self.layout.cells + COUNTER_HEADER),
        ] {
            if required > actual {
                return Err(GpuDispatchError::WorkgroupLimit { required, actual }.into());
            }
        }
        Ok(())
    }

    /// Run the whole discovery pipeline in one submission and return the
    /// discovered pairs in canonical `(ia, ib)` order.
    // qual:allow(complexity, magic_numbers) reason: "readback word offsets, window bounds and hash-table probing constants of the staged existing-pair table"
    pub(super) fn discover_inner(
        &self,
        input: &GpuPairDiscoveryInput,
        counts: (u32, u32),
    ) -> Result<GpuPairDiscoveryOutput, GpuPairDiscoveryError> {
        let (bodies, pin_count) = counts;
        self.check_workgroup_limits(bodies)?;
        let pin_state = self.ensure_pin_edges(pin_count)?;
        let table_words = existing_table_words(input.existing.len(), self.layout.capacity)?;
        let layout = &self.layout;
        let mut staging = self
            .staging
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let upload_words = (layout.ro_total / WORD_BYTES) as usize;
        if staging.upload.len() != upload_words {
            staging.upload.clear();
            staging.upload.resize(upload_words, 0);
        }
        // Layout offsets are bytes; the word staging buffer indexes u32 words.
        let bodies_start = (layout.bodies / WORD_BYTES) as usize;
        let bodies_end = bodies_start + input.bodies.len() * BODY_WORDS as usize;
        let mut lo0 = 3.4e38f32;
        let mut lo1 = 3.4e38f32;
        let mut lo2 = 3.4e38f32;
        let mut hi0 = -3.4e38f32;
        let mut hi1 = -3.4e38f32;
        let mut hi2 = -3.4e38f32;
        let mut max_reach = 0.0f32;
        // Every staged radius, used for the robust *typical* cell size below.
        // A single oversized static collider (a floor/wall) must not inflate
        // the grid cell width to its own reach and collapse the whole scene
        // into one capacity-bounded cell.
        let mut reaches: Vec<f32> = Vec::with_capacity(input.bodies.len());
        if !input.bodies.is_empty() {
            let body_words: &mut [f32] =
                bytemuck::cast_slice_mut(&mut staging.upload[bodies_start..bodies_end]);
            let mut record = [0.0f32; BODY_WORDS as usize];
            for (body, chunk) in input
                .bodies
                .iter()
                .zip(body_words.chunks_exact_mut(BODY_WORDS as usize))
            {
                body.write_words(&mut record);
                chunk.copy_from_slice(&record);
                let p = body.position;
                lo0 = lo0.min(p.x);
                lo1 = lo1.min(p.y);
                lo2 = lo2.min(p.z);
                hi0 = hi0.max(p.x);
                hi1 = hi1.max(p.y);
                hi2 = hi2.max(p.z);
                max_reach = max_reach.max(body.bound_radius);
                reaches.push(body.bound_radius);
            }
        }
        // Median body reach: robust to the one giant floor/wall outlier. The
        // grid is sized for the typical body; the true `max_reach` still drives
        // the conservative narrow-phase scan span (passed as a uniform).
        let typical_reach = median_f32(&mut reaches)
            .unwrap_or(max_reach)
            .max(GEN_MARGIN);
        // Grid descriptor from the same pass that stages the bodies: 3D
        // origin, cell width and per-axis cell counts. Every spatial query
        // (binning, candidate scan, narrowphase) stays on the device.
        let max_cells = u64::from(self.layout.cells);
        let min_width = (2.0f32 * typical_reach + GEN_MARGIN).max(GEN_MARGIN);
        let origin_x = lo0 - typical_reach - GEN_MARGIN;
        let origin_y = lo1 - typical_reach - GEN_MARGIN;
        let origin_z = lo2 - typical_reach - GEN_MARGIN;
        let mut width = min_width;
        let (mut dim_x, mut dim_y, mut dim_z) = (1u32, 1u32, 1u32);
        // A reach-sized cell keeps every candidate query inside a 3x3x3 cell
        // box. When the scene spans too many cells for the allocated grid, the
        // width grows until the dense 3D grid fits: wider cells only merge
        // neighbouring cells, so candidate coverage stays a superset.
        for _ in 0..64 {
            let axis_dim = |hi: f32, origin: f32, w: f32| -> u64 {
                let raw = ((hi - origin) / w).floor();
                if raw.is_finite() && raw >= 0.0 {
                    (raw as u64).saturating_add(1).min(max_cells)
                } else {
                    1
                }
            };
            let dx = axis_dim(hi0, origin_x, width);
            let dy = axis_dim(hi1, origin_y, width);
            let dz = axis_dim(hi2, origin_z, width);
            if dx.saturating_mul(dy).saturating_mul(dz) <= max_cells {
                dim_x = dx as u32;
                dim_y = dy as u32;
                dim_z = dz as u32;
                break;
            }
            width *= 1.5f32;
            if !width.is_finite() {
                width = min_width.max(1.0f32);
                dim_x = 1;
                dim_y = 1;
                dim_z = 1;
                break;
            }
        }
        // The uniform and body records share the contiguous read-only prefix,
        // so one `write_buffer` refreshes both; counters and occupancy are
        // zeroed by the device clear dispatch.
        let mut uniforms = [0u32; UNIFORM_WORDS as usize];
        uniforms[P_BODIES] = bodies;
        uniforms[P_PIN_EDGES] = pin_count;
        uniforms[P_TABLE_WORDS] = table_words;
        uniforms[P_ORIGIN_X] = origin_x.to_bits();
        uniforms[P_ORIGIN_Y] = origin_y.to_bits();
        uniforms[P_ORIGIN_Z] = origin_z.to_bits();
        uniforms[P_CELL_WIDTH] = width.to_bits();
        uniforms[P_CELLS] = self.layout.cells;
        uniforms[P_SLOT_CAP] = self.layout.slot_cap;
        uniforms[P_MAX_REACH] = max_reach.to_bits();
        uniforms[P_DISCOVERED_CAP] = self.layout.capacity;
        uniforms[P_DIM_X] = dim_x;
        uniforms[P_DIM_Y] = dim_y;
        uniforms[P_DIM_Z] = dim_z;
        staging.upload[..UNIFORM_WORDS as usize].copy_from_slice(&uniforms);
        let prefix_bytes: &[u8] = bytemuck::cast_slice(&staging.upload[..bodies_end]);
        self.queue
            .write_buffer(&self.resources.ro_buf, 0, prefix_bytes);
        staging.pin_words.clear();
        staging
            .pin_words
            .reserve(pin_count as usize * PIN_EDGE_WORDS as usize);
        for &(a, b) in &input.pin_edges {
            staging.pin_words.push(a);
            staging.pin_words.push(b);
        }
        if pin_count != 0 {
            self.queue
                .write_buffer(&pin_state.buf, 0, bytemuck::cast_slice(&staging.pin_words));
        }
        let existing_clean =
            input.existing.is_empty() && staging.existing_clean == Some(table_words);
        if !existing_clean {
            let existing_start = (layout.existing / WORD_BYTES) as usize;
            let existing_word_count = table_words as usize * EXISTING_WORDS as usize;
            let existing_end = existing_start + existing_word_count;
            let existing_floats: &mut [f32] =
                bytemuck::cast_slice_mut(&mut staging.upload[existing_start..existing_end]);
            pack_existing_table(&input.existing, table_words, existing_floats)?;
            let existing_bytes: &[u8] =
                bytemuck::cast_slice(&staging.upload[existing_start..existing_end]);
            self.queue
                .write_buffer(&self.resources.ro_buf, layout.existing, existing_bytes);
            staging.existing_clean = input.existing.is_empty().then_some(table_words);
        }

        let body_groups = workgroups(bodies.max(1));
        let clear_groups = workgroups(self.layout.cells + COUNTER_HEADER);
        let record_bytes = DISCOVERED_WORDS as u64 * 4;
        // Size the readback window to the scene's observed density: the first
        // call over a scene reads up to two records per body, later calls
        // track the previous count plus headroom. A scene whose discoveries
        // outgrow the window takes the tail path below, which is correct for
        // any count and re-adapts the window on the next call.
        let window = self.layout.capacity.min(match staging.last_count {
            None => bodies.saturating_mul(2).max(64),
            Some(last) => last.saturating_add((last / 4).max(64)).max(64),
        });
        let window_bytes = window as u64 * record_bytes;
        let readback_counters = window_bytes;
        let tail_offset = window_bytes + COUNTER_HEADER as u64 * 4;

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_bp_encode"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_bp_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.resources.pipelines[0]);
            pass.set_bind_group(0, &self.resources.clear_group, &[]);
            pass.dispatch_workgroups(clear_groups, 1, 1);
            pass.set_pipeline(&self.resources.pipelines[1]);
            pass.set_bind_group(0, &self.resources.insert_group, &[]);
            pass.dispatch_workgroups(body_groups, 1, 1);
            pass.set_pipeline(&self.resources.pipelines[NARROW_PIPELINE_INDEX]);
            pass.set_bind_group(0, &pin_state.bind_group, &[]);
            pass.dispatch_workgroups(body_groups, 1, 1);
        }
        encoder.copy_buffer_to_buffer(
            &self.resources.rw_buf,
            layout.discovered,
            &self.resources.readback,
            0,
            window_bytes,
        );
        encoder.copy_buffer_to_buffer(
            &self.resources.rw_buf,
            layout.counters,
            &self.resources.readback,
            readback_counters,
            COUNTER_HEADER as u64 * 4,
        );
        self.queue.submit(Some(encoder.finish()));

        let mapped_view = self.resources.readback.slice(..tail_offset);
        await_map(&self.device, &mapped_view)?;
        let (mut out, count, candidate_count, overflow) = {
            let mapped = mapped_view
                .get_mapped_range()
                .map_err(GpuDispatchError::from)?;
            let split = readback_counters as usize;
            let counters: &[u32] = bytemuck::cast_slice(&mapped[split..]);
            let count = counters[COUNTER_DISCOVERED as usize];
            let candidate_count = counters[COUNTER_CANDIDATES as usize];
            let overflow = counters[COUNTER_OVERFLOW as usize];
            let mut out = Vec::with_capacity(count.min(self.layout.capacity) as usize);
            if overflow == 0 && count <= window {
                let records: &[f32] = bytemuck::cast_slice(&mapped[..split]);
                decode_sorted(records, 0, count as usize, &mut out);
            }
            (out, count, candidate_count, overflow)
        };
        self.resources.readback.unmap();
        staging.last_count = Some(count.min(self.layout.capacity));
        if overflow != 0 {
            return Err(GpuPairDiscoveryError::Overflow {
                candidates: candidate_count,
                discovered: count,
                capacity: self.layout.capacity,
            });
        }
        let count = count.min(self.layout.capacity) as usize;
        if count > window as usize {
            let tail = count - window as usize;
            let tail_bytes = tail as u64 * record_bytes;
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("physics_avbd_bp_tail_encode"),
                });
            encoder.copy_buffer_to_buffer(
                &self.resources.rw_buf,
                layout.discovered + window_bytes,
                &self.resources.readback,
                tail_offset,
                tail_bytes,
            );
            self.queue.submit(Some(encoder.finish()));
            let all_view = self.resources.readback.slice(..tail_offset + tail_bytes);
            await_map(&self.device, &all_view)?;
            {
                let mapped = all_view
                    .get_mapped_range()
                    .map_err(GpuDispatchError::from)?;
                let all: &[f32] = bytemuck::cast_slice(&mapped);
                let tail_words = tail_offset as usize / 4;
                let mut keys = Vec::with_capacity(count);
                collect_record_keys(all, 0, window as usize, &mut keys);
                collect_record_keys(all, tail_words, tail, &mut keys);
                keys.sort_unstable();
                out.clear();
                out.reserve(count);
                for &key in &keys {
                    out.push(decode_record(all, (key & 0xFFFF_FFFF) as usize));
                }
            }
            self.resources.readback.unmap();
        }
        Ok(GpuPairDiscoveryOutput {
            pairs: out,
            candidates: candidate_count,
        })
    }
}
