use std::f32::consts::PI;

use crate::math::vec2::Vec2;
use crate::physics::forces::air_drag;

const SPHERE_DRAG_COEFFICIENT: f32 = 0.47;

#[derive(Debug)]
pub struct Ball {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub weight: f32,
}

impl Ball {
    pub fn new(position: Vec2, velocity: Vec2, radius: f32, weight: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
            weight,
        }
    }

    pub fn area(&self) -> f32 {
        self.radius * self.radius * PI
    }

    pub fn integrate(&mut self, incoming_force: Vec2, dt: f32) {
        let net_force = incoming_force
            + air_drag(
                self.velocity,
                Vec2::default(),
                SPHERE_DRAG_COEFFICIENT,
                self.area(),
            );

        let acceleration = net_force / self.weight;

        self.position += self.velocity * dt + acceleration * (dt * dt / 2.);
        self.velocity += acceleration * dt;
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
