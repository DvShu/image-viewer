use std::path::PathBuf;

use gpui_kit::component::{
    ActiveTheme, Disableable, Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::{
    catalog::{Catalog, absolute_path, file_name},
    i18n::{LanguagePreference, app_name, tr},
    picture::{Picture, decode},
    settings::{Appearance, save_language},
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
    settings_error: Option<String>,
    dialog_error: Option<String>,
    _appearance_observer: Subscription,
}

impl Viewer {
    pub(crate) fn new(
        initial: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let appearance = *cx.global::<Appearance>();
        appearance.apply(window, cx);
        let appearance_observer = window.observe_window_appearance(|window, cx| {
            let mode = *cx.global::<Appearance>();
            if mode == Appearance::System {
                mode.apply(window, cx);
            }
        });
        let mut viewer = Self {
            focus,
            catalog: Catalog::default(),
            path: None,
            display: DisplayState::Empty,
            zoom: Zoom::Fit,
            request: 0,
            choosing_path: false,
            checking_update: false,
            settings_error: None,
            dialog_error: None,
            _appearance_observer: appearance_observer,
        };
        if let Some(path) = initial {
            viewer.load(path, true, cx);
        }
        viewer
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let viewer = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let mode = *cx.global::<Appearance>();
            let entity = viewer.upgrade();
            let state = entity.as_ref().map(|entity| entity.read(cx));
            let checking = state.is_some_and(|state| state.checking_update);
            let error = state.and_then(|state| state.settings_error.clone());
            let update_view = viewer.clone();
            let association = div().flex().flex_col().gap_2()
                .child(Label::new(tr("文件关联", "檔案關聯", "File associations")))
                .child(div().text_sm().text_color(cx.theme().muted_foreground).child(if cfg!(windows) {
                    tr("安装版会注册到图片的「打开方式」。要设为默认，请在 Windows 中按文件类型选择 Image Viewer。", "安裝版會加入圖片的「開啟方式」。若要設為預設，請在 Windows 中依檔案類型選擇 Image Viewer。", "The installer adds Image Viewer to Open with. Choose it as the default for each file type in Windows Settings.")
                } else {
                    tr("请在系统的文件管理器中选择默认打开应用。", "請在系統的檔案管理員中選擇預設開啟程式。", "Choose the default app in your system file manager.")
                }))
                .when(cfg!(windows), |section| section.child(
                    div().child(Button::new("default-apps").small().label(tr("打开 Windows 默认应用设置", "開啟 Windows 預設應用程式設定", "Open Windows default apps"))
                        .on_click(|_, _, cx| cx.open_url("ms-settings:defaultapps"))),
                ));

            dialog.title(tr("设置", "設定", "Settings")).w(px(540.)).child(
                div().flex().flex_col().gap_4()
                    .child(div().flex().flex_col().gap_2()
                        .child(Label::new(tr("外观", "外觀", "Appearance")))
                        .child(div().flex().gap_2().children(Appearance::options().map(|(option, id, label)| {
                            let viewer = viewer.clone();
                            Button::new(id).small().label(label).selected(mode == option)
                                .on_click(move |_, window, cx| {
                                    let _ = viewer.update(cx, |state, cx| {
                                        state.settings_error = option.save().err().map(|error| format!("{}: {error}", tr("无法保存外观偏好", "無法儲存外觀偏好", "Could not save appearance preference")));
                                        cx.set_global(option);
                                        option.apply(window, cx);
                                        cx.notify();
                                    });
                                })
                        })))
                    )
                    .child(div().flex().flex_col().gap_2()
                        .child(Label::new(tr("界面语言", "介面語言", "Display language")))
                        .child(div().flex().gap_2().children(LanguagePreference::options().map(|(option, id, label)| {
                            let viewer = viewer.clone();
                            Button::new(id).small().label(label).selected(LanguagePreference::current() == option)
                                .on_click(move |_, window, cx| {
                                    let _ = viewer.update(cx, |state, cx| {
                                        option.apply();
                                        state.settings_error = save_language(option).err().map(|error| format!("{}: {error}", tr("无法保存语言偏好", "無法儲存語言偏好", "Could not save language preference")));
                                        window.set_window_title(app_name());
                                        window.refresh();
                                        cx.notify();
                                    });
                                })
                        }))))
                    .when_some(error, |content, error| content.child(div().text_sm().text_color(cx.theme().danger).child(error)))
                    .child(association)
                    .child(div().flex().flex_col().gap_2()
                        .child(Label::new(tr("关于", "關於", "About")))
                        .child(div().text_sm().text_color(cx.theme().muted_foreground)
                            .child(format!("{} · v{CURRENT_VERSION}", app_name())))
                        .child(div().flex().gap_2()
                            .child(Button::new("settings-updates").small()
                                .label(if checking { tr("检查中…", "檢查中…", "Checking…") } else { tr("检查更新", "檢查更新", "Check for updates") }).disabled(checking)
                                .on_click(move |_, window, cx| {
                                    let _ = update_view.update(cx, |state, cx| state.check_for_updates(window, cx));
                                    window.refresh();
                                }))
                            .child(Button::new("project-home").small().label(tr("项目主页", "專案首頁", "Project home"))
                                .on_click(|_, _, cx| cx.open_url("https://github.com/DvShu/image-viewer"))))),
            )
        });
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
                        (format!("{} {}", tr("发现新版本", "發現新版本", "New version available:"), update.tag), Some(update))
                    }
                    CheckResult::UpToDate => (tr("当前已是最新版本。", "目前已是最新版本。", "You’re up to date.").to_owned(), None),
                    CheckResult::NoRelease => (tr("GitHub 上没有可见的正式发布。", "GitHub 上沒有可見的正式版本。", "No stable releases are available on GitHub.").to_owned(), None),
                    CheckResult::Unavailable => (
                        tr("最新发布没有可用的 Windows x64 正式版下载。", "最新版本沒有可用的 Windows x64 正式版下載。", "The latest release has no Windows x64 download.").to_owned(),
                        None,
                    ),
                    CheckResult::RateLimited => {
                        (tr("已达到 GitHub 查询频率上限，请稍后重试。", "已達 GitHub 查詢頻率上限，請稍後重試。", "GitHub’s request limit was reached. Try again later.").to_owned(), None)
                    }
                    CheckResult::Failed => {
                        (tr("无法检查更新，请检查网络连接或稍后重试。", "無法檢查更新，請確認網路連線或稍後重試。", "Could not check for updates. Check your connection or try again later.").to_owned(), None)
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
                                .child(format!("{} v{CURRENT_VERSION}", tr("当前版本：", "目前版本：", "Current version:"))),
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
                                        .unwrap_or_else(|| tr("此版本没有更新说明。", "此版本沒有更新說明。", "No release notes are available.").into()),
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
                    dialog.title(tr("检查更新", "檢查更新", "Check for updates")).w(px(480.)).child(content)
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
            prompt: Some(tr("打开图片", "開啟圖片", "Open image").into()),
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
                        viewer.dialog_error = Some(format!(
                            "{}: {error}",
                            tr(
                                "无法打开文件选择器",
                                "無法開啟檔案選擇器",
                                "Could not open the file picker"
                            )
                        ))
                    }
                    Err(error) => {
                        viewer.dialog_error = Some(format!(
                            "{}: {error}",
                            tr(
                                "未收到文件选择结果",
                                "未收到檔案選擇結果",
                                "Could not get the selected file"
                            )
                        ))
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
                    Err(error) => DisplayState::Error(format!(
                        "{}: {error}",
                        tr("无法读取图片", "無法讀取圖片", "Could not read image")
                    )),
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
        let checkerboard = || {
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .children((0..16).map(|row| {
                    div().flex_1().flex().children((0..16).map(move |column| {
                        let color = if (row + column) % 2 == 0 {
                            rgb(0xF0F0F0)
                        } else {
                            rgb(0xC8C8C8)
                        };
                        div().flex_1().bg(color)
                    }))
                }))
        };
        match &self.display {
            DisplayState::Ready(picture) => match self.zoom {
                Zoom::Fit => panel
                    .p_4()
                    .child(
                        div().relative().size_full().child(checkerboard()).child(
                            img(picture.image.clone())
                                .absolute()
                                .inset_0()
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        ),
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
                                    div()
                                        .relative()
                                        .w(width)
                                        .h(height)
                                        .flex_shrink_0()
                                        .child(checkerboard())
                                        .child(
                                            img(picture.image.clone())
                                                .absolute()
                                                .inset_0()
                                                .w(width)
                                                .h(height)
                                                .flex_shrink_0(),
                                        ),
                                ),
                        )
                        .into_any_element()
                }
            },
            DisplayState::Loading => panel
                .child(Label::new(tr(
                    "正在加载图片…",
                    "正在載入圖片…",
                    "Loading image…",
                )))
                .into_any_element(),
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
                        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(tr(
                            "打开或拖入一张图片",
                            "開啟或拖入一張圖片",
                            "Open or drop an image",
                        )))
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
            .unwrap_or_else(|| tr("未打开图片", "尚未開啟圖片", "No image open").into());
        let position = self
            .catalog
            .position()
            .map_or_else(|| "—".into(), |(index, len)| format!("{index} / {len}"));
        let details = match (&self.display, self.zoom) {
            (DisplayState::Ready(picture), zoom) => {
                let zoom = match zoom {
                    Zoom::Fit => tr("适应窗口", "符合視窗", "Fit to window").into(),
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
                            .label(tr("打开图片", "開啟圖片", "Open image"))
                            .disabled(self.choosing_path)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_file(cx))),
                    )
                    .child(
                        Button::new("prev")
                            .small()
                            .label(tr("上一张", "上一張", "Previous"))
                            .disabled(!self.catalog.can_step(-1))
                            .on_click(cx.listener(|this, _, _, cx| this.step(-1, cx))),
                    )
                    .child(
                        Button::new("next")
                            .small()
                            .label(tr("下一张", "下一張", "Next"))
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
                            .label(tr("适应窗口", "符合視窗", "Fit to window"))
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(Zoom::Fit, cx))),
                    )
                    .child(
                        Button::new("fullscreen")
                            .small()
                            .label(tr("全屏", "全螢幕", "Fullscreen"))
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
                        Button::new("settings")
                            .small()
                            .label(tr("设置", "設定", "Settings"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_settings(window, cx)),
                            ),
                    ),
            )
    }
}
