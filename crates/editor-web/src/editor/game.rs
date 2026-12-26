//! Game HUD demo root: the live 3D viewport with the Dioxus UI overlay.
//!
//! The overlay shares the editor's engine session and viewport chrome:
//! status/scene snapshots arrive over the existing transport, are mirrored
//! into a [`HudModel`] (`ornis-ui-web`) and the HUD's actions go back to the
//! engine as ordinary editor commands (`create_entity`, `select`,
//! play/pause). That is the whole engine ↔ webview loop with no second
//! protocol, and the components themselves stay free of browser APIs.

use dioxus::prelude::*;
use editor_protocol::EditorCommand;
use ornis_ui_web::{
    HudModel, Rgba, RichLine, TextStyle, ToEngine, ToUi, UiAction, UiWidget, WidgetId,
    components::{FontFaces, HudView},
    style::{Anchor, FontFace, FontSource},
};

use super::actions::{toggle_pause, toggle_play};
use crate::state::{EditorMode, EditorState, LogLine, Store, send_command};

/// Visible rows of the event log.
const LOG_ROWS: u32 = 6;
/// Character budget of the wrapped status line.
const STATUS_WRAP: usize = 38;
/// Visible rows of the inventory list.
const INVENTORY_ROWS: u32 = 8;
/// Identity of the event log scroll area.
const LOG_ID: &str = "log";
/// Identity of the statistics checkbox.
const STATS_ID: &str = "stats";
/// Identity of the background button that opens the inventory window.
const OPEN_INVENTORY_ID: &str = "open-inventory";
/// Identity of the inventory window.
const INVENTORY_ID: &str = "inventory";
/// Button action prefix that selects an entity by key.
const SELECT_PREFIX: &str = "select:";
/// Dim colour for secondary text.
const DIM: Rgba = Rgba::hex(0x92_92_94);
/// Accent colour for the live status line.
const ACCENT: Rgba = Rgba::hex(0xE8_A3_3D);
/// Error colour for failed console lines.
const ERROR: Rgba = Rgba::hex(0xEB_50_46);

/// The game HUD root, selected by `/game` or `?root=game`.
#[component]
pub fn Game() -> Element {
    let store = use_context_provider(|| Signal::new(EditorState::default()));
    let mut hud = use_context_provider(|| Signal::new(HudModel::default()));
    use_hook(move || super::boot(store));
    use_effect(move || super::boot_viewport(store));
    // Engine → UI: every change of the mirrored session state is folded
    // into the HUD model. The effect reads only the store, so the HUD write
    // cannot retrigger it.
    use_effect(move || {
        let state = store.read();
        let mut model = hud.write();
        sync_hud(&mut model, &state);
    });
    let onaction = move |action: UiAction| handle_action(store, hud, action);

    let state = store.read();
    let show_stats = hud
        .read()
        .checked(&WidgetId::new(STATS_ID))
        .unwrap_or(false);
    let mut model = hud.read().clone();
    model.lines.extend(stats_lines(&state, show_stats));
    drop(state);
    rsx! {
        div { class: "game-root",
            FontFaces { faces: ui_fonts() }
            super::toolbar::ViewportChrome {}
            HudView { model, onaction }
        }
    }
}

/// The page's font faces: the bundled Inter (Latin) with the system stack as
/// the Cyrillic fallback declared in `game.css`.
fn ui_fonts() -> Vec<FontFace> {
    vec![
        FontFace::new("Inter")
            .with_source(FontSource::woff2("/Inter-Regular.woff2"))
            .with_source(FontSource::ttf("/fonts/Inter-Regular.ttf")),
    ]
}

/// Mirrors the editor session into the HUD model (engine → UI).
///
/// Rebuilding the widget tree goes through [`HudModel::apply`], which keeps
/// the page-local scroll offset and check marks of surviving widget ids.
pub(crate) fn sync_hud(hud: &mut HudModel, state: &EditorState) {
    hud.apply(ToUi::Lines {
        lines: status_lines(state),
    });
    hud.apply(ToUi::Widgets {
        widgets: hud_widgets(state),
    });
}

/// Status block: engine identity, mode and entity count.
///
/// The line mixes Russian and English and is pre-wrapped by the same
/// character-budget wrapper the HUD log uses, so the demo shows a wrapped,
/// colour-highlighted line and not only CSS wrapping.
fn status_lines(state: &EditorState) -> Vec<RichLine> {
    let mut lines = vec![RichLine::styled(
        "Ornis HUD · Игровой интерфейс",
        TextStyle::default().bold(),
    )];
    match &state.status {
        Some(status) => {
            let mode = state.mode.as_str();
            let mut line = RichLine::plain(format!(
                "Режим: {mode} · сущностей: {} · {}",
                status.entity_count, status.name
            ));
            let start = "Режим: ".chars().count();
            line.highlight(
                start..start + mode.chars().count(),
                TextStyle::colored(ACCENT).bold(),
            );
            lines.extend(line.wrap(STATUS_WRAP));
            lines.push(RichLine::styled(
                format!("engine v{}", status.version),
                TextStyle::colored(DIM),
            ));
        }
        None => lines.push(RichLine::styled(
            "connecting to the engine…",
            TextStyle::colored(DIM),
        )),
    }
    lines
}

/// Extra statistics lines shown while the checkbox is on.
fn stats_lines(state: &EditorState, show: bool) -> Vec<RichLine> {
    if !show {
        return Vec::new();
    }
    let entities = state.scene.as_ref().map_or(0, |scene| scene.entities.len());
    let selected = state.selected.as_deref().unwrap_or("none");
    vec![
        RichLine::styled("── stats ──", TextStyle::colored(DIM)),
        RichLine::plain(format!("scene entities: {entities}")),
        RichLine::plain(format!("selected: {selected}")),
        RichLine::plain(format!("event cursor: {}", state.event_cursor.get())),
    ]
}

/// Control panel plus the scrollable event log.
fn hud_widgets(state: &EditorState) -> Vec<UiWidget> {
    let play_label = match state.mode {
        EditorMode::Edit => "Play",
        EditorMode::Play => "Pause",
        EditorMode::Paused => "Resume",
    };
    let log: Vec<UiWidget> = state
        .console
        .iter()
        .map(|entry| UiWidget::Label {
            line: console_line(entry),
        })
        .collect();
    let log_rows = u32::try_from(log.len()).unwrap_or(u32::MAX);
    vec![
        UiWidget::Panel {
            id: WidgetId::new("controls"),
            title: Some(RichLine::plain("Controls")),
            anchor: Some(Anchor::TopRight),
            children: vec![
                UiWidget::Image {
                    id: WidgetId::new("logo"),
                    src: "/assets/ornis-bird.svg".into(),
                    alt: "Ornis".into(),
                },
                UiWidget::Button {
                    id: WidgetId::new("play"),
                    label: RichLine::plain(play_label),
                    action: "toggle_play".into(),
                    enabled: true,
                },
                UiWidget::Button {
                    id: WidgetId::new("spawn"),
                    label: RichLine::plain("Spawn entity"),
                    action: "spawn_entity".into(),
                    enabled: true,
                },
                UiWidget::Button {
                    id: WidgetId::new(OPEN_INVENTORY_ID),
                    label: RichLine::plain("Inventory"),
                    action: "open_inventory".into(),
                    enabled: true,
                },
                UiWidget::Checkbox {
                    id: WidgetId::new(STATS_ID),
                    label: RichLine::plain("Show stats"),
                    // The live value is inherited from the previous tree.
                    checked: false,
                },
            ],
        },
        UiWidget::Scroll {
            id: WidgetId::new(LOG_ID),
            offset: 0,
            max_offset: log_rows.saturating_sub(LOG_ROWS),
            rows: LOG_ROWS,
            children: log,
        },
    ]
}

/// One console entry as a HUD line (the wall-clock stamp is browser-only).
fn console_line(entry: &LogLine) -> RichLine {
    let style = if entry.error {
        TextStyle::colored(ERROR)
    } else {
        TextStyle::default()
    };
    let text = if entry.time.is_empty() {
        entry.message.clone()
    } else {
        format!("{} {}", entry.time, entry.message)
    };
    RichLine::styled(text, style)
}

/// Inventory window body: one selectable button per scene entity, in a
/// scroll area when the list is longer than the visible rows.
fn inventory_body(state: &EditorState) -> Vec<UiWidget> {
    let items: Vec<UiWidget> = state
        .scene
        .as_ref()
        .map(|scene| {
            scene
                .entities
                .iter()
                .map(|entity| UiWidget::Button {
                    id: WidgetId::new(entity.key()),
                    label: RichLine::plain(entity.label()),
                    action: format!("{SELECT_PREFIX}{}", entity.key()),
                    enabled: true,
                })
                .collect()
        })
        .unwrap_or_default();
    if items.is_empty() {
        return vec![UiWidget::Label {
            line: RichLine::styled("no entities", TextStyle::colored(DIM)),
        }];
    }
    let rows = u32::try_from(items.len()).unwrap_or(u32::MAX);
    vec![UiWidget::Scroll {
        id: WidgetId::new("inventory-list"),
        offset: 0,
        max_offset: rows.saturating_sub(INVENTORY_ROWS),
        rows: INVENTORY_ROWS,
        children: items,
    }]
}

/// Entity key encoded in a `select:<key>` button action.
fn selected_key(action: &str) -> Option<&str> {
    action.strip_prefix(SELECT_PREFIX)
}

/// Applies one HUD action locally and forwards the resulting message.
fn handle_action(store: Store, mut hud: Signal<HudModel>, action: UiAction) {
    let outgoing = hud.write().interact(action);
    if let Some(ToEngine::Pressed { action, .. }) = outgoing {
        press(store, hud, &action);
    }
}

/// Runs the engine-side effect of one pressed HUD button.
fn press(mut store: Store, mut hud: Signal<HudModel>, action: &str) {
    if action == "toggle_play" {
        if store.read().mode == EditorMode::Edit {
            toggle_play(store);
        } else {
            // Playing pauses, paused resumes.
            toggle_pause(store);
        }
    } else if action == "spawn_entity" {
        send_command(
            store,
            EditorCommand::CreateEntity,
            serde_json::json!({}),
            true,
        );
    } else if action == "open_inventory" {
        let body = inventory_body(&store.read());
        hud.write().apply(ToUi::Open {
            id: WidgetId::new(INVENTORY_ID),
            title: RichLine::plain("Inventory"),
            body,
        });
    } else if let Some(key) = selected_key(action) {
        store.write().select(Some(key.to_owned()));
        hud.write().apply(ToUi::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use editor_protocol::StatusSnapshot;

    fn state_with_status() -> EditorState {
        let mut state = EditorState::default();
        state.status = Some(StatusSnapshot {
            entity_count: 3,
            name: "Ornis Engine".into(),
            version: 7,
            mode: Some("play".into()),
            formats: Vec::new(),
            sequence: 4,
        });
        state
    }

    #[test]
    fn status_lines_mirror_the_engine_snapshot() {
        let state = state_with_status();
        let lines = status_lines(&state);
        let text: Vec<String> = lines.iter().map(RichLine::plain_text).collect();
        assert_eq!(text[0], "Ornis HUD · Игровой интерфейс");
        assert_eq!(
            text.last().map(String::as_str),
            Some("engine v7"),
            "the engine line closes the block"
        );
        assert!(text.len() >= 4, "the bilingual status line wraps");
        let joined = text.join(" ");
        assert!(joined.contains("Режим: edit"), "joined: {joined}");
        assert!(joined.contains("сущностей: 3"), "joined: {joined}");
        assert!(joined.contains("Ornis"), "joined: {joined}");
        assert!(
            lines[1]
                .spans()
                .iter()
                .any(|span| span.style.color == ACCENT),
            "the mode fragment is highlighted"
        );
    }

    #[test]
    fn status_lines_explain_the_missing_engine() {
        let lines = status_lines(&EditorState::default());
        assert_eq!(lines[1].plain_text(), "connecting to the engine…");
    }

    #[test]
    fn stats_lines_only_appear_when_enabled() {
        assert!(stats_lines(&state_with_status(), false).is_empty());
        let lines = stats_lines(&state_with_status(), true);
        assert_eq!(lines.len(), 4);
        assert!(lines[1].plain_text().starts_with("scene entities:"));
    }

    #[test]
    fn control_panel_carries_buttons_and_the_log_scroll() {
        let mut state = state_with_status();
        state.log("engine ready", false);
        state.log("boom", true);
        let widgets = hud_widgets(&state);
        assert_eq!(widgets.len(), 2);
        match &widgets[0] {
            UiWidget::Panel { children, .. } => {
                assert_eq!(children.len(), 5, "logo, play, spawn, inventory, stats");
                assert!(
                    matches!(&children[1], UiWidget::Button { label, .. } if label.plain_text() == "Play")
                );
                assert!(
                    matches!(&children[3], UiWidget::Button { id, action, .. } if id.as_str() == OPEN_INVENTORY_ID && action == "open_inventory"),
                    "inventory launcher has a distinct id from the modal window"
                );
            }
            other => panic!("unexpected widget: {other:?}"),
        }
        match &widgets[1] {
            UiWidget::Scroll {
                max_offset,
                children,
                ..
            } => {
                assert_eq!(*max_offset, 0, "two entries fit in six rows");
                assert_eq!(children.len(), 2);
            }
            other => panic!("unexpected widget: {other:?}"),
        }
    }

    #[test]
    fn inventory_lists_entities_and_encodes_selection() {
        let mut state = state_with_status();
        state.scene = Some(editor_protocol::SceneSnapshot {
            version: 1,
            entity_count: 1,
            entities: vec![editor_protocol::EntitySnapshot {
                id: 4,
                generation: 2,
                components: serde_json::Map::new(),
                parent: None,
                instance_member: false,
                editor: None,
            }],
            lights: serde_json::Value::Null,
            camera: None,
            ambient: serde_json::Value::Null,
            sequence: 1,
            can_undo: false,
            can_redo: false,
        });
        let body = inventory_body(&state);
        match &body[0] {
            UiWidget::Scroll { children, .. } => match &children[0] {
                UiWidget::Button { action, .. } => {
                    assert_eq!(selected_key(action), Some("4:2"));
                }
                other => panic!("unexpected child: {other:?}"),
            },
            other => panic!("unexpected widget: {other:?}"),
        }
        assert!(inventory_body(&EditorState::default())[0] != body[0]);
    }

    #[test]
    fn sync_hud_fills_lines_and_widgets() {
        let mut hud = HudModel::default();
        sync_hud(&mut hud, &state_with_status());
        assert_eq!(hud.lines.len(), 4);
        assert_eq!(hud.widgets.len(), 2);
    }
}
