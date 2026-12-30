mod app;
#[cfg(not(target_arch = "wasm32"))]
mod updater;

use gpui_kit::{AppContext as _, TaskExt as _, WindowOptions, application, open_window};

pub fn run() {
    application().run(|cx| {
        gpui_kit::init(cx);
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| app::ChatApp::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
