use macroquad::math::Vec2;
use macroquad::prelude::draw_line;
use crate::draw::Draw;
use crate::draw::visible::Visible;
#[derive(Clone, Copy)]
pub struct Line(pub Visible, pub Vec2, pub Vec2);
impl Draw for Line{
    fn draw(&self){
        draw_line(self.1.x, self.1.y,
                  self.2.x, self.2.y,
                  self.0.width, self.0.color)
    }
}