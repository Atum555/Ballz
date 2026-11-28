use std::time::Instant;

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb, white};

use crate::physics::world::World;

const FIXED_DT: f32 = 1. / 500.;

pub struct WorldView {
    world: World,
    last_tick: Instant,
    accumulator: f32,
}

impl WorldView {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            last_tick: Instant::now(),
            accumulator: 0.,
        }
    }

    fn advance(&mut self, frame_dt: f32) {
        self.accumulator += frame_dt;
        while self.accumulator >= FIXED_DT {
            self.world.step(FIXED_DT);
            self.accumulator -= FIXED_DT;
        }
    }
}

impl Render for WorldView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        self.world
            .set_bounds(f32::from(size.width) / 100., f32::from(size.height) / 100.);

        let now = Instant::now();
        let frame_dt = (now - self.last_tick).as_secs_f32().min(0.05);
        self.advance(frame_dt);
        self.last_tick = now;

        window.request_animation_frame();

        div()
            .size_full()
            .relative()
            .bg(rgb(0x101010))
            .children(self.world.balls().iter().map(|ball| {
                div()
                    .absolute()
                    .top(px((ball.position().y - ball.radius()) * 100.))
                    .left(px((ball.position().x - ball.radius()) * 100.))
                    .size(px(ball.radius() * 2. * 100.))
                    .rounded_full()
                    .bg(white())
            }))
    }
}
