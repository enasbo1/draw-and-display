pub mod visible;
pub mod point;
pub mod line;
pub mod binary_point;
mod direction_point;

pub use binary_point::BinaryPoint;
pub use direction_point::{DirectionArrow, DirectionPoint};
pub use line::Line;
pub use point::Point;
pub use visible::Visible;
use crate::utility::Transform;

pub trait Draw{
    fn draw(&self);
}

pub trait Displayable : Draw + Copy + Clone {
    type P;
    fn apply_transform<T: Transform<Self::P>>(&self, transform: T) -> Self;
}