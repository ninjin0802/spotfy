// spotfy の Mac 版。見えない WKWebView で Spotify Web Player を動かし、画面は gpui で描く
mod bridge;
mod page;
mod store;

use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    TaskExt as _, prelude::*, px, rgb, size,
};

struct Root;

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0x121212))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("spotfy".into()), ..Default::default() }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Root),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
