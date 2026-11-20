//! Methods specific to `Vec4` (homogeneous coordinates).
use embedded_vector::{Vec3, Vec4, VecError};

#[test]
fn from_vec3_and_xyz() {
    let v4 = Vec4::from_vec3(Vec3::new(1.0, 2.0, 3.0), 1.0);
    assert_eq!(v4.w, 1.0);
    assert_eq!(v4.xyz(), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn perspective_divide() {
    let pt = Vec4::new(2.0, 4.0, 6.0, 2.0);
    assert_eq!(pt.perspective_divide(), Ok(Vec3::new(1.0, 2.0, 3.0)));
    let dir = Vec4::from_vec3(Vec3::X, 0.0);
    assert_eq!(dir.perspective_divide(), Err(VecError::DivisionByZero));
}
