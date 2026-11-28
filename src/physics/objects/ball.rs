use crate::physics::{position::Position, velocity::Velocity};

#[derive(Debug)]
pub struct Ball {
    position: Position,
    velocity: Velocity,
    radius: f32,
}

impl Ball {
    pub fn new(position: Position, velocity: Velocity, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn step(&mut self, dt: f32, width_limit: f32, height_limit: f32) {
        self.position += self.velocity * dt;

        if self.position.x + self.radius >= width_limit {
            self.position.x = width_limit - self.radius;
            self.velocity.flip_x();
        }

        if self.position.x - self.radius < 0. {
            self.position.x = self.radius;
            self.velocity.flip_x();
        }

        if self.position.y + self.radius >= height_limit {
            self.position.y = height_limit - self.radius;
            self.velocity.flip_y();
        }

        if self.position.y - self.radius < 0. {
            self.position.y = self.radius;
            self.velocity.flip_y();
        }
    }
}
