use bevy::math::Vec2;

use crate::constants::*;

#[derive(Clone, Copy)]
pub struct BasketSeg {
    pub a: Vec2,
    pub b: Vec2,
    pub normal: Vec2,
}

pub fn basket_segments() -> [BasketSeg; 3] {
    let cx = 0.0;
    let by = -WINDOW_HEIGHT / 2.0 + 80.0;

    let base_l = Vec2::new(cx - BASKET_WIDTH / 2.0, by);
    let base_r = Vec2::new(cx + BASKET_WIDTH / 2.0, by);
    let l_top = Vec2::new(
        cx - BASKET_WIDTH / 2.0 - WALL_LENGTH * WALL_ANGLE.sin(),
        by + WALL_LENGTH * WALL_ANGLE.cos(),
    );
    let r_top = Vec2::new(
        cx + BASKET_WIDTH / 2.0 + WALL_LENGTH * WALL_ANGLE.sin(),
        by + WALL_LENGTH * WALL_ANGLE.cos(),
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
            normal: Vec2::new(WALL_ANGLE.cos(), WALL_ANGLE.sin()),
        },
        BasketSeg {
            a: base_r,
            b: r_top,
            normal: Vec2::new(-WALL_ANGLE.cos(), WALL_ANGLE.sin()),
        },
    ]
}
