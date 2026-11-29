use macroquad::logging::warn;
use macroquad::math::Vec2;
use macroquad::prelude::{draw_circle, draw_circle_lines};
use crate::draw::{Draw, Visible};
#[derive(Clone, Copy)]
pub struct BinaryPoint(pub Visible, pub Vec2, pub bool);
impl Draw for BinaryPoint {
    fn draw(&self){
        let  _width:f32;
        if self.0.width<3.{
            warn!("BinaryPoint draw called with width of {}, min 4.0", self.0.width);
            _width =3.;
        }else{
            _width=self.0.width;
        }
        if self.2 {
            draw_circle(self.1.x, self.1.y, _width -2., self.0.color);
        }
        draw_circle_lines(self.1.x, self.1.y, _width, 2.0, self.0.color);
    }
}