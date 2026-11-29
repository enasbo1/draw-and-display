use macroquad::math::{vec2, Vec2};
use macroquad::prelude::{draw_line, draw_triangle};
use crate::draw::{Displayable, Draw, Visible};
use crate::norm_dir::{ NormDir};
use crate::utility::{Transform, TransformTargetEnum};



#[derive(Clone, Copy)]
pub struct DirectionPoint(pub Visible, pub Vec2, pub NormDir);
impl Draw for DirectionPoint {
    fn draw(&self){
        draw_arrow_head(&self.0, self.1, self.2.dir_vec())
    }
}

impl Displayable for DirectionPoint {
    type P = TransformTargetEnum;

    fn apply_transform<T: Transform<Self::P>>(&self, transform: T) -> Self {

        let pos : Vec2 = transform
            .transform(self.1.into())   // Vec2 -> enum (From)
            .try_into()      // enum -> Vec2 (TryFrom)
            .unwrap();
        let dir : NormDir = transform
            .transform(self.2.into())   // NormDir -> enum (From)
            .try_into()    // enum -> NormDir (TryFrom)
            .unwrap();

        Self(self.0, pos, dir)
    }
}
impl From<&DirectionArrow> for DirectionPoint {
    fn from(a: &DirectionArrow) -> Self {
        DirectionPoint(a.0, a.1, a.2)
    }
}

pub struct DirectionArrow(pub Visible, pub Vec2, pub NormDir); // (pointe, longueur de la ligne)

impl Draw for DirectionArrow {
    fn draw(&self) {
        let length = self.2.norm;

        let pos = self.1;
        let sin_cos = self.2.dir_vec();
        let (sin, cos) = sin_cos;
        let dir = vec2(cos, sin);

        // La ligne part de l'arrière et rejoint le sommet central de la flèche
        let end = pos + dir * length;
        draw_line(pos.x, pos.y, end.x, end.y, self.0.width, self.0.color);

        // La tête de flèche
        draw_arrow_head(&self.0, end, sin_cos);
    }
}

fn draw_arrow_head(visible: &Visible, pos: Vec2, sin_cos : (f32, f32)) {

    let (sin, cos) = sin_cos;
    let dir = vec2(cos, sin);   // direction
    let perp = vec2(-sin, cos); // perpendiculaire

    let tip = pos + dir * visible.width * 2.;
    let left = pos - dir * visible.width * 1. + perp * visible.width * 1.5;
    let right = pos - dir * visible.width * 1. - perp * visible.width * 1.5;

    // Le quadrilatère (tip, left, pos, right) est concave : on le remplit
    // avec deux triangles qui partagent l'arête tip -> pos.
    draw_triangle(tip, left, pos, visible.color);
    draw_triangle(tip, pos, right, visible.color);
}
