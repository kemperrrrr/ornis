//! The launcher root: start window, template picker and all-projects
//! browser (port of the legacy `#wl-*` welcome flow). Opening a project
//! navigates to `/editor` — the editor itself never switches projects.

mod all;
mod start;
mod templates;
mod thumbs;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::KeyboardEvent;

use crate::state::{RecentProject, load_recents};

/// Which launcher surface is on screen.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Screen {
    Start,
    New,
    All,
}

/// The launcher: one surface at a time, shared sprite and shortcuts.
#[component]
pub fn Launcher() -> Element {
    let screen = use_signal(|| Screen::Start);
    let recents = use_hook(|| {
        let saved = load_recents();
        if saved.is_empty() {
            mock_projects()
        } else {
            saved
        }
    });
    use_hook(move || install_shortcuts(screen));

    rsx! {
        Sprite {}
        match screen() {
            Screen::Start => rsx! { start::StartScreen { screen, recents: recents.clone() } },
            Screen::New => rsx! { templates::TemplatePicker { screen } },
            Screen::All => rsx! { all::AllProjects { screen, recents: recents.clone() } },
        }
    }
}

/// Shared icon symbols referenced by `<use href="#wl-i-…">`.
#[component]
fn Sprite() -> Element {
    rsx! {
        svg {
            class: "wl-sprite",
            width: "0",
            height: "0",
            dangerous_inner_html: concat!(
                "<defs><symbol id=\"wl-i-box\" viewBox=\"0 0 24 24\">",
                "<path d=\"M12 3l8 4.5v9L12 21l-8-4.5v-9z\"/><path d=\"M4 7.5l8 4.5 8-4.5M12 12v9\"/></symbol>",
                "<symbol id=\"wl-i-template\" viewBox=\"0 0 24 24\">",
                "<rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"2.5\"/><path d=\"M4 9.5h16M9.5 9.5V20\"/></symbol>",
                "<symbol id=\"wl-i-book\" viewBox=\"0 0 24 24\">",
                "<path d=\"M4.5 5.5A1.5 1.5 0 0 1 6 4h5.5v15H6a1.5 1.5 0 0 0-1.5 1.5z\"/>",
                "<path d=\"M19.5 5.5A1.5 1.5 0 0 0 18 4h-5.5v15H18a1.5 1.5 0 0 1 1.5 1.5z\"/></symbol></defs>"
            ),
        }
    }
}

/// Esc steps back to the start window; ⌘K focuses the template filter.
fn install_shortcuts(mut screen: Signal<Screen>) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let filter_document = document.clone();
    let handler: Closure<dyn FnMut(KeyboardEvent)> = Closure::new(move |event: KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            if screen() != Screen::Start {
                event.prevent_default();
                screen.set(Screen::Start);
            }
            return;
        }
        if (event.meta_key() || event.ctrl_key())
            && key.to_lowercase() == "k"
            && screen() == Screen::New
        {
            event.prevent_default();
            if let Some(input) = filter_document
                .get_element_by_id("wl5-q")
                .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                let _ = input.focus();
            }
        }
    });
    let _ = document.add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref());
    // One launcher root per page load; the listener lives with the page.
    handler.forget();
}

/// Navigates the whole page — the editor boots fresh for one project.
pub(crate) fn navigate(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(url);
    }
}

/// Opens a project in the editor: scene paths load the asset, folder-style
/// entries only carry the project name (the engine keeps its live scene).
pub(crate) fn open_project(project: &RecentProject) {
    let name = js_sys::encode_uri_component(&project.name);
    match project.path.as_deref() {
        Some(path) if is_scene_path(path) => {
            let path = js_sys::encode_uri_component(path);
            navigate(&format!("/editor?path={path}&name={name}"));
        }
        _ => navigate(&format!("/editor?name={name}")),
    }
}

/// Whether a path names a loadable scene asset.
pub(crate) fn is_scene_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".ron") || lower.ends_with(".glb") || lower.ends_with(".gltf")
}

/// "Open Existing Project": the browser cannot reveal a folder's absolute
/// path, so ask for the scene asset path the server can resolve.
pub(crate) fn prompt_open_scene() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(path)) = window.prompt_with_message_and_default(
        "Scene asset path (.ron, .glb, .gltf):",
        "editor/scene.ron",
    ) else {
        return;
    };
    let path = path.trim();
    if path.is_empty() {
        return;
    }
    let name = scene_stem(path);
    navigate(&format!(
        "/editor?path={}&name={}",
        js_sys::encode_uri_component(path),
        js_sys::encode_uri_component(name)
    ));
}

/// Project name implied by a scene path (`dir/level.ron` → `level`).
fn scene_stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rsplit_once('.') {
        Some((stem, ext))
            if matches!(ext.to_ascii_lowercase().as_str(), "ron" | "glb" | "gltf") =>
        {
            stem
        }
        _ => base,
    }
}

/// Template "Use"/Next: only the empty template creates a live scene today.
pub(crate) fn use_template(id: &str) {
    if id == "empty" {
        navigate("/editor?new=empty");
    } else if let Some(window) = web_sys::window() {
        let _ = window.alert_with_message(&format!(
            "Template \"{id}\" is not implemented yet — only Empty Project creates a live scene."
        ));
    }
}

/// Mock recents shown until the editor persists real ones (legacy PROJECTS).
fn mock_projects() -> Vec<RecentProject> {
    [
        ("demo", "~/AI-Projects/ornis/demo", "12 minutes ago"),
        ("terrain_test", "~/AI-Projects/terrain_test", "Yesterday"),
        (
            "physics_sandbox",
            "~/AI-Projects/ornis/examples/physics_sandbox",
            "3 days ago",
        ),
        ("ornis_showcase", "~/Projects/ornis_showcase", "Sep 18"),
    ]
    .into_iter()
    .map(|(name, path, date)| RecentProject {
        id: name.into(),
        name: name.into(),
        path: Some(path.into()),
        date: date.into(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::{is_scene_path, scene_stem};

    #[test]
    fn scene_paths_recognized_case_insensitively() {
        assert!(is_scene_path("editor/scene.ron"));
        assert!(is_scene_path("assets/Mesh.GLB"));
        assert!(is_scene_path("a/b.gltf"));
        assert!(!is_scene_path("~/Projects/demo"));
        assert!(!is_scene_path("notes.txt"));
    }

    #[test]
    fn stems_strip_only_scene_extensions() {
        assert_eq!(scene_stem("editor/scene.ron"), "scene");
        assert_eq!(scene_stem("a.glb.ron"), "a.glb");
        assert_eq!(scene_stem("plain"), "plain");
    }
}
