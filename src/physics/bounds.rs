use crate::math::vec2::Vec2;
use crate::physics::objects::ball::Ball;

#[derive(Debug)]
pub struct Bounds {
    min: Vec2,
    max: Vec2,
}

impl Bounds {
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    pub fn resolve(&self, ball: &mut Ball) {
        if ball.position().x - ball.radius() < self.min.x {
            ball.set_x(self.min.x + ball.radius());
            ball.bounce(Vec2::new(1., 0.));
        }

        if ball.position().x + ball.radius() > self.max.x {
            ball.set_x(self.max.x - ball.radius());
            ball.bounce(Vec2::new(-1., 0.));
        }

        if ball.position().y - ball.radius() < self.min.y {
            ball.set_y(self.min.y + ball.radius());
            ball.bounce(Vec2::new(0., 1.));
        }

        if ball.position().y + ball.radius() > self.max.y {
            ball.set_y(self.max.y - ball.radius());
            ball.bounce(Vec2::new(0., -1.));
        }
    }
}
