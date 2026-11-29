use crate::math::vec2::Vec2;
use crate::physics::ball::Ball;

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
        let depth = self.min.x - (ball.position.x - ball.radius);
        if depth > 0. {
            ball.bounce(Vec2::new(1., 0.), depth);
        }

        let depth = (ball.position.x + ball.radius) - self.max.x;
        if depth > 0. {
            ball.bounce(Vec2::new(-1., 0.), depth);
        }

        let depth = self.min.y - (ball.position.y - ball.radius);
        if depth > 0. {
            ball.bounce(Vec2::new(0., 1.), depth);
        }

        let depth = (ball.position.y + ball.radius) - self.max.y;
        if depth > 0. {
            ball.bounce(Vec2::new(0., -1.), depth);
        }
    }
}
