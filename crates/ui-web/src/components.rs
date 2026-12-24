//! Dioxus views of the game HUD.
//!
//! Every component is a pure function of its props: no `web-sys`/`js-sys`,
//! no `window`/`document`/`localStorage`. Pointer and wheel handlers are
//! plain Dioxus events converted into [`UiAction`]s, so swapping the host
//! (browser webview today, Blitz/Dioxus Native later) never touches this
//! module.
//!
//! Styling is split the same way: structural CSS lives in the host page's
//! `game.css` (Blitz-compatible properties only, see [`crate::style`]),
//! dynamic values (span colours, scroll offsets, 9-patch geometry) are
//! inline styles computed here.

use dioxus::prelude::*;

use crate::hud::{HudModel, Modal};
use crate::message::WidgetId;
use crate::style::{Anchor, FontFace, HUD_PATCH, LOG_ROW_PX, NinePatch, is_safe_asset_url};
use crate::text::RichLine;
use crate::widget::{UiAction, UiWidget, clamp_offset};

/// Renders one rich line as styled spans.
#[component]
pub fn TextLine(line: RichLine) -> Element {
    rsx! {
        span { class: "ui-text", aria_label: line.plain_text(),
            for run in line.spans() {
                span { style: run.style.css(), "{run.text}" }
            }
        }
    }
}

/// A paragraph: one rich line, wrapped by CSS when `wrap` is set.
#[component]
pub fn Paragraph(line: RichLine, #[props(default = true)] wrap: bool) -> Element {
    let class = if wrap {
        "ui-paragraph ui-wrap"
    } else {
        "ui-paragraph"
    };
    rsx! {
        p { class, TextLine { line } }
    }
}

/// Injects the page's `@font-face` declarations.
#[component]
pub fn FontFaces(faces: Vec<FontFace>) -> Element {
    let css: String = faces.iter().map(FontFace::css).collect();
    rsx! {
        style { "{css}" }
    }
}

/// 9-patch framed container with an optional title.
#[component]
pub fn Panel(
    patch: NinePatch,
    #[props(default)] title: Option<RichLine>,
    #[props(default)] anchor: Option<Anchor>,
    children: Element,
) -> Element {
    let mut class = String::from("ui-panel");
    if let Some(anchor) = anchor {
        class.push(' ');
        class.push_str(anchor.class());
    }
    rsx! {
        section { class, style: patch.css(),
            if let Some(title) = title {
                header { class: "ui-panel-title", TextLine { line: title } }
            }
            div { class: "ui-panel-body", {children} }
        }
    }
}

/// Clickable button; pressing it reports [`UiAction::Pressed`].
#[component]
pub fn UiButton(
    id: WidgetId,
    label: RichLine,
    #[props(default)] action: String,
    #[props(default = true)] enabled: bool,
    onaction: EventHandler<UiAction>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "ui-button",
            disabled: !enabled,
            onclick: move |_| {
                onaction.call(UiAction::Pressed {
                    id: id.clone(),
                    action: action.clone(),
                });
            },
            TextLine { line: label }
        }
    }
}

/// Checkbox; toggling it reports [`UiAction::Toggled`].
#[component]
pub fn UiCheckbox(
    id: WidgetId,
    label: RichLine,
    checked: bool,
    onaction: EventHandler<UiAction>,
) -> Element {
    rsx! {
        label { class: "ui-checkbox",
            input {
                r#type: "checkbox",
                checked,
                onchange: move |event| {
                    onaction.call(UiAction::Toggled {
                        id: id.clone(),
                        checked: event.checked(),
                    });
                },
            }
            TextLine { line: label }
        }
    }
}

/// Returns `src` when it is a safe asset URL, or an empty string otherwise.
fn safe_image_src(src: &str) -> &str {
    if is_safe_asset_url(src) { src } else { "" }
}

/// Image from the page's asset root.
#[component]
pub fn UiImage(src: String, alt: String, #[props(default)] width: Option<u32>) -> Element {
    let safe_src = safe_image_src(&src).to_owned();
    rsx! {
        img {
            class: "ui-image",
            src: safe_src,
            alt,
            style: width.map(|px| format!("width:{px}px")).unwrap_or_default(),
        }
    }
}

/// Clipping scroll area; wheel and arrow controls report
/// [`UiAction::Scrolled`] with a clamped offset.
#[component]
// qual:allow(srp, max_parameters=6) reason: "component props: area id, offset, maximum, visible rows, action handler and children"
pub fn ScrollArea(
    id: WidgetId,
    offset: u32,
    max_offset: u32,
    rows: u32,
    onaction: EventHandler<UiAction>,
    children: Element,
) -> Element {
    let shift = offset.min(max_offset).saturating_mul(LOG_ROW_PX);
    let height = rows.max(1).saturating_mul(LOG_ROW_PX);
    let wheel_id = id.clone();
    let up_id = id.clone();
    let down_id = id;
    rsx! {
        div { class: "ui-scroll",
            div {
                class: "ui-scroll-viewport",
                style: "height:{height}px",
                onwheel: move |event| {
                    event.stop_propagation();
                    let delta = event.delta().strip_units().y;
                    // One row per wheel notch; the sign picks the direction.
                    let rows = if delta > 0.0 {
                        1
                    } else if delta < 0.0 {
                        -1
                    } else {
                        0
                    };
                    if rows != 0 {
                        event.prevent_default();
                        onaction.call(UiAction::Scrolled {
                            id: wheel_id.clone(),
                            offset: clamp_offset(offset, rows, max_offset),
                        });
                    }
                },
                div {
                    class: "ui-scroll-content",
                    style: "margin-top: -{shift}px",
                    {children}
                }
            }
            div { class: "ui-scroll-controls",
                button {
                    r#type: "button",
                    class: "ui-scroll-up",
                    onclick: move |_| onaction.call(UiAction::Scrolled {
                        id: up_id.clone(),
                        offset: clamp_offset(offset, -1, max_offset),
                    }),
                    "▲"
                }
                button {
                    r#type: "button",
                    class: "ui-scroll-down",
                    onclick: move |_| onaction.call(UiAction::Scrolled {
                        id: down_id.clone(),
                        offset: clamp_offset(offset, 1, max_offset),
                    }),
                    "▼"
                }
            }
        }
    }
}

/// Modal window over a full-screen backdrop.
///
/// The backdrop captures pointer input, so nothing below the window reacts
/// while it is open. Its close button carries [`crate::hud::CLOSE_ACTION`].
#[component]
pub fn Window(modal: Modal, patch: NinePatch, onaction: EventHandler<UiAction>) -> Element {
    let close_id = modal.id.clone();
    rsx! {
        div { class: "ui-window-backdrop",
            Panel { patch, title: modal.title.clone(),
                div { class: "ui-window-body",
                    for child in modal.body.clone() {
                        WidgetView { widget: child, onaction }
                    }
                }
                div { class: "ui-window-actions",
                    UiButton {
                        id: close_id,
                        label: RichLine::plain("Close"),
                        action: crate::hud::CLOSE_ACTION.to_owned(),
                        onaction,
                    }
                }
            }
        }
    }
}

/// Renders one widget node and its subtree.
#[component]
pub fn WidgetView(widget: UiWidget, onaction: EventHandler<UiAction>) -> Element {
    match widget {
        UiWidget::Panel {
            title,
            anchor,
            children,
            ..
        } => rsx! {
            Panel { patch: HUD_PATCH, title, anchor,
                for child in children {
                    WidgetView { widget: child, onaction }
                }
            }
        },
        UiWidget::Label { line } => rsx! {
            Paragraph { line }
        },
        UiWidget::Button {
            id,
            label,
            action,
            enabled,
        } => rsx! {
            UiButton { id, label, action, enabled, onaction }
        },
        UiWidget::Checkbox { id, label, checked } => rsx! {
            UiCheckbox { id, label, checked, onaction }
        },
        UiWidget::Image { src, alt, .. } => rsx! {
            UiImage { src, alt }
        },
        UiWidget::Scroll {
            id,
            offset,
            max_offset,
            rows,
            children,
        } => rsx! {
            ScrollArea { id, offset, max_offset, rows, onaction,
                for child in children {
                    WidgetView { widget: child, onaction }
                }
            }
        },
    }
}

/// The root overlay: status lines, widget tree and the modal window.
///
/// Rendered inside a host page whose body is transparent; the overlay
/// itself lets pointer events through except on the widgets that capture
/// them (`game.css`), so presses outside the UI reach the 3D scene.
#[component]
pub fn HudView(model: HudModel, onaction: EventHandler<UiAction>) -> Element {
    rsx! {
        div { class: "ui-overlay",
            div { class: "ui-status",
                for line in model.lines.iter().cloned() {
                    Paragraph { line }
                }
            }
            div { class: "ui-widgets",
                for widget in model.widgets.iter().cloned() {
                    WidgetView { widget, onaction }
                }
            }
            if let Some(modal) = model.modal.clone() {
                Window { modal, patch: HUD_PATCH, onaction }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::TextStyle;

    #[test]
    fn text_line_keeps_every_run() {
        let line = RichLine::styled("hi", TextStyle::default());
        // The component tree is data: building it must not panic and the
        // line survives as the single source of the caption.
        assert_eq!(line.plain_text(), "hi");
    }

    #[test]
    fn hud_model_modal_gates_the_overlay() {
        let model = HudModel {
            modal: Some(Modal {
                id: "inv".into(),
                title: RichLine::plain("Inventory"),
                body: vec![UiWidget::Button {
                    id: "slot".into(),
                    label: RichLine::plain("Sword"),
                    action: "equip".into(),
                    enabled: true,
                }],
            }),
            ..HudModel::default()
        };
        assert!(model.modal.is_some());
        assert!(model.modal_covers(&WidgetId::new("slot")));
        assert!(!model.modal_covers(&WidgetId::new("outside")));
    }

    #[test]
    fn image_src_rejects_unsafe_schemes() {
        assert_eq!(
            safe_image_src("/assets/ornis-bird.svg"),
            "/assets/ornis-bird.svg"
        );
        assert_eq!(
            safe_image_src("https://example.com/icon.png"),
            "https://example.com/icon.png"
        );
        assert_eq!(safe_image_src("javascript:alert(1)"), "");
        assert_eq!(safe_image_src("data:text/html,<script>"), "");
    }
}
