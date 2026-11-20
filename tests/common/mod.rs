//! Utilities shared by the test files.

/// Approximate equality for `f32` values (absolute difference).
pub fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}
