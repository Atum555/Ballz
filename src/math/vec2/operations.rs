use crate::math::vec2::Vec2;

mod add;
mod mul;
mod sub;

impl Vec2 {
    pub fn dot(self, rhs: Vec2) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }
}
