#![warn(missing_docs)]
//! Dioxus components for the in-game UI of the Ornis WebView overlay.
//!
//! The crate is the reusable half of the game interface (#496 text and
//! fonts, #497 panels, controls, scrolling and windows): Dioxus components
//! on the left, a platform-neutral model on the right.
//!
//! * [`text`] — styled spans, colour fragments and character-budget
//!   wrapping that keeps every fragment's style.
//! * [`hud`] / [`widget`] — the declarative HUD model and its reducer: the
//!   engine sends [`message::ToUi`] updates, the page answers with
//!   [`message::ToEngine`] actions.
//! * [`message`] — the engine ↔ UI wire vocabulary (JSON through serde) and
//!   an in-process [`message::Bridge`] pair (the real transport is the
//!   host's).
//! * [`style`] — CSS helpers shared by the page and components: the font
//!   stack, `@font-face` declarations and 9-patch border-image geometry.
//! * [`components`] — the Dioxus views. They contain no browser API
//!   (`web-sys`, `js-sys`, `window`, `document`, `localStorage`): events are
//!   plain Dioxus handlers, so the same components run under Blitz/Dioxus
//!   Native when the host layer is swapped.

pub mod color;
pub mod components;
pub mod hud;
pub mod message;
pub mod style;
pub mod text;
pub mod widget;

pub use color::Rgba;
pub use hud::{HudModel, LogEntry, Modal};
pub use message::{Bridge, BridgeError, ToEngine, ToUi, WidgetId};
pub use text::{FontSize, FontWeight, RichLine, TextSpan, TextStyle};
pub use widget::{UiAction, UiWidget};
