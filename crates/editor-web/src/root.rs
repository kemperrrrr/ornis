//! URL → application root selection, shared by the wasm entry and tests.

/// Which application the page boots into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    /// Project launcher (recent projects, templates, open/new flows).
    Launcher,
    /// Single-project editor (viewport, hierarchy, inspector, console).
    Editor,
}

/// Picks the root from the page URL parts.
///
/// `/editor` boots the editor; every other path boots the launcher. The
/// `root=editor` query override lets the development entry (`dioxus.html`)
/// reach the editor before the backend grows the `/editor` route.
pub fn pick_root(pathname: &str, search: &str) -> Root {
    if pathname == "/editor" || search.split(['?', '&']).any(|part| part == "root=editor") {
        Root::Editor
    } else {
        Root::Launcher
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_path_and_dev_override_select_the_editor() {
        assert_eq!(pick_root("/editor", ""), Root::Editor);
        assert_eq!(pick_root("/dioxus.html", "?root=editor"), Root::Editor);
        assert_eq!(pick_root("/", ""), Root::Launcher);
        assert_eq!(pick_root("/index.html", "?nowelcome"), Root::Launcher);
        assert_eq!(pick_root("/editorial", ""), Root::Launcher);
        assert_eq!(pick_root("/", "?root=launcher"), Root::Launcher);
    }
}
