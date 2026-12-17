mod features;
mod shared;
mod root;

use gpui::*;
use root::Root;

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Root::new())).detach_and_log_err(cx);
        cx.activate(true);
    });
}