use crate::math::vec2::Vec2;
use crate::physics::ball::Ball;
use crate::physics::bounds::Bounds;

#[derive(Debug)]
pub struct World {
    bounds: Bounds,
    gravity: Vec2,
    balls: Vec<Ball>,
}

impl World {
    pub fn new() -> Self {
        Self {
            bounds: Bounds::new(Vec2::new(0., 0.), Vec2::new(0., 0.)),
            gravity: Vec2::new(0., 10.),
            balls: vec![
                Ball::new(Vec2::new(1., 1.), Vec2::new(5., -3.), 0.3, 1., 0.87),
                Ball::new(Vec2::new(2., 1.), Vec2::new(-5., 0.), 0.2, 0.8, 0.9),
            ],
        }
    }

    pub fn balls(&self) -> &[Ball] {
        &self.balls
    }

    pub fn step(&mut self, dt: f32) {
        for ball in &mut self.balls {
            ball.integrate(self.gravity, dt);
            self.bounds.resolve(ball);
        }
    }

    pub fn set_bounds(&mut self, width: f32, height: f32) {
        self.bounds = Bounds::new(Vec2::new(0., 0.), Vec2::new(width, height));
    }
}
