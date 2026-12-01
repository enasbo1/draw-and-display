use macroquad::math::{Affine2, Vec2};
#[cfg(test)]
use proptest::prelude::*;
use crate::norm_dir::{NormDir, ToNormDir};
use crate::transform_targets;

pub trait ScaleRotate :  Clone + Copy + Default{
    fn scale(&self, value:f32)->f32 {
        value
    }
    fn rotate(&self, value:f32)->f32 {
        value
    }

    fn verify_identity() {
        #[cfg(test)]
        {
            let s = Self::default();
            println!("Verifying identity");
            proptest!(|(v in proptest::num::f32::ANY)| {
                prop_assert!(
                    approx_eq(s.scale(v), v, 1e-6, 1e-6),
                    "scale({v}) = {}", s.scale(v)
                );
                prop_assert!(
                    approx_eq(s.rotate(v), v, 1e-6, 1e-6),
                    "rotate({v}) = {}", s.rotate(v)
                );
            });
        }
    }
}

pub trait Transform<T> : ScaleRotate{
    fn transform(&self, value:T)->T;
}

impl ScaleRotate for Affine2 {
    fn scale(&self, value:f32)->f32 {
        let s = self.transform_vector2(Vec2::new(value, 0.0));
        s.x.abs() * s.y.abs()
    }

    fn rotate(&self, value:f32)->f32 {
        self.transform_vector2(Vec2::from_angle(value)).angle_between(Vec2::new(1., 0.0))
    }
}

impl Transform<Vec2> for Affine2{
    fn transform(&self, value: Vec2) -> Vec2 {
        self.transform_point2(value)
    }
}
impl Transform<NormDir> for Affine2{
    #[allow(deprecated)]
    fn transform(&self, value: NormDir) -> NormDir {
        self.transform_vector2(value.to_vec()).to_norm_dir()
    }
}
transform_targets!(Affine2, TransformTargetEnum{
    Vec2(Vec2),
    NormDir(NormDir),
});

#[cfg(test)]
fn approx_eq(a: f32, b: f32, abs_tol: f32, rel_tol: f32) -> bool {
    if a.is_nan() && b.is_nan() { return true; }  // NAN "égal" à NAN pour ce test
    if a == b { return true; }                    // couvre les infinis égaux
    (a - b).abs() <= abs_tol.max(rel_tol * a.abs().max(b.abs()))
}