//! Engine ↔ UI messages of the game HUD.
//!
//! The engine pushes [`ToUi`] updates, the page answers with [`ToEngine`]
//! actions; both serialize to JSON tagged by `type` so the same vocabulary
//! travels over the shell IPC, a WebSocket or an in-process channel.
//! [`Bridge::pair`] is the in-process transport used by tests and by a host
//! that runs the HUD on the engine thread; a webview host plugs its own
//! transport into the same two endpoints.

use std::fmt;

use crossbeam_channel::{Receiver, Sender, unbounded};
use serde::{Deserialize, Serialize};

use crate::hud::{HudModel, LogEntry};
use crate::text::RichLine;
use crate::widget::UiWidget;

/// Identity of one interactive HUD element ("inventory", "log").
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WidgetId(String);

impl WidgetId {
    /// Wraps a stable widget name.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WidgetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// qual:allow(dry, boilerplate) reason: "ids are plain strings on the wire; the conversions keep protocol construction at the boundary readable"
impl From<&str> for WidgetId {
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

// qual:allow(dry, boilerplate) reason: "same conversion for owned names produced by the engine"
impl From<String> for WidgetId {
    fn from(id: String) -> Self {
        Self(id)
    }
}

/// Engine → UI update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToUi {
    /// Replace the whole HUD (initial state, a layout change).
    Replace {
        /// The complete new model.
        model: HudModel,
    },
    /// Replace the status block with these lines.
    Lines {
        /// Lines rendered top to bottom.
        lines: Vec<RichLine>,
    },
    /// Replace the widget tree, keeping scroll offsets and check marks of
    /// widgets whose id survived.
    Widgets {
        /// The new tree.
        widgets: Vec<UiWidget>,
    },
    /// Append one entry to a scroll area's content.
    Log {
        /// Scroll area that owns the entry.
        scroll: WidgetId,
        /// The appended entry.
        entry: LogEntry,
    },
    /// Open a modal window; it captures input until closed.
    Open {
        /// Identity of the window.
        id: WidgetId,
        /// Window title.
        title: RichLine,
        /// Contents rendered inside the window.
        body: Vec<UiWidget>,
    },
    /// Close the open modal window.
    Close,
    /// Set a checkbox's checked state.
    Checked {
        /// Checkbox identity.
        id: WidgetId,
        /// New state.
        checked: bool,
    },
}

/// UI → engine action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToEngine {
    /// A button was pressed; `action` is its semantic action name.
    Pressed {
        /// Button identity.
        id: WidgetId,
        /// Action the engine maps to a command ("spawn_entity").
        action: String,
    },
    /// A checkbox changed.
    Toggled {
        /// Checkbox identity.
        id: WidgetId,
        /// New state.
        checked: bool,
    },
    /// A scroll area moved.
    Scrolled {
        /// Scroll area identity.
        id: WidgetId,
        /// First visible row after clamping.
        offset: u32,
    },
    /// The user dismissed a modal window.
    Dismissed {
        /// Identity of the closed window.
        id: WidgetId,
    },
}

/// Why a bridge operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BridgeError {
    /// The other end of the channel was dropped.
    #[error("the HUD channel is closed")]
    Closed,
}

/// In-process pair of HUD endpoints over unbounded crossbeam channels
/// (intended for tests and in-process demos).
pub struct Bridge;

impl Bridge {
    /// Creates the two ends: the page side and the engine side.
    pub fn pair() -> (UiEndpoint, EngineEndpoint) {
        let (action_tx, action_rx) = unbounded();
        let (update_tx, update_rx) = unbounded();
        (
            UiEndpoint {
                outgoing: action_tx,
                incoming: update_rx,
            },
            EngineEndpoint {
                outgoing: update_tx,
                incoming: action_rx,
            },
        )
    }
}

/// Page end of a HUD bridge: renders [`ToUi`], emits [`ToEngine`].
pub struct UiEndpoint {
    outgoing: Sender<ToEngine>,
    incoming: Receiver<ToUi>,
}

impl UiEndpoint {
    /// Sends one action to the engine.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Closed`] when the engine end was dropped.
    pub fn send(&self, message: ToEngine) -> Result<(), BridgeError> {
        self.outgoing.send(message).map_err(|_| BridgeError::Closed)
    }

    /// Takes the next pending update without blocking.
    pub fn try_recv(&self) -> Option<ToUi> {
        self.incoming.try_recv().ok()
    }

    /// Waits for the next update.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Closed`] when the engine end was dropped.
    pub fn recv(&self) -> Result<ToUi, BridgeError> {
        self.incoming.recv().map_err(|_| BridgeError::Closed)
    }
}

/// Engine end of a HUD bridge: emits [`ToUi`], consumes [`ToEngine`].
pub struct EngineEndpoint {
    outgoing: Sender<ToUi>,
    incoming: Receiver<ToEngine>,
}

impl EngineEndpoint {
    /// Sends one update to the page.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Closed`] when the page end was dropped.
    pub fn send(&self, message: ToUi) -> Result<(), BridgeError> {
        self.outgoing.send(message).map_err(|_| BridgeError::Closed)
    }

    /// Takes the next pending action without blocking.
    pub fn try_recv(&self) -> Option<ToEngine> {
        self.incoming.try_recv().ok()
    }

    /// Waits for the next action.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Closed`] when the page end was dropped.
    pub fn recv(&self) -> Result<ToEngine, BridgeError> {
        self.incoming.recv().map_err(|_| BridgeError::Closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_round_trip_through_the_bridge() {
        let (ui, engine) = Bridge::pair();
        ui.send(ToEngine::Pressed {
            id: "spawn".into(),
            action: "spawn_entity".into(),
        })
        .expect("engine end alive");
        assert_eq!(
            engine.recv().expect("action arrives"),
            ToEngine::Pressed {
                id: WidgetId::new("spawn"),
                action: "spawn_entity".into()
            }
        );
        assert_eq!(engine.try_recv(), None, "the queue is drained");
    }

    #[test]
    fn updates_round_trip_through_the_bridge() {
        let (ui, engine) = Bridge::pair();
        engine
            .send(ToUi::Lines {
                lines: vec![RichLine::plain("Привет, ornis")],
            })
            .expect("page end alive");
        match ui.try_recv() {
            Some(ToUi::Lines { lines }) => {
                assert_eq!(lines[0].plain_text(), "Привет, ornis");
            }
            other => panic!("unexpected update: {other:?}"),
        }
    }

    #[test]
    fn dropped_end_is_a_closed_error() {
        let (ui, engine) = Bridge::pair();
        drop(engine);
        assert_eq!(
            ui.send(ToEngine::Toggled {
                id: "stats".into(),
                checked: true
            }),
            Err(BridgeError::Closed)
        );
    }

    #[test]
    fn json_codecs_are_tagged_and_directional() {
        let action = ToEngine::Scrolled {
            id: "log".into(),
            offset: 3,
        };
        let json = serde_json::to_string(&action).expect("action serializes");
        assert!(json.contains("\"type\":\"scrolled\""));
        assert_eq!(
            serde_json::from_str::<ToEngine>(&json).expect("action parses"),
            action
        );
        assert!(
            serde_json::from_str::<ToUi>(&json).is_err(),
            "an action is not an engine update"
        );

        let update = ToUi::Close;
        let json = serde_json::to_string(&update).expect("update serializes");
        assert_eq!(
            serde_json::from_str::<ToUi>(&json).expect("update parses"),
            update
        );
        assert!(serde_json::from_str::<ToEngine>(&json).is_err());
    }

    #[test]
    fn widget_ids_serialize_as_plain_strings() {
        let id = WidgetId::new("inventory");
        assert_eq!(id.to_string(), "inventory");
        assert_eq!(id.as_str(), "inventory");
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"inventory\"");
        assert_eq!(WidgetId::from("x").as_str(), "x");
        assert_eq!(WidgetId::from(String::from("y")).as_str(), "y");
    }
}
