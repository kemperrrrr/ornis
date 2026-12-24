//! One tick of input, in the serializable form the demo journal stores.

use ornis_core::InputState;
use serde::{Deserialize, Serialize};

use crate::Fnv1a64;

/// Input the fixed plan saw on one tick.
///
/// This is the wire/journal face of [`InputState`]: the same fields the
/// platform adapters write, captured after the frame's input events were
/// drained and applied again with [`InputState::apply_snapshot`] on replay.
/// Keys and mouse buttons are raw platform-neutral codes, exactly as
/// `InputState` stores them; no named-key mapping happens here.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InputBundle {
    /// Held key codes.
    pub keys: Vec<u32>,
    /// Held mouse-button codes.
    pub mouse_buttons: Vec<u8>,
    /// Absolute pointer position.
    pub pointer_position: [f32; 2],
    /// Pointer movement accumulated since the previous tick.
    pub pointer_delta: [f32; 2],
    /// Wheel movement accumulated since the previous tick.
    pub wheel_delta: f32,
}

impl InputBundle {
    /// Captures the current [`InputState`].
    pub fn capture(input: &InputState) -> Self {
        Self {
            keys: input.pressed_keys(),
            mouse_buttons: input.pressed_mouse_buttons(),
            pointer_position: input.pointer_position(),
            pointer_delta: input.pointer_delta(),
            wheel_delta: input.wheel_delta(),
        }
    }

    /// Applies the bundle wholesale to `input` (held keys/buttons replaced,
    /// deltas set exactly).
    pub fn apply(&self, input: &mut InputState) {
        input.apply_snapshot(
            &self.keys,
            &self.mouse_buttons,
            self.pointer_position,
            self.pointer_delta,
            self.wheel_delta,
        );
    }

    /// Checks that every floating-point input field is finite (neither `NaN`
    /// nor `±inf`).
    pub(crate) fn validate_finite(&self) -> Result<(), &'static str> {
        let floats = [
            self.pointer_position[0],
            self.pointer_position[1],
            self.pointer_delta[0],
            self.pointer_delta[1],
            self.wheel_delta,
        ];
        if floats.into_iter().all(f32::is_finite) {
            Ok(())
        } else {
            Err("finite f32 in input bundle")
        }
    }

    /// Feeds the bundle into a digest exactly as it would be applied:
    /// keys/buttons sorted and deduplicated, `-0.0` folded to `+0.0`, a
    /// non-finite wheel delta as `0.0` (what
    /// [`InputState::apply_snapshot`] sanitizes it to).
    pub fn hash_into(&self, hasher: &mut Fnv1a64) {
        let mut keys = self.keys.clone();
        keys.sort_unstable();
        keys.dedup();
        hasher.write_len(keys.len());
        for key in keys {
            hasher.write_u32(key);
        }
        let mut buttons = self.mouse_buttons.clone();
        buttons.sort_unstable();
        buttons.dedup();
        hasher.write_len(buttons.len());
        for button in buttons {
            hasher.write_u8(button);
        }
        for value in self
            .pointer_position
            .iter()
            .chain(self.pointer_delta.iter())
        {
            hasher.write_f32(*value);
        }
        hasher.write_f32(if self.wheel_delta.is_finite() {
            self.wheel_delta
        } else {
            0.0
        });
    }
}
