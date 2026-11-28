use std::ops::Mul;

#[derive(Debug, Clone, Copy)]
pub struct Velocity {
    pub(super) x: f32,
    pub(super) y: f32,
}

impl Velocity {
    pub fn new(x: f32, y: f32) -> Velocity {
        Velocity { x, y }
    }
}

impl Velocity {
    pub fn flip_x(&mut self) {
        self.x = -self.x
    }

    pub fn flip_y(&mut self) {
        self.y = -self.y
    }
}

impl Mul<f32> for Velocity {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Velocity {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}
