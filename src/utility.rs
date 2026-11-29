use macroquad::math::{Affine2, Vec2};
use crate::norm_dir::{NormDir, ToNormDir};
use crate::transform_targets;

pub trait Transform<T> : Clone + Copy{
    fn transform(&self, value:T)->T;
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
