use macroquad::math::Vec2;
use macroquad::prelude::draw_line;
use crate::draw::{Draw, Visible, Displayable};
use crate::utility::{Transform};

#[derive(Clone, Copy)]
pub struct Line(pub Visible, pub Vec2, pub Vec2);
impl Draw for Line{
    fn draw(&self){
        draw_line(self.1.x, self.1.y,
                  self.2.x, self.2.y,
                  self.0.width, self.0.color)
    }
}

impl Displayable for Line {
    type P = Vec2;

    // Apply a transform to the BinaryPoint, transforming its position and scaling its width. 
    // /!\ : use the ScaleRotate::scale method of the transform to scale the width, not the transform method.
    fn apply_transform<T: Transform<Self::P>>(&self, transform: T) -> Self {
        let pos1 : Vec2 = transform.transform(self.1);
        let pos2 : Vec2 = transform.transform(self.2);
        let mut ret: Self = Self(self.0, pos1, pos2);


        ret.0.width = transform.scale(ret.0.width).max(1.);

        ret
    }
}