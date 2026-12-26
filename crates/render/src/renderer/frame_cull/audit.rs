//! Query audit of the frame culler (#337 F3).
//!
//! Every [`super::VERIFY_PERIOD_UPLOADS`] uploads with the BVH in use, an
//! audit round starts: the tree must hold exactly the sphere mirror, then
//! answer, exactly like a linear scan of the mirror, the shadow query
//! volumes of the latest lights ([`shadow_views::for_lights`]: directional
//! maps or CSM cascades, spot cones or ranges, point ranges and cube faces),
//! the latest camera view-projection, and every published shadow
//! view-projection. The `O(N)` mirror check gets an upload of its own and
//! the volumes are spread over the following uploads,
//! [`AUDIT_VOLUMES_PER_UPLOAD`] each, so an audited upload pays at most one
//! extra `O(N)` pass on top of its frame (#337 review F-06). Any difference
//! makes the culler rebuild the tree from the mirror and shows up in
//! [`crate::CullSyncStats::stale_fallbacks`]. Only [`super::FrameCulling::Bvh`]
//! audits: the linear scan has no tree to drift.

use glam::{Mat4, Vec3};
use ornis_assets::scene::LightDesc;

use super::{ShadowVps, VERIFY_PERIOD_UPLOADS};
use crate::cull_bvh::{
    CsmFrame, CullBvh, LightShadowViews, ShadowRig, VisibilityVolume, shadow_views,
};
use crate::renderer::{MAX_LIGHTS, Renderer3D, read_lock};

/// Audit volumes compared per upload once a round has checked the mirror:
/// each costs one linear scan of the spheres plus one tree query.
const AUDIT_VOLUMES_PER_UPLOAD: usize = 1;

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

/// State of the periodic audit: the BVH upload counter, the lights the
/// light volumes come from, and the volumes left in the current round.
#[derive(Debug, Default)]
pub(crate) struct Audit {
    /// BVH uploads since the mode was selected.
    uploads: u64,
    /// Lights of the latest light upload.
    pub(super) lights: AuditLights,
    /// View-projection of the latest camera list.
    pub(super) camera: Option<Mat4>,
    /// Camera list uses reverse-Z frustum planes.
    pub(super) camera_reverse_z: bool,
    /// Volumes the current round has yet to compare (popped from the back).
    pending: Vec<VisibilityVolume>,
}

/// Outcome of [`Audit::check`] for one BVH upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// No audit work on this upload.
    Skipped,
    /// This upload's step passed after comparing this many volumes (`0`
    /// for the step that checks the mirror).
    Passed(usize),
    /// The tree differs from the mirror or answered a volume differently.
    Failed,
}

impl Audit {
    /// Restarts the audit phase (a newly selected mode audits on its
    /// [`VERIFY_PERIOD_UPLOADS`]-th BVH upload) and drops the round.
    pub(super) fn restart(&mut self) {
        self.uploads = 0;
        self.pending = Vec::new();
    }

    /// Counts one BVH upload and runs its audit step: every
    /// [`VERIFY_PERIOD_UPLOADS`]-th upload starts a round by checking that
    /// `bvh` holds exactly `spheres` and snapshotting the audit volumes;
    /// the following uploads compare [`AUDIT_VOLUMES_PER_UPLOAD`] of them
    /// against a linear scan until the round is done.
    pub(super) fn check(
        &mut self,
        bvh: &CullBvh,
        spheres: &[(Vec3, f32)],
        vps: &ShadowVps,
    ) -> Verdict {
        match self.count_upload() {
            true => self.start_round(bvh, spheres, vps),
            false => self.step_round(bvh, spheres),
        }
    }

    /// Counts one BVH upload; `true` when it starts an audit round.
    fn count_upload(&mut self) -> bool {
        self.uploads += 1;
        self.uploads.is_multiple_of(VERIFY_PERIOD_UPLOADS)
    }

    /// First step of a round: snapshots the volumes and checks the mirror.
    fn start_round(&mut self, bvh: &CullBvh, spheres: &[(Vec3, f32)], vps: &ShadowVps) -> Verdict {
        self.pending = audit_volumes(&self.lights, self.camera, self.camera_reverse_z, vps);
        let mirrored = bvh.matches_spheres(spheres);
        self.settle(true, mirrored, 0)
    }

    /// Later step of a round: compares up to [`AUDIT_VOLUMES_PER_UPLOAD`]
    /// volumes from the back of the round (nothing once it is done).
    fn step_round(&mut self, bvh: &CullBvh, spheres: &[(Vec3, f32)]) -> Verdict {
        let split = self.pending.len().saturating_sub(AUDIT_VOLUMES_PER_UPLOAD);
        let step = self.pending.split_off(split);
        let matched = queries_match(bvh, spheres, &step);
        self.settle(!step.is_empty(), matched, step.len())
    }

    /// The verdict of a step that did work (`worked`), passed, and compared
    /// `compared` volumes; a failure abandons the round.
    fn settle(&mut self, worked: bool, passed: bool, compared: usize) -> Verdict {
        let verdict = match (worked, passed) {
            (false, _) => Verdict::Skipped,
            (true, true) => Verdict::Passed(compared),
            (true, false) => Verdict::Failed,
        };
        if verdict == Verdict::Failed {
            self.pending = Vec::new();
        }
        verdict
    }

    /// The whole audit at once: the mirror, then every volume. Used to
    /// confirm a rebuild, which is rare enough to pay `O(N·V)`.
    pub(super) fn full_check(
        &self,
        bvh: &CullBvh,
        spheres: &[(Vec3, f32)],
        vps: &ShadowVps,
    ) -> bool {
        let volumes = audit_volumes(&self.lights, self.camera, self.camera_reverse_z, vps);
        let mirrored = bvh.matches_spheres(spheres);
        mirrored
            .then(|| queries_match(bvh, spheres, &volumes))
            .is_some_and(|matched| matched)
    }
}

/// One stderr line when a rebuilt BVH still failed its audit and the
/// views fell back to the linear scan.
pub(super) fn report_quarantine(quarantined: bool, slots: usize) {
    if quarantined {
        eprintln!(
            "[ornis-render] frame culling: the BVH failed its audit after a rebuild \
             from {slots} mirrored spheres; views use the linear scan until \
             set_frame_culling selects a mode again"
        );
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

/// Audit volumes: the shadow volumes of `lights`, the `camera` frustum,
/// then every published view-projection of `vps`.
fn audit_volumes(
    lights: &AuditLights,
    camera: Option<Mat4>,
    camera_reverse_z: bool,
    vps: &ShadowVps,
) -> Vec<VisibilityVolume> {
    let mut volumes = Vec::new();
    let views = shadow_views::for_lights(&lights.lights, &lights.rig);
    for light in views.into_iter().flatten() {
        push_light_volumes(light, &mut volumes);
    }
    volumes.extend(camera.as_ref().map(|view_proj| {
        if camera_reverse_z {
            VisibilityVolume::Frustum(crate::camera::Frustum::from_view_proj_reverse_z(view_proj))
        } else {
            VisibilityVolume::from_view_proj(view_proj)
        }
    }));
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
            reverse_z: self.large_world.depth.is_reverse(),
            infinite_far: self.camera_has_infinite_far(),
        });
        let relative_bounds = |bounds| {
            if self.camera_relative() {
                let (min, max) = bounds;
                (
                    self.uploaded_point(glam::Vec3::from(min)).into(),
                    self.uploaded_point(glam::Vec3::from(max)).into(),
                )
            } else {
                bounds
            }
        };
        ShadowRig {
            scene_bounds: (*read_lock(&self.shadow_fit))
                .map(cube_bounds)
                .map(relative_bounds),
            csm,
            csm_casters: (*read_lock(&self.csm_casters)).map(relative_bounds),
        }
    }

    /// Records `lights` and the current shadow rig for the culling audit,
    /// in every mode: a mode selected after the light upload (the usual
    /// host order) audits the light volumes from its first round on.
    pub(crate) fn record_cull_lights(&self, lights: &[LightDesc]) {
        let rig = self.cull_shadow_rig();
        self.frame_cull_state().audit.lights.record(lights, rig);
    }
}
