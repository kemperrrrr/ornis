//! The `ORNIS_REQUIRE_GPU` contract shared by every GPU-gated test and bench.
//!
//! The variable is a *skip switch*, not a boolean parser: GPU gates skip when
//! no adapter exists unless the variable requires the GPU. A value requires it
//! when it is present, non-empty and not exactly `"0"`:
//!
//! | value | GPU required |
//! |---|---|
//! | unset | no |
//! | `""` | no |
//! | `"0"` | no |
//! | `"1"`, `"true"`, `"yes"` | yes |
//!
//! The comparison is exact: no trimming and no case folding, so `"false"`,
//! `"no"` and `" 0 "` also require the GPU. `0` (or unsetting the variable) is
//! the only way to keep the skip. A value that is not valid Unicode is treated
//! as unset: `std::env::var` cannot read it, so the GPU is not required. The CI
//! GPU shard exports `=1`, so a missing adapter surfaces as a failure instead
//! of a silently passing gate.

/// Whether `value` (the raw `ORNIS_REQUIRE_GPU` contents) requires the GPU.
///
/// `None` is the unset variable. See the [module docs](self) for the exact
/// contract.
#[must_use]
pub fn gpu_required_from(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.is_empty() && value != "0")
}

/// Whether this process requires GPU tests to run: [`gpu_required_from`] of
/// the `ORNIS_REQUIRE_GPU` environment variable.
///
/// Native-only because the wasm32 build of this crate is `no_std`; wasm
/// targets read the variable through [`gpu_required_from`] instead.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn gpu_required() -> bool {
    gpu_required_from(std::env::var("ORNIS_REQUIRE_GPU").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unset_empty_and_zero_keep_the_skip() {
        for value in [None, Some(""), Some("0")] {
            assert!(!gpu_required_from(value), "{value:?}");
        }
    }

    #[test]
    fn every_other_value_requires_the_gpu() {
        for value in [
            Some("1"),
            Some("true"),
            Some("TRUE"),
            Some("yes"),
            Some("false"),
            Some("no"),
            Some("2"),
            Some(" 0 "),
        ] {
            assert!(gpu_required_from(value), "{value:?}");
        }
    }
}
