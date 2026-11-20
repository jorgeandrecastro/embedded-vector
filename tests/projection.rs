//! Projection, rejection, and reflection operations.
use embedded_vector::{Vec2, Vec3, Vec4, VecError};

#[test]
fn projection_on_axes_and_oblique_vectors() {
    let v = Vec3::new(3.0, 4.0, 5.0);
    assert_eq!(v.project_onto(&Vec3::X), Ok(Vec3::new(3.0, 0.0, 0.0)));

    let diagonal = Vec2::new(1.0, 1.0);
    let projection = Vec2::new(2.0, 0.0).project_onto(&diagonal).unwrap();
    assert!(projection.is_approx_eq(&Vec2::new(1.0, 1.0), 1e-6));
}

#[test]
fn projection_handles_extreme_scales() {
    let huge = Vec2::new(f32::MAX, f32::MAX);
    assert_eq!(huge.project_onto(&Vec2::new(1.0, 1.0)), Ok(huge));

    let tiny = Vec2::new(1e-30, 2e-30);
    let projection = tiny.project_onto(&Vec2::new(1e-30, 0.0)).unwrap();
    assert!(projection.is_approx_eq(&Vec2::new(1e-30, 0.0), 1e-35));
}

#[test]
fn projection_errors_for_zero_or_non_finite_inputs() {
    assert_eq!(Vec3::ONE.project_onto(&Vec3::ZERO), Err(VecError::ZeroNorm));
    assert_eq!(
        Vec3::ONE.project_onto(&Vec3::new(f32::NAN, 1.0, 0.0)),
        Err(VecError::NonFiniteValue)
    );
    assert_eq!(
        Vec3::new(f32::INFINITY, 0.0, 0.0).project_onto(&Vec3::X),
        Err(VecError::NonFiniteValue)
    );
}

#[test]
fn rejection_and_reflection() {
    let v = Vec3::new(3.0, 4.0, 5.0);
    assert_eq!(v.reject_from(&Vec3::X), Ok(Vec3::new(0.0, 4.0, 5.0)));
    assert_eq!(
        Vec2::new(1.0, -1.0).reflect(&Vec2::Y),
        Ok(Vec2::new(1.0, 1.0))
    );
}

#[test]
fn rejection_and_reflection_report_overflow() {
    let value = Vec4::new(f32::MAX, f32::MAX, 0.0, 0.0);
    assert_eq!(
        value.reject_from(&Vec4::new(-1.0, 0.5, 0.0, 0.0)),
        Err(VecError::NonFiniteValue)
    );
    assert_eq!(
        value.reflect(&Vec4::new(-1.0, 0.5, 0.0, 0.0)),
        Err(VecError::NonFiniteValue)
    );
}
