use macroquad::math::Vec2;
use macroquad::prelude::draw_rectangle;
use crate::draw::{Draw, Visible, Displayable};
use crate::utility::{Transform};

#[derive(Clone, Copy)]
pub struct Point(pub Visible, pub Vec2);
impl Draw for Point{
    fn draw(&self){
        draw_rectangle(self.1.x-(self.0.width), self.1.y-(self.0.width),
                       self.0.width * 2., self.0.width * 2. ,
                       self.0.color)
    }
}

impl Displayable for Point {
    type P = Vec2;

    // Apply a transform to the BinaryPoint, transforming its position and scaling its width. 
    // /!\ : use the ScaleRotate::scale method of the transform to scale the width, not the transform method.
    fn apply_transform<T: Transform<Self::P>>(&self, transform: T) -> Self {
        let mut ret : Self = Self(self.0, transform.transform(self.1));
        ret.0.width = transform.scale(ret.0.width).max(3.);

        ret
    }
}