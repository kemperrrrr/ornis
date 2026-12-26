//! Scene-history keyboard shortcuts: key mapping, platform and editing-target
//! rules.

use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

/// Scene-history action of a `Ctrl/⌘` shortcut key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryShortcut {
    /// `Ctrl/⌘+Z`.
    Undo,
    /// `Ctrl/⌘+Shift+Z` or `Ctrl+Y`.
    Redo,
}

/// Modifiers and context of one keydown event.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShortcutContext {
    /// Shift held.
    pub shift: bool,
    /// Alt held.
    pub alt: bool,
    /// Focus target is a text-editing control.
    pub editing: bool,
    /// Page runs on macOS.
    pub mac: bool,
    /// Meta (⌘) held rather than Ctrl.
    pub meta: bool,
}

/// Maps a `Ctrl/⌘`-modified physical key to Undo / Redo.
///
/// Matches `KeyboardEvent.code()` (`KeyZ`/`KeyY`) rather than the produced
/// character, so the shortcut works on non-Latin layouts too. On macOS
/// `Cmd+Y` is left to the browser (its history), while `Ctrl+Y` still redoes;
/// `Alt` combinations and text-editing controls map to `None` so the browser
/// keeps its native behaviour.
pub fn history_shortcut(code: &str, ctx: ShortcutContext) -> Option<HistoryShortcut> {
    if ctx.editing || ctx.alt {
        return None;
    }
    match code {
        "KeyZ" if ctx.shift => Some(HistoryShortcut::Redo),
        "KeyZ" => Some(HistoryShortcut::Undo),
        "KeyY" if !(ctx.mac && ctx.meta) => Some(HistoryShortcut::Redo),
        _ => None,
    }
}

/// Whether the page runs on macOS (`navigator.platform` reports `Mac…`).
pub fn is_mac_platform() -> bool {
    web_sys::window()
        .and_then(|window| window.navigator().platform().ok())
        .is_some_and(|platform| platform.contains("Mac"))
}

/// Whether the shortcut target is a text-editing control.
pub fn is_editing_target(event: &KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<web_sys::HtmlElement>() else {
        return false;
    };
    let tag = element.tag_name();
    tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" || element.is_content_editable()
}

#[cfg(test)]
mod tests {
    use super::{HistoryShortcut, ShortcutContext, history_shortcut};

    fn ctx(shift: bool, alt: bool, editing: bool, mac: bool, meta: bool) -> ShortcutContext {
        ShortcutContext {
            shift,
            alt,
            editing,
            mac,
            meta,
        }
    }

    #[test]
    fn history_shortcuts_map_undo_redo_and_skip_text_fields() {
        // Physical key codes: a Russian layout still reports `KeyZ`/`KeyY`.
        assert_eq!(
            history_shortcut("KeyZ", ctx(false, false, false, false, false)),
            Some(HistoryShortcut::Undo)
        );
        assert_eq!(
            history_shortcut("KeyZ", ctx(true, false, false, false, false)),
            Some(HistoryShortcut::Redo)
        );
        assert_eq!(
            history_shortcut("KeyY", ctx(false, false, false, false, false)),
            Some(HistoryShortcut::Redo)
        );
        // On macOS Cmd+Y is left to the browser; Ctrl+Y still redoes.
        assert_eq!(
            history_shortcut("KeyY", ctx(false, false, false, true, true)),
            None
        );
        assert_eq!(
            history_shortcut("KeyY", ctx(false, false, false, true, false)),
            Some(HistoryShortcut::Redo)
        );
        assert_eq!(
            history_shortcut("KeyZ", ctx(false, false, false, true, true)),
            Some(HistoryShortcut::Undo)
        );
        // Alt combinations are ignored.
        assert_eq!(
            history_shortcut("KeyZ", ctx(false, true, false, false, false)),
            None
        );
        // Text-editing controls keep their native undo/redo.
        assert_eq!(
            history_shortcut("KeyZ", ctx(false, false, true, false, false)),
            None
        );
        assert_eq!(
            history_shortcut("KeyZ", ctx(true, false, true, false, false)),
            None
        );
        assert_eq!(
            history_shortcut("KeyY", ctx(false, false, true, false, false)),
            None
        );
        assert_eq!(
            history_shortcut("KeyK", ctx(false, false, false, false, false)),
            None
        );
    }
}
