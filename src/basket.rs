use bevy::math::Vec2;

use crate::constants::GameConstants;

#[derive(Clone, Copy)]
pub struct BasketSeg {
    pub a: Vec2,
    pub b: Vec2,
    pub normal: Vec2,
}

pub fn basket_segments(constants: &GameConstants) -> [BasketSeg; 3] {
    let cx = 0.0;
    let by = -constants.window_height / 2.0 + 80.0;

    let base_l = Vec2::new(cx - constants.basket_width / 2.0, by);
    let base_r = Vec2::new(cx + constants.basket_width / 2.0, by);
    let l_top = Vec2::new(
        cx - constants.basket_width / 2.0 - constants.wall_length * constants.wall_angle.sin(),
        by + constants.wall_length * constants.wall_angle.cos(),
    );
    let r_top = Vec2::new(
        cx + constants.basket_width / 2.0 + constants.wall_length * constants.wall_angle.sin(),
        by + constants.wall_length * constants.wall_angle.cos(),
    );

    [
        BasketSeg {
            a: base_l,
            b: base_r,
            normal: Vec2::Y,
        },
        BasketSeg {
            a: base_l,
            b: l_top,
            normal: Vec2::new(constants.wall_angle.cos(), constants.wall_angle.sin()),
        },
        BasketSeg {
            a: base_r,
            b: r_top,
            normal: Vec2::new(-constants.wall_angle.cos(), constants.wall_angle.sin()),
        },
    ]
}
