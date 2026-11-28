use std::time::Instant;

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};

use crate::physics::{objects::ball::Ball, position::Position, velocity::Velocity};

pub struct World {
    ball: Ball,
    last_tick: Instant,
}

impl World {
    pub fn new() -> World {
        World {
            ball: Ball::new(Position::new(30., 40.), Velocity::new(126., 166.), 25.),
            last_tick: Instant::now(),
        }
    }
}

impl Render for World {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let dt = (now - self.last_tick).as_secs_f32().min(0.05);
        self.last_tick = now;

        let viewport_size = window.viewport_size();
        let viewport_width = f32::from(viewport_size.width);
        let viewport_height = f32::from(viewport_size.height);

        self.ball.step(dt, viewport_width, viewport_height);
        window.request_animation_frame();

        div().size_full().relative().bg(rgb(0x101010)).child(
            div()
                .absolute()
                .top(px(self.ball.position().y() - self.ball.radius()))
                .left(px(self.ball.position().x() - self.ball.radius()))
                .size(px(self.ball.radius() * 2.))
                .rounded_full()
                .bg(rgb(0xf38ba8)),
        )
    }
}
