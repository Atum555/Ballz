mod math;
mod physics;
mod world_view;

use gpui::{App, AppContext, Bounds, Size, TitlebarOptions, WindowBounds, px};
use gpui_platform::application;

use crate::world_view::WorldView;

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
                titlebar: Some(TitlebarOptions {
                    title: Some("Ballz  🚀🏐".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| WorldView::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
