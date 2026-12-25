// Do not allocate a console when the Windows release is launched from Explorer.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod catalog;
mod i18n;
mod picture;
mod settings;
mod shell;
mod updates;
mod viewer;

use std::path::PathBuf;

use gpui_kit::component::TitleBar;
use gpui_kit::*;
use i18n::tr;
use viewer::Viewer;

fn main() {
    settings::load_language().apply();
    let initial = std::env::args_os().nth(1).map(PathBuf::from);
    application()
        .with_assets(assets::Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            init(cx);
            cx.set_global(settings::Appearance::load());
            let bounds = Bounds::centered(None, size(px(1040.), px(720.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(640.), px(400.))),
                ..TitleBar::window_options()
            };
            let opening = open_window(options, cx, move |window, cx| {
                window.set_window_title(i18n::app_name());
                cx.new(|cx| Viewer::new(initial, window, cx))
            });
            cx.spawn(async move |cx| match opening.await {
                Ok(_) => cx.update(|cx| cx.activate(true)),
                Err(error) => {
                    eprintln!(
                        "{}: {error:#}",
                        tr(
                            "无法打开图片查看器窗口",
                            "無法開啟圖片檢視器視窗",
                            "Could not open Image Viewer"
                        )
                    );
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
