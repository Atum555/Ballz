use std::ops::AddAssign;

use crate::physics::velocity::Velocity;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub(super) x: f32,
    pub(super) y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Position {
        Position { x, y }
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn y(&self) -> f32 {
        self.y
    }
}

impl AddAssign<Velocity> for Position {
    fn add_assign(&mut self, v: Velocity) {
        self.x += v.x;
        self.y += v.y;
    }
}
