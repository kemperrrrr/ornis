//! Widget tree of the game HUD.
//!
//! One enum describes every interface element the page renders: text,
//! images and the interactive controls. The tree is plain data
//! (serde-serializable), so the engine can rebuild it over the wire and the
//! Dioxus views stay a pure function of it. The host CSS makes only the
//! controls capture pointer input, so presses over decorations reach the
//! 3D scene underneath.

use serde::{Deserialize, Serialize};

use crate::message::WidgetId;
use crate::style::Anchor;
use crate::text::RichLine;

/// Action a widget reports upward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiAction {
    /// A button was pressed.
    Pressed {
        /// Button identity.
        id: WidgetId,
        /// Semantic action name of the button.
        action: String,
    },
    /// A checkbox was toggled.
    Toggled {
        /// Checkbox identity.
        id: WidgetId,
        /// State after the toggle.
        checked: bool,
    },
    /// A scroll area was moved.
    Scrolled {
        /// Scroll area identity.
        id: WidgetId,
        /// Requested first visible row.
        offset: u32,
    },
}

impl UiAction {
    /// The widget this action belongs to.
    pub fn id(&self) -> &WidgetId {
        match self {
            Self::Pressed { id, .. } | Self::Toggled { id, .. } | Self::Scrolled { id, .. } => id,
        }
    }
}

/// Clamps a scroll offset after `delta` rows to `[0, max]`.
///
/// The one place scroll arithmetic lives: the HUD reducer and the wheel
/// handler of the scroll area both go through it, so a drag can never leave
/// the content range.
pub fn clamp_offset(offset: u32, delta: i64, max: u32) -> u32 {
    i64::from(offset)
        .saturating_add(delta)
        .clamp(0, i64::from(max)) as u32
}

/// One node of the HUD tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiWidget {
    /// Bordered container with an optional title.
    Panel {
        /// Stable identity for state inheritance.
        id: WidgetId,
        /// Optional heading rendered in the border.
        title: Option<RichLine>,
        /// Screen anchor; `None` keeps the panel in normal flow.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<Anchor>,
        /// Nested widgets.
        children: Vec<Self>,
    },
    /// Static styled text.
    Label {
        /// The text.
        line: RichLine,
    },
    /// Clickable button carrying a semantic action name.
    Button {
        /// Button identity.
        id: WidgetId,
        /// Caption.
        label: RichLine,
        /// Action name forwarded to the engine on press.
        action: String,
        /// Whether the button reacts to presses.
        enabled: bool,
    },
    /// Checkbox with its current state.
    Checkbox {
        /// Checkbox identity.
        id: WidgetId,
        /// Caption.
        label: RichLine,
        /// Current state.
        checked: bool,
    },
    /// Image loaded from the page's asset root.
    Image {
        /// Element identity.
        id: WidgetId,
        /// Relative URL.
        src: String,
        /// Alternative text.
        alt: String,
    },
    /// Clipping scroll area over a fixed number of visible rows.
    Scroll {
        /// Scroll area identity.
        id: WidgetId,
        /// First visible row.
        offset: u32,
        /// Highest useful offset (`content rows - visible rows`).
        max_offset: u32,
        /// Visible rows.
        rows: u32,
        /// Scrollable content.
        children: Vec<Self>,
    },
}

impl UiWidget {
    /// Identity of the node, for every variant that has one.
    pub fn id(&self) -> Option<&WidgetId> {
        match self {
            Self::Panel { id, .. }
            | Self::Button { id, .. }
            | Self::Checkbox { id, .. }
            | Self::Image { id, .. }
            | Self::Scroll { id, .. } => Some(id),
            Self::Label { .. } => None,
        }
    }

    /// Nested widgets of a container (empty for leaves).
    pub fn children(&self) -> &[Self] {
        match self {
            Self::Panel { children, .. } | Self::Scroll { children, .. } => children,
            _ => &[],
        }
    }

    /// Mutable nested widgets of a container.
    // qual:allow(srp, nms) reason: "the method exists to hand out the mutable children; the mutation happens through the returned reference, which the &mut self check cannot see"
    pub fn children_mut(&mut self) -> Option<&mut Vec<Self>> {
        match self {
            Self::Panel { children, .. } | Self::Scroll { children, .. } => Some(children),
            _ => None,
        }
    }

    /// Finds a node by id in this subtree.
    pub fn find(&self, id: &WidgetId) -> Option<&Self> {
        if self.id() == Some(id) {
            return Some(self);
        }
        self.children().iter().find_map(|child| child.find(id))
    }

    /// Finds a node by id in this subtree, mutably.
    pub fn find_mut(&mut self, id: &WidgetId) -> Option<&mut Self> {
        if self.id() == Some(id) {
            return Some(self);
        }
        self.children_mut()?
            .iter_mut()
            .find_map(|child| child.find_mut(id))
    }

    /// The checkbox state, when this node is a checkbox.
    pub fn checked(&self) -> Option<bool> {
        match self {
            Self::Checkbox { checked, .. } => Some(*checked),
            _ => None,
        }
    }

    /// Sets a checkbox state; `None` when this node is not a checkbox.
    // qual:allow(srp, nms) reason: "the guard pattern rewrites only the checkbox variant; the &mut self is needed for the field assignment the check does not follow"
    pub fn set_checked(&mut self, value: bool) -> Option<()> {
        let Self::Checkbox { checked, .. } = self else {
            return None;
        };
        *checked = value;
        Some(())
    }

    /// Moves a scroll area to `offset`, clamped to its content, and returns
    /// the applied value. `None` when this node is not a scroll area.
    // qual:allow(srp, nms) reason: "the offset write happens through the destructured field; the &mut self is the point of the method"
    pub fn scroll_to(&mut self, offset: u32) -> Option<u32> {
        let Self::Scroll {
            offset: current,
            max_offset,
            ..
        } = self
        else {
            return None;
        };
        *current = offset.min(*max_offset);
        Some(*current)
    }

    /// Copies the page-local state (scroll offset, check mark) from the node
    /// with the same id in `previous`.
    ///
    /// The engine rebuilds the tree on every update; without this a new log
    /// line would reset the scroll position and a redraw would uncheck the
    /// user's boxes.
    // qual:allow(iosp) reason: "one recursive rebuild step: find the counterpart by id, copy its local state, then recurse; the match in inherit_from is the whole copy rule"
    pub fn inherit_state(&mut self, previous: &[Self]) {
        if let Some(old) = self
            .id()
            .and_then(|id| previous.iter().find_map(|node| node.find(id)))
        {
            self.inherit_from(old);
        }
        if let Some(children) = self.children_mut() {
            for child in children {
                child.inherit_state(previous);
            }
        }
    }

    /// Copies the page-local state of the node with the same id.
    fn inherit_from(&mut self, old: &Self) {
        match (&mut *self, old) {
            (
                Self::Scroll {
                    offset, max_offset, ..
                },
                Self::Scroll {
                    offset: old_offset, ..
                },
            ) => *offset = (*old_offset).min(*max_offset),
            (Self::Checkbox { checked, .. }, Self::Checkbox { checked: old, .. }) => {
                *checked = *old;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button(id: &str) -> UiWidget {
        UiWidget::Button {
            id: id.into(),
            label: RichLine::plain(id),
            action: id.to_owned(),
            enabled: true,
        }
    }

    fn scroll(id: &str, offset: u32, max_offset: u32) -> UiWidget {
        UiWidget::Scroll {
            id: id.into(),
            offset,
            max_offset,
            rows: 4,
            children: vec![UiWidget::Label {
                line: RichLine::plain("row"),
            }],
        }
    }

    #[test]
    fn find_walks_nested_children() {
        let tree = UiWidget::Panel {
            id: "root".into(),
            title: None,
            anchor: None,
            children: vec![scroll("log", 0, 3)],
        };
        assert!(tree.find(&WidgetId::new("log")).is_some());
        assert!(tree.find(&WidgetId::new("missing")).is_none());
        let mut tree = tree;
        let found = tree
            .find_mut(&WidgetId::new("log"))
            .expect("nested node found");
        assert_eq!(found.scroll_to(99), Some(3), "offset clamps to max");
    }

    #[test]
    fn scroll_actions_clamp_to_content() {
        let mut area = scroll("log", 1, 2);
        assert_eq!(area.scroll_to(0), Some(0));
        assert_eq!(area.scroll_to(7), Some(2));
        assert_eq!(button("b").scroll_to(1), None);
        assert_eq!(clamp_offset(2, 1, 3), 3);
        assert_eq!(clamp_offset(0, -1, 3), 0);
        assert_eq!(clamp_offset(1, -5, 3), 0);
    }

    #[test]
    fn checkbox_state_reads_and_writes() {
        let mut box_ = UiWidget::Checkbox {
            id: "stats".into(),
            label: RichLine::plain("Stats"),
            checked: false,
        };
        assert_eq!(box_.checked(), Some(false));
        assert_eq!(box_.set_checked(true), Some(()));
        assert_eq!(box_.checked(), Some(true));
        assert_eq!(button("b").checked(), None);
    }

    #[test]
    fn inherit_state_keeps_scroll_and_check_marks_by_id() {
        let previous = vec![
            UiWidget::Panel {
                id: "p".into(),
                title: None,
                anchor: None,
                children: vec![scroll("log", 2, 5)],
            },
            UiWidget::Checkbox {
                id: "stats".into(),
                label: RichLine::plain("Stats"),
                checked: true,
            },
        ];
        let mut rebuilt = vec![
            UiWidget::Panel {
                id: "p".into(),
                title: None,
                anchor: None,
                children: vec![scroll("log", 0, 9)],
            },
            UiWidget::Checkbox {
                id: "stats".into(),
                label: RichLine::plain("Stats"),
                checked: false,
            },
        ];
        for widget in &mut rebuilt {
            widget.inherit_state(&previous);
        }
        match &rebuilt[0] {
            UiWidget::Panel { children, .. } => match &children[0] {
                UiWidget::Scroll { offset, .. } => assert_eq!(*offset, 2),
                other => panic!("unexpected child: {other:?}"),
            },
            other => panic!("unexpected node: {other:?}"),
        }
        assert_eq!(rebuilt[1].checked(), Some(true));
    }

    #[test]
    fn tree_round_trips_as_tagged_json() {
        let tree = UiWidget::Panel {
            id: "p".into(),
            title: Some(RichLine::plain("Title")),
            anchor: Some(Anchor::TopRight),
            children: vec![button("b")],
        };
        let json = serde_json::to_string(&tree).expect("tree serializes");
        assert!(json.contains("\"kind\":\"panel\""));
        assert!(json.contains("\"anchor\":\"top_right\""));
        let back: UiWidget = serde_json::from_str(&json).expect("tree parses");
        assert_eq!(back, tree);
    }
}
