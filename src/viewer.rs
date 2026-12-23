use std::path::PathBuf;

use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

use crate::{
    catalog::{Catalog, absolute_path, file_name},
    picture::{Picture, decode},
    updates::{self, CURRENT_VERSION, CheckResult},
};

#[derive(Default)]
enum DisplayState {
    #[default]
    Empty,
    Loading,
    Ready(Picture),
    Error(String),
}

#[derive(Clone, Copy)]
enum Zoom {
    Fit,
    Percent(u16),
}

pub(crate) struct Viewer {
    focus: FocusHandle,
    catalog: Catalog,
    path: Option<PathBuf>,
    display: DisplayState,
    zoom: Zoom,
    request: u64,
    choosing_path: bool,
    checking_update: bool,
    dialog_error: Option<String>,
}

impl Viewer {
    pub(crate) fn new(
        initial: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut viewer = Self {
            focus,
            catalog: Catalog::default(),
            path: None,
            display: DisplayState::Empty,
            zoom: Zoom::Fit,
            request: 0,
            choosing_path: false,
            checking_update: false,
            dialog_error: None,
        };
        if let Some(path) = initial {
            viewer.load(path, true, cx);
        }
        viewer
    }

    fn check_for_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.checking_update {
            return;
        }
        self.checking_update = true;
        cx.notify();

        let check = cx.background_spawn(async { updates::check() });
        cx.spawn_in(window, async move |this, cx| {
            let result = check.await;
            let _ = this.update_in(cx, |viewer, window, cx| {
                viewer.checking_update = false;
                cx.notify();

                let (message, update) = match result {
                    CheckResult::Available(update) => {
                        (format!("发现新版本 {}", update.tag), Some(update))
                    }
                    CheckResult::UpToDate => ("当前已是最新版本。".to_owned(), None),
                    CheckResult::NoRelease => ("GitHub 上没有可见的正式发布。".to_owned(), None),
                    CheckResult::Unavailable => (
                        "最新发布没有可用的 Windows x64 正式版下载。".to_owned(),
                        None,
                    ),
                    CheckResult::RateLimited => {
                        ("已达到 GitHub 查询频率上限，请稍后重试。".to_owned(), None)
                    }
                    CheckResult::Failed => {
                        ("无法检查更新，请检查网络连接或稍后重试。".to_owned(), None)
                    }
                };
                window.open_dialog(cx, move |dialog, _, cx| {
                    let mut content = div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(Label::new(message.clone()))
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("当前版本：v{CURRENT_VERSION}")),
                        );
                    if let Some(update) = &update {
                        content = content.child(
                            div()
                                .id("release-notes")
                                .max_h(px(220.))
                                .overflow_y_scroll()
                                .border_1()
                                .border_color(cx.theme().border)
                                .rounded_md()
                                .p_3()
                                .text_sm()
                                .child(
                                    update
                                        .notes
                                        .clone()
                                        .unwrap_or_else(|| "此版本没有更新说明。".into()),
                                ),
                        );
                        let url = update.download_url();
                        content = content.child(
                            div().flex().justify_end().child(
                                Button::new("download-update")
                                    .primary()
                                    .label(update.download_label())
                                    .on_click(move |_, _, cx| cx.open_url(&url)),
                            ),
                        );
                    }
                    dialog.title("检查更新").w(px(480.)).child(content)
                });
            });
        })
        .detach();
    }

    fn choose_file(&mut self, cx: &mut Context<Self>) {
        if self.choosing_path {
            return;
        }
        self.choosing_path = true;
        self.dialog_error = None;
        cx.notify();
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("打开图片".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = prompt.await;
            let _ = this.update(cx, |viewer, cx| {
                viewer.choosing_path = false;
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            viewer.load(path, true, cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => {
                        viewer.dialog_error = Some(format!("无法打开文件选择器：{error}"))
                    }
                    Err(error) => {
                        viewer.dialog_error = Some(format!("未收到文件选择结果：{error}"))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn load(&mut self, path: PathBuf, rebuild_catalog: bool, cx: &mut Context<Self>) {
        self.request = self.request.wrapping_add(1);
        let request = self.request;
        self.path = Some(path.clone());
        self.zoom = Zoom::Fit;
        self.dialog_error = None;
        let previous = std::mem::replace(&mut self.display, DisplayState::Loading);
        if let DisplayState::Ready(picture) = previous {
            cx.drop_image(picture.image, None);
        }
        if rebuild_catalog {
            self.catalog = Catalog::default();
        }
        cx.notify();

        let job = cx.background_spawn(async move {
            let path = if rebuild_catalog {
                absolute_path(path)
            } else {
                path
            };
            let catalog = rebuild_catalog.then(|| Catalog::around(path.clone()));
            let result = decode(&path);
            (path, catalog, result)
        });
        cx.spawn(async move |this, cx| {
            let (path, catalog, decoded) = job.await;
            let _ = this.update(cx, |viewer, cx| {
                if request != viewer.request {
                    return;
                }
                viewer.path = Some(path);
                if let Some(catalog) = catalog {
                    viewer.catalog = catalog;
                }
                viewer.display = match decoded {
                    Ok(image) => DisplayState::Ready(image),
                    Err(error) => DisplayState::Error(format!("无法读取图片：{error}")),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(path) = self.catalog.step(by) {
            self.load(path, false, cx);
        }
    }

    fn set_zoom(&mut self, zoom: Zoom, cx: &mut Context<Self>) {
        if matches!(self.display, DisplayState::Ready(_)) {
            self.zoom = zoom;
            cx.notify();
        }
    }

    fn nudge_zoom(&mut self, by: i32, cx: &mut Context<Self>) {
        let current = match self.zoom {
            Zoom::Fit => 100,
            Zoom::Percent(value) => i32::from(value),
        };
        self.set_zoom(Zoom::Percent((current + by).clamp(25, 400) as u16), cx);
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.key == "o" && (key.modifiers.control || key.modifiers.platform) && !key.modifiers.alt
        {
            self.choose_file(cx);
        } else if key.modifiers.control || key.modifiers.platform || key.modifiers.alt {
            return;
        } else {
            match key.key.as_str() {
                "left" => self.step(-1, cx),
                "right" => self.step(1, cx),
                "-" => self.nudge_zoom(-25, cx),
                "=" | "+" => self.nudge_zoom(25, cx),
                "0" => self.set_zoom(Zoom::Fit, cx),
                "1" => self.set_zoom(Zoom::Percent(100), cx),
                "f11" if !event.is_held => window.toggle_fullscreen(),
                _ => return,
            }
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    fn preview(&self, cx: &Context<Self>) -> AnyElement {
        let panel = div().size_full().flex().items_center().justify_center();
        match &self.display {
            DisplayState::Ready(picture) => match self.zoom {
                Zoom::Fit => panel
                    .p_4()
                    .child(
                        img(picture.image.clone())
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    )
                    .into_any_element(),
                Zoom::Percent(percent) => {
                    let scale = f32::from(percent) / 100.;
                    let width = px(picture.width as f32 * scale);
                    let height = px(picture.height as f32 * scale);
                    div()
                        .id(("zoom-preview", self.request as usize))
                        .size_full()
                        .overflow_scroll()
                        .child(
                            div()
                                .size_full()
                                .min_w(width)
                                .min_h(height)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    img(picture.image.clone())
                                        .w(width)
                                        .h(height)
                                        .flex_shrink_0(),
                                ),
                        )
                        .into_any_element()
                }
            },
            DisplayState::Loading => panel.child(Label::new("正在加载图片…")).into_any_element(),
            DisplayState::Error(message) => panel
                .p_6()
                .child(
                    div()
                        .max_w(px(580.))
                        .text_color(cx.theme().danger)
                        .child(message.clone()),
                )
                .into_any_element(),
            DisplayState::Empty => panel
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("打开或拖入一张图片"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("PNG · JPG · WEBP · GIF · BMP · TIFF · ICO"),
                        ),
                )
                .into_any_element(),
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = matches!(self.display, DisplayState::Ready(_));
        let name = self
            .path
            .as_deref()
            .map(file_name)
            .unwrap_or_else(|| "未打开图片".into());
        let position = self
            .catalog
            .position()
            .map_or_else(|| "—".into(), |(index, len)| format!("{index} / {len}"));
        let details = match (&self.display, self.zoom) {
            (DisplayState::Ready(picture), zoom) => {
                let zoom = match zoom {
                    Zoom::Fit => "适应窗口".into(),
                    Zoom::Percent(percent) => format!("{percent}%"),
                };
                format!("{} × {} px   ·   {zoom}", picture.width, picture.height)
            }
            _ => String::new(),
        };

        div()
            .id("viewer")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.load(path.clone(), true, cx);
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .h(px(52.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("open")
                            .small()
                            .primary()
                            .label("打开图片")
                            .disabled(self.choosing_path)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_file(cx))),
                    )
                    .child(
                        Button::new("prev")
                            .small()
                            .label("上一张")
                            .disabled(!self.catalog.can_step(-1))
                            .on_click(cx.listener(|this, _, _, cx| this.step(-1, cx))),
                    )
                    .child(
                        Button::new("next")
                            .small()
                            .label("下一张")
                            .disabled(!self.catalog.can_step(1))
                            .on_click(cx.listener(|this, _, _, cx| this.step(1, cx))),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("zoom-out")
                            .small()
                            .label("−")
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, _, cx| this.nudge_zoom(-25, cx))),
                    )
                    .child(
                        Button::new("zoom-in")
                            .small()
                            .label("+")
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, _, cx| this.nudge_zoom(25, cx))),
                    )
                    .child(
                        Button::new("actual")
                            .small()
                            .label("100%")
                            .disabled(!ready)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.set_zoom(Zoom::Percent(100), cx)),
                            ),
                    )
                    .child(
                        Button::new("fit")
                            .small()
                            .label("适应窗口")
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(Zoom::Fit, cx))),
                    )
                    .child(
                        Button::new("fullscreen")
                            .small()
                            .label("全屏")
                            .on_click(|_, window, _| window.toggle_fullscreen()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .bg(cx.theme().muted)
                    .child(self.preview(cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .h(px(36.))
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(self.dialog_error.clone().unwrap_or(name)),
                    )
                    .child(details)
                    .child(position)
                    .child(
                        Button::new("check-updates")
                            .small()
                            .label(if self.checking_update {
                                "检查中…"
                            } else {
                                "检查更新"
                            })
                            .disabled(self.checking_update)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.check_for_updates(window, cx)
                            })),
                    ),
            )
    }
}
