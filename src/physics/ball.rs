use std::f32::consts::PI;

use crate::math::vec2::Vec2;
use crate::physics::forces::air_drag;

const REST_SPEED: f32 = 0.001;
const SPHERE_DRAG_COEFFICIENT: f32 = 0.47;

#[derive(Debug)]
pub struct Ball {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub weight: f32,
    pub restitution_coefficient: f32,
}

impl Ball {
    pub fn new(
        position: Vec2,
        velocity: Vec2,
        radius: f32,
        weight: f32,
        restitution_coefficient: f32,
    ) -> Self {
        Self {
            position,
            velocity,
            radius,
            weight,
            restitution_coefficient,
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

    pub fn bounce(&mut self, normal: Vec2, depth: f32) {
        let speed_into = -self.velocity.dot(normal);

        if speed_into > REST_SPEED {
            self.velocity += (1. + self.restitution_coefficient) * normal * speed_into;
        } else if speed_into >= -REST_SPEED {
            self.velocity += normal * speed_into;
            self.position += normal * depth;
        }
    }

    pub fn color(&self) -> u32 {
        let red = 0xffu8;
        let green = 0xffu8 - ((self.velocity.x + 3.) / 6. * (0xff as f32)) as u8;
        let blue = 0xffu8 - ((self.velocity.y + 3.) / 6. * (0xff as f32)) as u8;
        let color = u32::from_be_bytes([0, red, green, blue]);
        color
    }
}
