//! Byte-delta helper shared by the large-world compatibility gates.
//!
//! Counts channels whose absolute difference exceeds a tolerance and
//! reports the maximum delta, so two gates can share one comparison
//! without duplicating the scan.

/// `(over, max_delta)` of `a` versus `b` at `tolerance`.
pub fn byte_deltas(a: &[u8], b: &[u8], tolerance: u8) -> (usize, u8) {
    let mut max_delta = 0u8;
    let mut over = 0usize;
    for (left, right) in a.iter().zip(b.iter()) {
        let delta = left.abs_diff(*right);
        max_delta = max_delta.max(delta);
        if delta > tolerance {
            over += 1;
        }
    }
    (over, max_delta)
}
