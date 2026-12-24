//! The HUD model and its reducer.
//!
//! [`HudModel`] is everything the page draws: status lines, the widget
//! tree and the optional modal window. The engine mutates it with
//! [`HudModel::apply`] (the [`ToUi`] vocabulary), the page mutates it with
//! [`HudModel::interact`] (the [`UiAction`] vocabulary) which also yields
//! the [`ToEngine`] message the host forwards back. Page-local state
//! (scroll offsets, check marks) survives engine rebuilds of the tree.

use serde::{Deserialize, Serialize};

use crate::message::{ToEngine, ToUi, WidgetId};
use crate::text::RichLine;
use crate::widget::{UiAction, UiWidget};

/// First visible row cap for the scrollable log.
pub const LOG_CAP: usize = 200;
/// Button action that dismisses the open modal window.
pub const CLOSE_ACTION: &str = "window.close";

/// One entry appended to a scroll area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    /// The styled line.
    pub line: RichLine,
}

/// Modal window: captures input while present.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Modal {
    /// Identity of the window.
    pub id: WidgetId,
    /// Title rendered in the window border.
    pub title: RichLine,
    /// Contents.
    pub body: Vec<UiWidget>,
}

/// Whole HUD state rendered by the overlay.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HudModel {
    /// Status block, top to bottom.
    pub lines: Vec<RichLine>,
    /// Widget tree below the status block.
    pub widgets: Vec<UiWidget>,
    /// Open modal window, if any.
    pub modal: Option<Modal>,
}

impl HudModel {
    /// Applies one engine update.
    // qual:allow(iosp) reason: "the reducer is one dispatch over the message enum; each arm is a state write or a call that owns its algorithm"
    pub fn apply(&mut self, update: ToUi) {
        match update {
            ToUi::Replace { model } => *self = model,
            ToUi::Lines { lines } => self.lines = lines,
            ToUi::Widgets { mut widgets } => {
                for widget in &mut widgets {
                    widget.inherit_state(&self.widgets);
                }
                self.widgets = widgets;
            }
            ToUi::Log { scroll, entry } => self.append_log(&scroll, entry),
            ToUi::Open { id, title, body } => {
                self.modal = Some(Modal { id, title, body });
            }
            ToUi::Close => self.modal = None,
            ToUi::Checked { id, checked } => {
                self.set_checked(&id, checked);
            }
        }
    }

    /// Handles one page action: updates local state and returns the
    /// message to forward to the engine, if any.
    ///
    /// While a modal window is open, actions for widgets outside of it are
    /// dropped: the window captures input. Pressing a button whose action
    /// is [`CLOSE_ACTION`] closes the window and reports
    /// [`ToEngine::Dismissed`].
    pub fn interact(&mut self, action: UiAction) -> Option<ToEngine> {
        if self.modal.is_some() && !self.modal_covers(action.id()) {
            return None;
        }
        match action {
            UiAction::Pressed { action, .. } if action == CLOSE_ACTION => {
                let modal = self.modal.take()?;
                Some(ToEngine::Dismissed { id: modal.id })
            }
            UiAction::Pressed { id, action } => {
                if matches!(
                    self.find(&id),
                    Some(UiWidget::Button { enabled: false, .. })
                ) {
                    return None;
                }
                Some(ToEngine::Pressed { id, action })
            }
            UiAction::Toggled { id, checked } => {
                self.set_checked(&id, checked);
                Some(ToEngine::Toggled { id, checked })
            }
            UiAction::Scrolled { id, offset } => {
                let offset = self.scroll_to(&id, offset)?;
                Some(ToEngine::Scrolled { id, offset })
            }
        }
    }

    /// Whether `id` belongs to the open modal window (its own id or any
    /// widget in its body); `false` when no window is open.
    pub fn modal_covers(&self, id: &WidgetId) -> bool {
        let Some(modal) = &self.modal else {
            return false;
        };
        modal.id == *id || modal.body.iter().any(|widget| widget.find(id).is_some())
    }

    /// Current check state of a checkbox anywhere in the HUD.
    pub fn checked(&self, id: &WidgetId) -> Option<bool> {
        self.find(id)?.checked()
    }

    /// Appends an entry to a scroll area and keeps the log bounded.
    ///
    /// A view that was following the bottom stays at the bottom; a reader
    /// who scrolled up keeps their position (clamped to the new maximum).
    fn append_log(&mut self, scroll: &WidgetId, entry: LogEntry) {
        let Some(UiWidget::Scroll {
            offset,
            max_offset,
            rows,
            children,
            ..
        }) = self.find_mut(scroll)
        else {
            return;
        };
        let following = *offset >= *max_offset;
        children.push(UiWidget::Label { line: entry.line });
        let removed = children.len().saturating_sub(LOG_CAP);
        if removed > 0 {
            children.drain(..removed);
        }
        *max_offset = (children.len() as u32).saturating_sub(*rows);
        *offset = if following {
            *max_offset
        } else {
            let shift = u32::try_from(removed).unwrap_or(u32::MAX);
            (*offset).saturating_sub(shift).min(*max_offset)
        };
    }

    /// Finds a node in the modal body first, then in the widget tree.
    fn find(&self, id: &WidgetId) -> Option<&UiWidget> {
        self.modal
            .as_ref()
            .and_then(|modal| modal.body.iter().find_map(|widget| widget.find(id)))
            .or_else(|| self.widgets.iter().find_map(|widget| widget.find(id)))
    }

    /// Finds a node in the modal body first, then in the widget tree, mutably.
    fn find_mut(&mut self, id: &WidgetId) -> Option<&mut UiWidget> {
        if let Some(found) = self
            .modal
            .as_mut()
            .and_then(|modal| modal.body.iter_mut().find_map(|widget| widget.find_mut(id)))
        {
            return Some(found);
        }
        self.widgets
            .iter_mut()
            .find_map(|widget| widget.find_mut(id))
    }

    /// Applies a check mark; unknown ids are ignored.
    fn set_checked(&mut self, id: &WidgetId, checked: bool) -> Option<()> {
        self.find_mut(id)?.set_checked(checked)
    }

    /// Applies a scroll offset (clamped); unknown ids are ignored.
    fn scroll_to(&mut self, id: &WidgetId, offset: u32) -> Option<u32> {
        self.find_mut(id)?.scroll_to(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scroll(offset: u32, max_offset: u32) -> UiWidget {
        UiWidget::Scroll {
            id: "log".into(),
            offset,
            max_offset,
            rows: 3,
            children: vec![],
        }
    }

    fn press(id: &str, action: &str) -> UiAction {
        UiAction::Pressed {
            id: id.into(),
            action: action.into(),
        }
    }

    /// Offset of the log scroll, the first widget in these tests.
    fn log_offset(hud: &HudModel) -> Option<u32> {
        match hud.widgets.first()? {
            UiWidget::Scroll { offset, .. } => Some(*offset),
            _ => None,
        }
    }

    #[test]
    fn lines_and_widgets_replace_but_keep_local_state() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![UiWidget::Checkbox {
                id: "stats".into(),
                label: RichLine::plain("Stats"),
                checked: false,
            }],
        });
        hud.interact(UiAction::Toggled {
            id: "stats".into(),
            checked: true,
        });
        hud.apply(ToUi::Widgets {
            widgets: vec![UiWidget::Checkbox {
                id: "stats".into(),
                label: RichLine::plain("Stats"),
                checked: false,
            }],
        });
        assert_eq!(hud.checked(&WidgetId::new("stats")), Some(true));
        hud.apply(ToUi::Lines {
            lines: vec![RichLine::plain("entities: 3")],
        });
        assert_eq!(hud.lines[0].plain_text(), "entities: 3");
    }

    #[test]
    fn log_appends_follows_the_bottom_and_caps() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![scroll(0, 0)],
        });
        for index in 0..4 {
            hud.apply(ToUi::Log {
                scroll: "log".into(),
                entry: LogEntry {
                    line: RichLine::plain(format!("line {index}")),
                },
            });
        }
        assert_eq!(log_offset(&hud), Some(1));
        // A reader who scrolled up keeps their position.
        hud.interact(UiAction::Scrolled {
            id: "log".into(),
            offset: 0,
        });
        hud.apply(ToUi::Log {
            scroll: "log".into(),
            entry: LogEntry {
                line: RichLine::plain("line 4"),
            },
        });
        assert_eq!(log_offset(&hud), Some(0));
    }

    #[test]
    fn interact_forwards_and_clamps() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![scroll(0, 2)],
        });
        assert_eq!(
            hud.interact(UiAction::Scrolled {
                id: "log".into(),
                offset: 9
            }),
            Some(ToEngine::Scrolled {
                id: "log".into(),
                offset: 2
            })
        );
        assert_eq!(
            hud.interact(press("spawn", "spawn_entity")),
            Some(ToEngine::Pressed {
                id: "spawn".into(),
                action: "spawn_entity".into()
            })
        );
        assert_eq!(
            hud.interact(UiAction::Scrolled {
                id: "missing".into(),
                offset: 1
            }),
            None,
            "unknown widgets produce no engine message"
        );
    }

    #[test]
    fn modal_captures_input_until_closed() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![UiWidget::Button {
                id: "spawn".into(),
                label: RichLine::plain("Spawn"),
                action: "spawn_entity".into(),
                enabled: true,
            }],
        });
        hud.apply(ToUi::Open {
            id: "inventory".into(),
            title: RichLine::plain("Inventory"),
            body: vec![UiWidget::Button {
                id: "slot-1".into(),
                label: RichLine::plain("Sword"),
                action: "equip".into(),
                enabled: true,
            }],
        });
        assert!(hud.modal.is_some());
        assert_eq!(hud.interact(press("spawn", "spawn_entity")), None);
        assert_eq!(
            hud.interact(press("slot-1", "equip")),
            Some(ToEngine::Pressed {
                id: "slot-1".into(),
                action: "equip".into()
            }),
            "the window's own widgets stay live"
        );
        assert_eq!(
            hud.interact(press("inventory", CLOSE_ACTION)),
            Some(ToEngine::Dismissed {
                id: "inventory".into()
            })
        );
        assert!(hud.modal.is_none());
    }

    #[test]
    fn log_is_capped_at_the_configured_size() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![scroll(0, 0)],
        });
        for index in 0..(LOG_CAP + 5) {
            hud.apply(ToUi::Log {
                scroll: "log".into(),
                entry: LogEntry {
                    line: RichLine::plain(format!("line {index}")),
                },
            });
        }
        match &hud.widgets[0] {
            UiWidget::Scroll { children, .. } => assert_eq!(children.len(), LOG_CAP),
            other => panic!("unexpected widget: {other:?}"),
        }
    }

    #[test]
    fn open_checked_and_close_updates() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Open {
            id: "inv".into(),
            title: RichLine::plain("Inventory"),
            body: vec![],
        });
        hud.apply(ToUi::Checked {
            id: "stats".into(),
            checked: true,
        });
        assert!(hud.modal.is_some());
        hud.apply(ToUi::Close);
        assert!(hud.modal.is_none());
        hud.apply(ToUi::Widgets {
            widgets: vec![UiWidget::Checkbox {
                id: "stats".into(),
                label: RichLine::plain("Stats"),
                checked: false,
            }],
        });
        hud.apply(ToUi::Checked {
            id: "stats".into(),
            checked: true,
        });
        assert_eq!(hud.checked(&WidgetId::new("stats")), Some(true));
    }

    #[test]
    fn replace_swaps_the_whole_model() {
        let mut hud = HudModel::default();
        let next = HudModel {
            lines: vec![RichLine::plain("fresh")],
            ..HudModel::default()
        };
        hud.apply(ToUi::Replace {
            model: next.clone(),
        });
        assert_eq!(hud, next);
    }

    #[test]
    fn model_round_trips_as_json() {
        let hud = HudModel {
            lines: vec![RichLine::plain("Привет")],
            widgets: vec![scroll(1, 2)],
            modal: None,
        };
        let json = serde_json::to_string(&hud).expect("model serializes");
        let back: HudModel = serde_json::from_str(&json).expect("model parses");
        assert_eq!(back, hud);
    }

    #[test]
    fn close_without_modal_and_disabled_buttons_produce_no_message() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![UiWidget::Button {
                id: "locked".into(),
                label: RichLine::plain("Locked"),
                action: "unlock".into(),
                enabled: false,
            }],
        });
        assert_eq!(
            hud.interact(press("inv", CLOSE_ACTION)),
            None,
            "closing when no modal is open must not emit Dismissed"
        );
        assert_eq!(
            hud.interact(press("locked", "unlock")),
            None,
            "disabled buttons must not emit Pressed"
        );
    }

    #[test]
    fn modal_widgets_take_precedence_in_find_and_log_shifts_offset_on_cap() {
        let mut hud = HudModel::default();
        hud.apply(ToUi::Widgets {
            widgets: vec![
                UiWidget::Checkbox {
                    id: "dup".into(),
                    label: RichLine::plain("Bg"),
                    checked: false,
                },
                scroll(0, 0),
            ],
        });
        hud.apply(ToUi::Open {
            id: "dlg".into(),
            title: RichLine::plain("Dialog"),
            body: vec![UiWidget::Checkbox {
                id: "dup".into(),
                label: RichLine::plain("Modal"),
                checked: true,
            }],
        });
        assert_eq!(hud.checked(&WidgetId::new("dup")), Some(true));
        hud.apply(ToUi::Close);

        for index in 0..LOG_CAP {
            hud.apply(ToUi::Log {
                scroll: "log".into(),
                entry: LogEntry {
                    line: RichLine::plain(format!("entry {index}")),
                },
            });
        }
        hud.interact(UiAction::Scrolled {
            id: "log".into(),
            offset: 5,
        });
        hud.apply(ToUi::Log {
            scroll: "log".into(),
            entry: LogEntry {
                line: RichLine::plain("overflow"),
            },
        });
        assert_eq!(
            hud.find(&WidgetId::new("log")).and_then(|w| match w {
                UiWidget::Scroll { offset, .. } => Some(*offset),
                _ => None,
            }),
            Some(4),
            "scrolled-up reader shifts offset when oldest entry is evicted"
        );
    }
}
