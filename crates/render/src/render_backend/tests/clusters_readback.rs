//! Non-blocking cluster occupancy readback (#306): the staging
//! readback publishes the CPU reference's max/mean span and cap buckets,
//! and one reap runs exactly one device poll.

use super::clusters::{HEAD_COUNT, assignment_rig, gpu_record};
use super::try_device;
use crate::renderer::{
    ClusterOccupancy, ClusterParams, ClusterSpan, ClusteredLights, GpuLight, LIGHT_KIND_POINT,
    cpu_assign_lights_to_clusters,
};

/// The occupancy a CPU reference assignment implies: its per-cluster list
/// lengths as spans, decoded by the same function the readback uses.
fn occupancy_of(lists: &[Vec<u32>]) -> ClusterOccupancy {
    let spans: Vec<ClusterSpan> = lists
        .iter()
        .map(|list| ClusterSpan {
            offset: 0,
            count: list.len() as u32,
        })
        .collect();
    ClusterOccupancy::of_spans(&spans)
}

/// Assignment params for `light_count` records with `head_count` of them in
/// the uniform window.
fn cluster_params(light_count: u32, head_count: u32) -> ClusterParams {
    ClusterParams {
        light_count,
        head_count,
        clustered: 1,
        _pad: 0,
    }
}

/// Runs the assignment once and waits for it: the test drives the map, the
/// readback itself never waits.
fn dispatch_and_wait(device: &wgpu::Device, queue: &wgpu::Queue, clusters: &ClusteredLights) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("cluster occupancy encoder"),
    });
    clusters.dispatch(&mut encoder);
    queue.submit(std::iter::once(encoder.finish()));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("test wait poll");
}

/// The non-blocking occupancy readback publishes the CPU reference's
/// observable stats on the same grid: the max/mean span and the
/// number of clusters at the per-cluster cap. The readback itself never
/// waits: the values appear only after the test's own wait poll lets the
/// map complete, and one reap runs exactly one device poll.
#[test]
fn gpu_occupancy_readback_matches_cpu_reference() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping cluster occupancy readback");
        return;
    };
    let (clusters, records, view_proj) = assignment_rig(&device, &queue);
    clusters.write_frame(
        &queue,
        &cluster_params(records.len() as u32, HEAD_COUNT),
        &records[..HEAD_COUNT as usize],
        &records[HEAD_COUNT as usize..],
    );
    dispatch_and_wait(&device, &queue, &clusters);

    // The readback has not reaped anything yet: the previous (zero) values
    // stand, whatever the map is doing.
    assert_eq!(clusters.occupancy(), ClusterOccupancy::default());

    // The map is complete after the wait above; the reap itself does
    // exactly one non-blocking poll.
    let polls = clusters.readback_poll_count();
    clusters.poll_readback(&device);
    assert_eq!(
        clusters.readback_poll_count(),
        polls + 1,
        "one reap is one device poll"
    );

    let reference = cpu_assign_lights_to_clusters(&records, HEAD_COUNT, &view_proj);
    assert_eq!(clusters.occupancy(), occupancy_of(&reference.lists));

    // A dense frame saturates clusters: the cap buckets become non-zero
    // and still agree with the reference's truncated lists.
    let dense: Vec<GpuLight> = (0..200)
        .map(|_| {
            gpu_record(
                LIGHT_KIND_POINT,
                [0.0, 0.5, 0.0, 1.0],
                [0.0, 0.0, 1.0, 0.0],
                [2.0, 0.0, 0.0, -1.0],
            )
        })
        .collect();
    clusters.write_frame(&queue, &cluster_params(dense.len() as u32, 0), &[], &dense);
    dispatch_and_wait(&device, &queue, &clusters);
    clusters.poll_readback(&device);
    let reference = cpu_assign_lights_to_clusters(&dense, 0, &view_proj);
    assert!(
        clusters.occupancy().overflowed_clusters > 0,
        "200 coincident sources must saturate clusters"
    );
    assert_eq!(clusters.occupancy(), occupancy_of(&reference.lists));
}
