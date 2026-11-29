use std::ops::{Div, DivAssign, Mul, MulAssign};
use macroquad::prelude::Vec2;

pub trait ToNormDir{
    fn to_norm_dir(&self) -> NormDir;
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormDir{
    pub(crate) direction: f32,
    pub(crate) norm: f32,
}
impl NormDir {
    pub fn new(direction: f32) -> Self{
        Self{direction, norm: 1.0}
    }
    pub fn dir_vec(self: &NormDir) -> (f32, f32) {
        self.direction.sin_cos()
    }

    pub fn to_vec(self: &NormDir) -> Vec2 {
        let (x,y) = self.direction.sin_cos();
        Vec2{x: x*self.norm, y: y*self.norm}
    }
}

impl ToNormDir for Vec2 {
    fn to_norm_dir(&self) -> NormDir {
        NormDir {
            direction: self.y.atan2(self.x),
            norm: self.length(),
        }
    }
}
impl Mul<f32> for NormDir {
    type Output = NormDir;
    fn mul(self, rhs: f32) -> Self::Output {
        NormDir{direction: self.direction + rhs, norm: self.norm}
    }
}
impl MulAssign<f32> for NormDir {
    fn mul_assign(&mut self, rhs: f32) {
        self.direction += rhs;
    }
}

impl Div<f32> for NormDir {
    type Output = NormDir;
    fn div(self, rhs: f32) -> Self::Output {
        NormDir{direction: self.direction - rhs, norm: self.norm}
    }
}
impl DivAssign<f32> for NormDir {
    fn div_assign(&mut self, rhs: f32) {
        self.direction -= rhs;
    }
}