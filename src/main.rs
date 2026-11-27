use gpui::{
    App, AppContext, Bounds, ParentElement, Render, Size, Styled, WindowBounds, div, px, rgb, white,
};
use gpui_platform::application;

struct HelloWord;

impl Render for HelloWord {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::prelude::Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        div()
            .bg(rgb(0x101010))
            .child(div().size(px(30.)).bg(white()).rounded_full())
    }
}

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
            |_, cx| cx.new(|_| HelloWord {}),
        )
        .unwrap();
        cx.activate(true);
    });
}
