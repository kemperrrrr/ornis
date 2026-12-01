//! Inline SVG icons from the editor sprite sheet.

use dioxus::prelude::*;

/// One sprite icon (`icons/<name>.svg#icon`), 24×24 viewBox.
///
/// The `<use>` tag is a Rust keyword, so the reference is injected as
/// static markup instead of an rsx element.
#[component]
pub fn Icon(name: &'static str, #[props(default)] class: &'static str) -> Element {
    rsx! {
        svg {
            class: "{class}",
            view_box: "0 0 24 24",
            dangerous_inner_html: format!("<use href=\"icons/{name}.svg#icon\"></use>"),
        }
    }
}
