pub mod draw;
pub mod manager;
pub mod utility;
pub mod norm_dir;
pub mod util_macro;

use crate::draw::{BinaryPoint, DirectionArrow, DirectionPoint, Draw, Line, Point, Visible};
use crate::utility::ScaleRotate;
use macroquad::prelude::*;
use crate::manager::DisplayManager;
use crate::norm_dir::NormDir;

#[macroquad::main("Rendu 2D")]
async fn main() {
    Affine2::verify_identity();

    const POINT1: Point = Point(Visible{color: RED, width: 4.}, Vec2{x:200., y:100.});

    let mut arrow_d: DirectionArrow = DirectionArrow(
       Visible{color: YELLOW, width: 4.}, Vec2{x:150., y:250.},
       NormDir{direction:0., norm:50.}
    );
    const POS1:Vec2 = Vec2{x:200., y:200.};
    const POS2:Vec2 = Vec2{x:100., y:200.};
    const CENTER:Affine2 =  Affine2 {
        matrix2: Mat2::IDENTITY,
        translation: Vec2::new(400., 400.),
    };

    let mut point2: BinaryPoint = BinaryPoint(Visible{color: RED, width: 4.}, POS2, false);
    const LINE : Line = Line(Visible{color: BLACK, width: 4.}, POINT1.1, POS2);

    let mut point_drawer : DisplayManager<Point, Affine2> = DisplayManager::new(CENTER);

    point_drawer.add_shape(POINT1);

    for i in 0..10{
        point_drawer.add_shape(Point(
            Visible{color: BLUE, width: 4.},
            Vec2{x:0., y:i as f32 * 15.},
        ));
    }

    let mut ime = 0;

    loop {
        clear_background(GRAY);
        LINE.draw();


        point2.draw();
        point_drawer.apply_transform();
        point_drawer.display_shape();
        point_drawer.transform = CENTER * Affine2::from_scale(Vec2{x:1.+ (ime as f32) * 0.001f32, y:0.999f32.powi(ime)})* Affine2::from_angle((ime as f32) * 0.01f32);
        arrow_d.draw();

        ime += 1;

        let dir_point = DirectionPoint::from(&arrow_d);
        dir_point.draw();

        arrow_d.2 *= 0.01f32;


        point2.2 = true;
        point2.1 = POS1;
        point2.draw();
        point2.2 = false;
        point2.1 = POS2;


        next_frame().await
    }
}
