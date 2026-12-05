//! Bottom browser panel: Project (the sandbox file listing) and Console tabs.

use dioxus::prelude::*;
use editor_protocol::{FileEntry, FileKind, FileListing};
use wasm_bindgen_futures::spawn_local;

use crate::editor::actions::open_scene;
use crate::editor::icon::Icon;
use crate::state::{LogLine, Store};
use crate::transport;

/// Which bottom page is visible.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    /// The project file listing.
    #[default]
    Assets,
    /// Live console log.
    Console,
}

/// The Project panel's listing state: the last answer or the reason the
/// last request failed. One value, so no half-updated pair can exist.
#[derive(Clone, PartialEq, Default)]
enum Listing {
    /// No listing yet (the panel has not asked, or the answer is in flight).
    #[default]
    Idle,
    /// The last listing of a sandbox directory.
    Loaded(FileListing),
    /// Why the last listing failed.
    Failed(String),
}

/// The bottom panel with its two pages.
#[component]
pub fn BrowserPanel() -> Element {
    let page = use_signal(Page::default);
    let assets_active = page() == Page::Assets;
    let console_active = page() == Page::Console;

    rsx! {
        div { class: "panel browser-panel",
            BrowserTabs { page: page, assets_active: assets_active, console_active: console_active }
            ProjectPage { active: assets_active }
            ConsolePage { active: console_active }
        }
    }
}

/// The Project / Console tab strip.
#[component]
fn BrowserTabs(page: Signal<Page>, assets_active: bool, console_active: bool) -> Element {
    rsx! {
        div { class: "tabs", role: "tablist",
            button {
                class: if assets_active { "tab active" } else { "tab" },
                "data-tab": "assets",
                onclick: move |_| page.set(Page::Assets),
                Icon { name: "folder" }
                "Project"
            }
            button {
                class: if console_active { "tab active" } else { "tab" },
                "data-tab": "console",
                onclick: move |_| page.set(Page::Console),
                svg {
                    view_box: "0 0 24 24",
                    rect { x: "3", y: "4", width: "18", height: "16", rx: "2", fill: "none", stroke: "currentColor", stroke_width: "2" }
                    path { d: "M7 9l3 3-3 3M12 15h5", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }
                }
                "Console"
            }
        }
    }
}

/// The Project page: the sandbox file listing with its breadcrumb trail.
#[component]
fn ProjectPage(active: bool) -> Element {
    let store = use_context::<Store>();
    let listing = use_signal(Listing::default);
    // Number of the newest listing request: only the newest request may
    // publish its answer, so a slow earlier response cannot overwrite the
    // directory the user actually opened.
    let request = use_signal(|| 0u64);

    // The listing is fetched once when the page mounts; it stays until the
    // user walks into another directory.
    use_hook(move || refresh_listing(listing, request, String::new()));

    let (entries, error, path) = listing_parts(&listing());
    let trail = breadcrumbs(&path);
    let trail_len = trail.len();
    let formats = store
        .read()
        .status
        .as_ref()
        .map(|status| status.formats.clone())
        .unwrap_or_default();

    rsx! {
        div { class: if active { "tab-page" } else { "tab-page hidden" }, id: "tab-assets",
            nav { class: "crumb", id: "crumb", aria_label: "Folder path",
                for (index, (label, target)) in trail.into_iter().enumerate() {
                    button {
                        class: "crumb-item",
                        onclick: move |_| refresh_listing(listing, request, target.clone()),
                        "{label}"
                    }
                    if index + 1 < trail_len {
                        span { class: "crumb-sep" }
                    }
                }
            }
            div { class: "folder-grid", id: "folder-grid",
                if let Some(reason) = error {
                    p { class: "muted", "Listing failed: {reason}" }
                } else if entries.is_empty() {
                    p { class: "muted", "This folder is empty." }
                } else {
                    for entry in entries {
                        FileTile {
                            key: "{entry.path}",
                            entry: entry,
                            formats: formats.clone(),
                            listing: listing,
                            request: request,
                        }
                    }
                }
            }
        }
    }
}

/// The listing as the panel draws it: the entries, the failure reason and
/// the listed path.
fn listing_parts(listing: &Listing) -> (Vec<FileEntry>, Option<String>, String) {
    match listing {
        Listing::Idle => (Vec::new(), None, String::new()),
        Listing::Loaded(loaded) => (loaded.entries.clone(), None, loaded.path.clone()),
        Listing::Failed(reason) => (Vec::new(), Some(reason.clone()), String::new()),
    }
}

/// Claims the number of a listing request.
///
/// The returned number is newer than every earlier claim, so the answer of
/// the newest request is the one the panel shows.
fn claim_request(newest: &mut u64) -> u64 {
    *newest += 1;
    *newest
}

/// Lists one directory of the editor sandbox and stores the answer.
///
/// `path` is workspace-relative; an empty path lists the sandbox root.
/// Every call takes a request number; only the newest request may publish
/// its answer, so two quick clicks end with the directory the user opened
/// last — not with whichever answer happens to arrive last.
fn refresh_listing(mut listing: Signal<Listing>, mut request: Signal<u64>, path: String) {
    let mine = {
        let mut newest = request.write();
        claim_request(&mut newest)
    };
    spawn_local(async move {
        let answer = match transport::fetch_files(&path).await {
            Ok(loaded) => Listing::Loaded(loaded),
            Err(reason) => Listing::Failed(reason),
        };
        if *request.read() != mine {
            return;
        }
        listing.set(answer);
    });
}

/// The Console page: the live log of the editor session.
#[component]
fn ConsolePage(active: bool) -> Element {
    let store = use_context::<Store>();
    let lines = store.read().console.clone();

    // Keep the newest line visible (legacy `scrollTop = scrollHeight`).
    use_effect(move || {
        let _ = store.read().console.len();
        #[cfg(target_arch = "wasm32")]
        if let Some(log) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("console-log"))
        {
            log.set_scroll_top(log.scroll_height());
        }
    });

    rsx! {
        div { class: if active { "tab-page" } else { "tab-page hidden" }, id: "tab-console",
            div { class: "console", id: "console-log",
                div {
                    span { class: "muted", "[live]" }
                    " editor-v2 starting…"
                }
                for line in lines {
                    ConsoleLine { line: line }
                }
            }
        }
    }
}

/// One console line; error lines carry the `[error]` tag.
#[component]
fn ConsoleLine(line: LogLine) -> Element {
    let tag = if line.error { "[error]" } else { "[live]" };
    rsx! {
        div {
            span { class: "muted", "{tag}" }
            " {line.message}"
        }
    }
}

/// One file or directory tile of the Project panel.
#[component]
fn FileTile(
    entry: FileEntry,
    formats: Vec<String>,
    listing: Signal<Listing>,
    request: Signal<u64>,
) -> Element {
    let store = use_context::<Store>();
    let icon = match entry.kind {
        FileKind::Directory => "folder",
        FileKind::File => "shapes",
    };
    let path = entry.path.clone();
    let name = entry.name.clone();

    rsx! {
        button {
            class: "folder-tile",
            title: "{path}",
            onclick: {
                let entry = entry.clone();
                let formats = formats.clone();
                move |_| open_entry(store, listing, request, entry.clone(), &formats)
            },
            Icon { name: icon }
            span { "{name}" }
        }
    }
}

/// Opens one listed entry: a directory is listed, a file is loaded when the
/// engine knows its format.
fn open_entry(
    store: Store,
    listing: Signal<Listing>,
    request: Signal<u64>,
    entry: FileEntry,
    formats: &[String],
) {
    match entry.kind {
        FileKind::Directory => refresh_listing(listing, request, entry.path),
        FileKind::File => open_file(store, entry, formats),
    }
}

/// Loads a listed file as a scene, or logs that the engine cannot import it.
fn open_file(mut store: Store, entry: FileEntry, formats: &[String]) {
    let name = entry.name;
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_lowercase());
    let known = extension
        .as_ref()
        .is_some_and(|extension| formats.iter().any(|format| format == extension));
    if known {
        let path = entry.path;
        spawn_local(async move {
            open_scene(store, &path, None).await;
        });
    } else {
        store
            .write()
            .log(format!("{name}: the engine has no importer for it"), true);
    }
}

/// The breadcrumb trail of a listed directory: the sandbox root and every
/// path segment up to the listed one.
fn breadcrumbs(path: &str) -> Vec<(String, String)> {
    let mut trail = vec![("project".to_string(), String::new())];
    let mut current = String::new();
    for segment in path.split('/').filter(|segment| !segment.is_empty()) {
        if !current.is_empty() {
            current.push('/');
        }
        current.push_str(segment);
        trail.push((segment.to_string(), current.clone()));
    }
    trail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listing_request_claims_a_newer_number() {
        let mut newest = 0u64;
        assert_eq!(claim_request(&mut newest), 1);
        assert_eq!(claim_request(&mut newest), 2);
        assert_eq!(newest, 2);
    }

    #[test]
    fn breadcrumbs_walk_from_the_root_to_the_listed_directory() {
        assert_eq!(
            breadcrumbs(""),
            vec![("project".to_string(), String::new())]
        );
        assert_eq!(
            breadcrumbs("assets"),
            vec![
                ("project".to_string(), String::new()),
                ("assets".to_string(), "assets".to_string()),
            ]
        );
        assert_eq!(
            breadcrumbs("assets/scenes"),
            vec![
                ("project".to_string(), String::new()),
                ("assets".to_string(), "assets".to_string()),
                ("scenes".to_string(), "assets/scenes".to_string()),
            ]
        );
    }
}
