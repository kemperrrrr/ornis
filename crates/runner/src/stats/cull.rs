//! Culling counters of the stats window (#241): a snapshot of the
//! renderer's frame-cull report after each frame, laid out as one row of
//! visible and culled instances per kind of culling.
//!
//! The rows split the camera view into its frustum test and its distance
//! and screen-size test ([`ornis_render::DetailCulling`]), and sum the
//! shadow views (2D layers, CSM cascades, cube faces, atlas tiles). The
//! opt-in GPU indirect path culls the camera on the GPU without reading
//! the count back, so its row says so instead of showing numbers.

use std::sync::{Mutex, PoisonError};

use ornis_core::Engine;
use ornis_render::gpu_resources::GpuFrameState;
use ornis_render::{CullDisengaged, FrameCullStats, FrameCulling, Renderer3D};

/// Culling state of the renderer after one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CullSnapshot {
    /// Selected CPU culling mode.
    pub mode: FrameCulling,
    /// Whether both distance and screen-size thresholds are off.
    pub detail_off: bool,
    /// The frame culler's report of the frame.
    pub stats: FrameCullStats,
}

impl CullSnapshot {
    /// The culling state `renderer` reports after its last frame.
    pub fn of(renderer: &Renderer3D) -> Self {
        Self {
            mode: renderer.frame_culling(),
            detail_off: renderer.detail_culling().is_off(),
            stats: renderer.frame_cull_stats(),
        }
    }

    /// The snapshot of the renderer `engine` holds; `None` before the GPU
    /// resources are installed.
    pub fn of_engine(engine: &Engine) -> Option<Self> {
        let state = engine.world().resources().get::<Mutex<GpuFrameState>>()?;
        let state = state.lock().unwrap_or_else(PoisonError::into_inner);
        Some(Self::of(&state.renderer))
    }
}

/// The panel lines of `snapshot`: a title with the mode and the mirrored
/// slots, then, while a mode is on, the column header and one row per kind
/// of culling (the camera frustum, the camera distance and screen size,
/// the shadow views) and the reason the shared batch stayed unculled.
pub(crate) fn cull_lines(snapshot: &CullSnapshot) -> Vec<String> {
    let table = match snapshot.mode {
        FrameCulling::Off => Vec::new(),
        _ => table_lines(snapshot),
    };
    std::iter::once(title_line(snapshot)).chain(table).collect()
}

/// The title: the mode, the mirrored slots, and a quarantined BVH.
fn title_line(snapshot: &CullSnapshot) -> String {
    let mode = match snapshot.mode {
        FrameCulling::Off => "OFF",
        FrameCulling::Linear => "LINEAR",
        FrameCulling::Bvh => "BVH",
        FrameCulling::Auto => "AUTO",
    };
    let quarantine = match snapshot.stats.bvh_quarantined {
        true => "  BVH QUARANTINED",
        false => "",
    };
    format!("CULLING {mode}  SLOTS {}{quarantine}", snapshot.stats.slots)
}

/// The table of an active mode: header, camera rows, shadow row, and the
/// unculled reason.
fn table_lines(snapshot: &CullSnapshot) -> Vec<String> {
    let mut lines = vec![header_line()];
    lines.extend(camera_rows(snapshot));
    lines.push(shadow_row(&snapshot.stats));
    lines.extend(snapshot.stats.disengaged.and_then(unculled_row));
    lines
}

/// The column header of the table.
fn header_line() -> String {
    format!("{:<20}{:>10}{:>10}", "KIND", "VISIBLE", "CULLED")
}

/// The camera rows: the CPU rows, or one note on the GPU indirect path,
/// which culls the camera on the GPU without reading the count back.
fn camera_rows(snapshot: &CullSnapshot) -> Vec<String> {
    match snapshot.stats.disengaged {
        Some(CullDisengaged::IndirectPath) => vec![gpu_camera_row()],
        _ => cpu_camera_rows(snapshot),
    }
}

/// The camera row of the GPU indirect path.
fn gpu_camera_row() -> String {
    format!("{:<20}{:>20}", "CAMERA FRUSTUM", "ON GPU - NO COUNTS")
}

/// The CPU camera rows: the frustum test, then the distance and
/// screen-size test (`OFF` while no threshold is on). The frustum keeps
/// what the detail test then dropped.
fn cpu_camera_rows(snapshot: &CullSnapshot) -> Vec<String> {
    let (camera, detail) = (snapshot.stats.camera, snapshot.stats.detail_culled);
    let (kept, dropped) = match snapshot.detail_off {
        true => (String::new(), "OFF".to_owned()),
        false => (camera.listed.to_string(), detail.to_string()),
    };
    vec![
        format!(
            "{:<20}{:>10}{:>10}",
            "CAMERA FRUSTUM",
            camera.listed + detail,
            camera.culled.saturating_sub(detail)
        ),
        format!("{:<20}{kept:>10}{dropped:>10}", "CAMERA DIST/SIZE"),
    ]
}

/// The shadow row: casters kept and dropped over every shadow view.
fn shadow_row(stats: &FrameCullStats) -> String {
    let shadow = stats.shadow;
    let label = format!("SHADOW {} VIEWS", shadow.views);
    format!("{label:<20}{:>10}{:>10}", shadow.listed, shadow.culled)
}

/// The row naming why the shared batch was drawn unculled; nothing for
/// the GPU indirect path, which culls on the GPU.
fn unculled_row(reason: CullDisengaged) -> Option<String> {
    let name = match reason {
        CullDisengaged::IndirectPath => return None,
        CullDisengaged::NonUnitMesh => "NON-UNIT MESH",
        CullDisengaged::Uncovered => "NO MIRROR OF THE UPLOAD",
        CullDisengaged::NoVertexStorage => "NO VERTEX STORAGE",
    };
    Some(format!("UNCULLED: {name}"))
}

#[cfg(test)]
mod tests {
    use ornis_render::ViewCullCounts;

    use super::*;

    fn snapshot(mode: FrameCulling, detail: bool, stats: FrameCullStats) -> CullSnapshot {
        CullSnapshot {
            mode,
            detail_off: !detail,
            stats,
        }
    }

    fn count_row(label: &str, visible: usize, culled: usize) -> String {
        format!("{label:<20}{visible:>10}{culled:>10}")
    }

    fn counts(views: usize, listed: usize, culled: usize) -> ViewCullCounts {
        ViewCullCounts {
            views,
            listed,
            culled,
        }
    }

    #[test]
    fn an_engine_without_gpu_resources_has_no_snapshot() {
        assert_eq!(CullSnapshot::of_engine(&Engine::new()), None);
    }

    #[test]
    fn off_prints_only_the_title() {
        let lines = cull_lines(&snapshot(
            FrameCulling::Off,
            false,
            FrameCullStats::default(),
        ));
        assert_eq!(lines, ["CULLING OFF  SLOTS 0"]);
    }

    #[test]
    fn rows_split_frustum_detail_and_shadow() {
        let stats = FrameCullStats {
            slots: 100,
            camera: counts(1, 30, 70),
            detail_culled: 10,
            shadow: counts(4, 250, 150),
            ..FrameCullStats::default()
        };
        let lines = cull_lines(&snapshot(FrameCulling::Auto, true, stats));
        assert_eq!(
            lines,
            [
                "CULLING AUTO  SLOTS 100".to_owned(),
                header_line(),
                count_row("CAMERA FRUSTUM", 40, 60),
                count_row("CAMERA DIST/SIZE", 30, 10),
                count_row("SHADOW 4 VIEWS", 250, 150),
            ]
        );
    }

    #[test]
    fn detail_off_and_unculled_reason_are_named() {
        let stats = FrameCullStats {
            disengaged: Some(CullDisengaged::NonUnitMesh),
            bvh_quarantined: true,
            ..FrameCullStats::default()
        };
        let lines = cull_lines(&snapshot(FrameCulling::Bvh, false, stats));
        assert_eq!(lines[0], "CULLING BVH  SLOTS 0  BVH QUARANTINED");
        assert_eq!(
            lines[3],
            format!("{:<20}{:>10}{:>10}", "CAMERA DIST/SIZE", "", "OFF")
        );
        assert_eq!(
            lines.last().map(String::as_str),
            Some("UNCULLED: NON-UNIT MESH")
        );
    }

    #[test]
    fn the_indirect_path_has_no_camera_counts() {
        let stats = FrameCullStats {
            disengaged: Some(CullDisengaged::IndirectPath),
            shadow: counts(1, 5, 5),
            ..FrameCullStats::default()
        };
        let lines = cull_lines(&snapshot(FrameCulling::Linear, true, stats));
        assert_eq!(lines[2], gpu_camera_row());
        assert_eq!(lines.len(), 4, "no unculled row: {lines:?}");
    }
}
