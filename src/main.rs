#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod features;
mod root;
mod shared;

use gpui::*;
use root::Root;

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        shared::components::input::init(cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Maximized(Bounds::centered(
                None,
                size(px(1280.0), px(720.0)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Switch Presence Pro".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|cx| Root::new(cx)))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}
