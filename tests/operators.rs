//! Overloaded operators and traits.
use embedded_vector::{Vec2, Vec3};

#[test]
fn arithmetic() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
    assert_eq!(b - a, Vec3::new(3.0, 3.0, 3.0));
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(2.0 * a, a * 2.0);
    assert_eq!(b / 2.0, Vec3::new(2.0, 2.5, 3.0));
    assert_eq!(-a, Vec3::new(-1.0, -2.0, -3.0));
}

#[test]
fn assign_ops() {
    let mut v = Vec3::ONE;
    v += Vec3::new(1.0, 2.0, 3.0); // (2, 3, 4)
    v -= Vec3::Z; //                  (2, 3, 3)
    v *= 2.0; //                      (4, 6, 6)
    v /= 4.0; //                      (1, 1.5, 1.5)
    assert_eq!(v, Vec3::new(1.0, 1.5, 1.5));
}

#[test]
fn sum() {
    let s: Vec2 = [Vec2::X, Vec2::Y, Vec2::ONE].into_iter().sum();
    assert_eq!(s, Vec2::new(2.0, 2.0));
}
