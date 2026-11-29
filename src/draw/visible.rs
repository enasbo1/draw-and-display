use macroquad::color::Color;
#[derive(Clone, Copy)]
pub struct Visible{
    pub color: Color,
    pub width: f32,
}

impl Visible {
    pub fn new(color: Color, width: f32) -> Visible {
        Self { color, width }
    }
}