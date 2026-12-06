//! Query audit of the frame culler (#337 F3).
//!
//! Every [`super::VERIFY_PERIOD_UPLOADS`] uploads with the BVH in use, the
//! tree must answer, exactly like a linear scan of the sphere mirror, the
//! shadow query volumes of the latest lights
//! ([`shadow_views::for_lights`]: directional maps or CSM cascades, spot
//! cones or ranges, point ranges and cube faces) and every published shadow
//! view-projection. Any difference forces the same dense resync as a stale
//! mirror and shows up in [`super::FrameCullStats::stale_fallbacks`].

use glam::Vec3;
use ornis_assets::scene::LightDesc;

use super::{FrameCulling, ShadowVps, VERIFY_PERIOD_UPLOADS};
use crate::cull_bvh::{
    CsmFrame, CullBvh, LightShadowViews, ShadowRig, VisibilityVolume, shadow_views,
};
use crate::renderer::{MAX_LIGHTS, Renderer3D, read_lock};

/// Lights and shadow rig of the latest light upload, the source of the
/// audit's light volumes.
#[derive(Debug, Clone, Default)]
pub(crate) struct AuditLights {
    /// Head lights of the latest upload (reused allocation).
    lights: Vec<LightDesc>,
    /// Shadow state the renderer projected them with.
    rig: ShadowRig,
}

impl AuditLights {
    /// Records the head lights (the first [`MAX_LIGHTS`], the only ones
    /// with shadow maps) and the rig of one light upload.
    pub(crate) fn record(&mut self, lights: &[LightDesc], rig: ShadowRig) {
        self.lights.clear();
        self.lights
            .extend_from_slice(&lights[..lights.len().min(MAX_LIGHTS)]);
        self.rig = rig;
    }
}

/// State of the periodic audit: the BVH upload counter and the lights the
/// light volumes come from.
#[derive(Debug, Default)]
pub(crate) struct Audit {
    /// BVH uploads since the culler was created.
    uploads: u64,
    /// Lights of the latest light upload.
    pub(super) lights: AuditLights,
}

/// Outcome of [`Audit::check`] for one BVH upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// Not an audit upload.
    Skipped,
    /// The tree mirrors the spheres and answered this many volumes exactly.
    Passed(usize),
    /// The tree differs from the mirror or answered a volume differently.
    Failed,
}

impl Audit {
    /// Counts one BVH upload and audits `bvh` on every
    /// [`VERIFY_PERIOD_UPLOADS`]-th: it must hold exactly `spheres` and
    /// answer every audit volume like a linear scan.
    pub(super) fn check(
        &mut self,
        bvh: &CullBvh,
        spheres: &[(Vec3, f32)],
        vps: &ShadowVps,
    ) -> Verdict {
        self.uploads += 1;
        if !self.uploads.is_multiple_of(VERIFY_PERIOD_UPLOADS) {
            return Verdict::Skipped;
        }
        if !bvh.matches_spheres(spheres) {
            return Verdict::Failed;
        }
        let volumes = audit_volumes(&self.lights, vps);
        match queries_match(bvh, spheres, &volumes) {
            true => Verdict::Passed(volumes.len()),
            false => Verdict::Failed,
        }
    }
}

/// Appends every query volume of `views`.
fn push_light_volumes(views: LightShadowViews, out: &mut Vec<VisibilityVolume>) {
    match views {
        LightShadowViews::Directional(frustum) => out.push(VisibilityVolume::Frustum(frustum)),
        LightShadowViews::Cascades(frustums) => {
            out.extend((*frustums).into_iter().map(VisibilityVolume::Frustum));
        }
        LightShadowViews::Spot(volume) => out.push(volume),
        LightShadowViews::Point { range, faces } => {
            out.push(range);
            out.extend((*faces).into_iter().map(VisibilityVolume::Frustum));
        }
    }
}

/// Audit volumes: the shadow volumes of `lights`, then every published
/// view-projection of `vps`.
fn audit_volumes(lights: &AuditLights, vps: &ShadowVps) -> Vec<VisibilityVolume> {
    let mut volumes = Vec::new();
    let views = shadow_views::for_lights(&lights.lights, &lights.rig);
    for light in views.into_iter().flatten() {
        push_light_volumes(light, &mut volumes);
    }
    for published in [&vps.layers, &vps.cascades, &vps.cube_faces] {
        volumes.extend(published.iter().map(VisibilityVolume::from_view_proj));
    }
    volumes
}

/// Ascending slots of `spheres` a linear scan lists for `volume`.
fn linear_volume(spheres: &[(Vec3, f32)], volume: &VisibilityVolume) -> Vec<u32> {
    (0..spheres.len())
        .filter(|&slot| volume.lists_sphere(spheres[slot].0, spheres[slot].1))
        .map(|slot| slot as u32)
        .collect()
}

/// Whether `bvh` answers every volume exactly like the linear scan of
/// `spheres`.
pub(super) fn queries_match(
    bvh: &CullBvh,
    spheres: &[(Vec3, f32)],
    volumes: &[VisibilityVolume],
) -> bool {
    volumes
        .iter()
        .all(|volume| bvh.query_volume(volume) == linear_volume(spheres, volume))
}

/// Corners of the cube `(center, half)` of a legacy shadow fit.
fn cube_bounds((center, half): ([f32; 3], f32)) -> ([f32; 3], [f32; 3]) {
    (
        center.map(|axis| axis - half),
        center.map(|axis| axis + half),
    )
}

impl Renderer3D {
    /// Shadow rig of the current renderer state, as the light upload
    /// projects with it.
    fn cull_shadow_rig(&self) -> ShadowRig {
        let csm = (*read_lock(&self.csm_camera)).map(|camera| CsmFrame {
            inv_view_proj: read_lock(&self.camera_cpu).inv_view_proj,
            camera,
        });
        ShadowRig {
            scene_bounds: (*read_lock(&self.shadow_fit)).map(cube_bounds),
            csm,
            csm_casters: *read_lock(&self.csm_casters),
        }
    }

    /// Records `lights` and the current shadow rig for the culling audit;
    /// a no-op while culling is off.
    pub(crate) fn record_cull_lights(&self, lights: &[LightDesc]) {
        if self.frame_culling() == FrameCulling::Off {
            return;
        }
        let rig = self.cull_shadow_rig();
        self.frame_cull_state().audit.lights.record(lights, rig);
    }
}
