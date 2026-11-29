use crate::math::vec2::Vec2;

#[derive(Debug)]
pub struct Ball {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
}

impl Ball {
    pub fn new(position: Vec2, velocity: Vec2, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
        }
    }

    pub fn integrate(&mut self, acceleration: Vec2, dt: f32) {
        self.velocity += acceleration * dt;
        self.position += self.velocity * dt;
    }

    pub fn position(&self) -> Vec2 {
        self.position
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn set_x(&mut self, x: f32) {
        self.position.x = x;
    }

    pub fn set_y(&mut self, y: f32) {
        self.position.y = y;
    }

    pub fn bounce(&mut self, direction: Vec2) {
        let n = self.velocity.dot(direction);
        self.velocity -= direction * n * 2.;
    }
}
