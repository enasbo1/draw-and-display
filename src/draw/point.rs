use macroquad::math::Vec2;
use macroquad::prelude::draw_rectangle;
use crate::draw::Draw;
use crate::draw::visible::Visible;
#[derive(Clone, Copy)]
pub struct Point(pub Visible, pub Vec2);
impl Draw for Point{
    fn draw(&self){
        draw_rectangle(self.1.x-(self.0.width), self.1.y-(self.0.width),
                       self.0.width * 2., self.0.width * 2. ,
                       self.0.color)
    }
}