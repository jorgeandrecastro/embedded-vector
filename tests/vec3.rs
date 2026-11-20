//! Methods specific to `Vec3`.
mod common;
use common::close;
use embedded_vector::{Vec2, Vec3, Vec4};

#[test]
fn cross_basis() {
    assert_eq!(Vec3::X.cross(&Vec3::Y), Vec3::Z);
    assert_eq!(Vec3::Y.cross(&Vec3::Z), Vec3::X);
    assert_eq!(Vec3::Z.cross(&Vec3::X), Vec3::Y);
}

#[test]
fn cross_properties() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    let c = a.cross(&b);
    assert!(c.is_approx_eq(&-b.cross(&a), 1e-6)); // antisymmetric
    assert!(a.dot(&c).abs() < 1e-5); //              perpendicular to a
    assert!(b.dot(&c).abs() < 1e-5); //              perpendicular to b
}

#[test]
fn triple_product() {
    assert!(close(Vec3::X.triple(&Vec3::Y, &Vec3::Z), 1.0, 1e-6));
    assert!(close(Vec3::Y.triple(&Vec3::X, &Vec3::Z), -1.0, 1e-6));
}

#[test]
fn extend_truncate() {
    let v = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(v.truncate(), Vec2::new(1.0, 2.0));
    assert_eq!(Vec2::new(1.0, 2.0).extend(3.0), v);
    assert_eq!(v.extend(1.0), Vec4::new(1.0, 2.0, 3.0, 1.0));
}
