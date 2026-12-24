//! URL → application root selection, shared by the wasm entry and tests.

/// Which application the page boots into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    /// Project launcher (recent projects, templates, open/new flows).
    Launcher,
    /// Single-project editor (viewport, hierarchy, inspector, console).
    Editor,
    /// Game screen: the 3D viewport with the Dioxus HUD overlay on top.
    Game,
}

/// Picks the root from the page URL parts.
///
/// `/editor` boots the editor, `/game` the game screen; every other path
/// boots the launcher. The `root=editor` / `root=game` query override lets a
/// plain static file server (no backend routing) reach those roots as well.
pub fn pick_root(pathname: &str, search: &str) -> Root {
    let override_root = search
        .split(['?', '&'])
        .find_map(|part| part.strip_prefix("root="));
    match override_root {
        Some("game") => Root::Game,
        Some("editor") => Root::Editor,
        Some("launcher") => Root::Launcher,
        _ => match pathname {
            "/game" => Root::Game,
            "/editor" => Root::Editor,
            _ => Root::Launcher,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_path_and_dev_override_select_the_editor() {
        assert_eq!(pick_root("/editor", ""), Root::Editor);
        assert_eq!(pick_root("/index.html", "?root=editor"), Root::Editor);
        assert_eq!(pick_root("/", ""), Root::Launcher);
        assert_eq!(pick_root("/index.html", "?v=2"), Root::Launcher);
        assert_eq!(pick_root("/editorial", ""), Root::Launcher);
        assert_eq!(pick_root("/", "?root=launcher"), Root::Launcher);
    }

    #[test]
    fn game_path_and_dev_override_select_the_game() {
        assert_eq!(pick_root("/game", ""), Root::Game);
        assert_eq!(pick_root("/index.html", "?root=game"), Root::Game);
        assert_eq!(pick_root("/", "?a=1&root=game"), Root::Game);
        assert_eq!(pick_root("/game", "?root=editor"), Root::Editor);
    }
}
