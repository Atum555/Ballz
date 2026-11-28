mod physics;
mod world;

use gpui::{App, AppContext, Bounds, Size, WindowBounds, px};
use gpui_platform::application;

use world::World;

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(
            None,
            Size {
                width: px(500.),
                height: px(500.),
            },
            cx,
        );
        cx.open_window(
            gpui::WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| World::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
