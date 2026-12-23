mod catalog;
mod picture;
mod updates;
mod viewer;

use std::path::PathBuf;

use gpui_kit::*;
use viewer::Viewer;

fn main() {
    let initial = std::env::args_os().nth(1).map(PathBuf::from);
    application()
        .with_assets(assets::Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            init(cx);
            let bounds = Bounds::centered(None, size(px(1040.), px(720.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(640.), px(400.))),
                ..Default::default()
            };
            let opening = open_window(options, cx, move |window, cx| {
                window.set_window_title("图片查看器");
                cx.new(|cx| Viewer::new(initial, window, cx))
            });
            cx.spawn(async move |cx| match opening.await {
                Ok(_) => cx.update(|cx| cx.activate(true)),
                Err(error) => {
                    eprintln!("无法打开图片查看器窗口：{error:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
