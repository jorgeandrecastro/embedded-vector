//! Methods specific to `Vec2`.
mod common;
use common::close;
use embedded_vector::Vec2;

#[test]
fn cross_and_perp() {
    assert!(close(Vec2::X.cross(&Vec2::Y), 1.0, 1e-6));
    assert!(close(Vec2::Y.cross(&Vec2::X), -1.0, 1e-6));
    assert_eq!(Vec2::X.perp(), Vec2::Y);
    let v = Vec2::new(2.0, 3.0);
    assert!(close(v.dot(&v.perp()), 0.0, 1e-6));
}
