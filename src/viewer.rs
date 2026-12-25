use std::{path::PathBuf, time::Duration};

use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::component::{
    ActiveTheme, Disableable, IconName, Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::{
    catalog::{Catalog, absolute_path, file_name},
    i18n::{LanguagePreference, app_name, tr},
    picture::{Picture, decode},
    settings::{Appearance, save_language},
    shell,
    updates::{self, CURRENT_VERSION, CheckResult},
};

mod browsing;
mod icons;
mod preview;
mod toolbar;

const MAX_ZOOM: u16 = 800;

#[derive(Default)]
enum DisplayState {
    #[default]
    Empty,
    Loading,
    Ready(Picture),
    Error(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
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
    zoom_slider: Entity<SliderState>,
    file_size: Option<u64>,
    filmstrip: bool,
    slideshow: Option<Task<()>>,
    #[cfg(windows)]
    recognizing: bool,
    request: u64,
    choosing_path: bool,
    checking_update: bool,
    settings_error: Option<String>,
    /// Feedback over the preview leaves the file details visible.
    status: Option<String>,
    /// A rotation is on screen that has not been written back to the file.
    modified: bool,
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
        let zoom_slider = cx.new(|_| {
            SliderState::new()
                .min(1.)
                .max(f32::from(MAX_ZOOM))
                .step(1.)
                .default_value(100.)
        });
        cx.subscribe(&zoom_slider, |viewer, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(value) = event {
                viewer.set_zoom(Zoom::Percent(value.end().round() as u16), cx);
            }
        })
        .detach();
        let mut viewer = Self {
            focus,
            catalog: Catalog::default(),
            path: None,
            display: DisplayState::Empty,
            zoom: Zoom::Fit,
            zoom_slider,
            file_size: None,
            filmstrip: false,
            slideshow: None,
            #[cfg(windows)]
            recognizing: false,
            request: 0,
            choosing_path: false,
            checking_update: false,
            settings_error: None,
            status: None,
            modified: false,
            _appearance_observer: appearance_observer,
        };
        if let Some(path) = initial {
            viewer.load(path, true, cx);
        }
        viewer
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.slideshow = None;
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
                            .child(format!("{} · v{CURRENT_VERSION} · DvShu", app_name())))
                        .child(div().flex().gap_2()
                            .child(Button::new("settings-updates").small()
                                .label(if checking { tr("检查中…", "檢查中…", "Checking…") } else { tr("检查更新", "檢查更新", "Check for updates") }).disabled(checking)
                                .on_click(move |_, window, cx| {
                                    let _ = update_view.update(cx, |state, cx| state.check_for_updates(window, cx));
                                    window.refresh();
                                }))
                            .child(Button::new("project-home").small().label(tr("项目主页", "專案首頁", "Project home"))
                                .on_click(|_, _, cx| cx.open_url("https://github.com/DvShu/image-viewer")))
                            .child(Button::new("project-license").small()
                                .icon(IconName::ExternalLink)
                                .label(tr("MIT 许可证", "MIT 授權條款", "MIT License"))
                                .on_click(|_, _, cx| cx.open_url("https://github.com/DvShu/image-viewer/blob/main/LICENSE"))))),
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
        self.slideshow = None;
        self.choosing_path = true;
        self.status = None;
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
                        viewer.status = Some(format!(
                            "{}: {error}",
                            tr(
                                "无法打开文件选择器",
                                "無法開啟檔案選擇器",
                                "Could not open the file picker"
                            )
                        ))
                    }
                    Err(error) => {
                        viewer.status = Some(format!(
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
        if rebuild_catalog {
            self.slideshow = None;
        }
        self.file_size = None;
        self.request = self.request.wrapping_add(1);
        let request = self.request;
        self.path = Some(path.clone());
        self.zoom = Zoom::Fit;
        self.modified = false;
        self.status = None;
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
            let bytes = path.metadata().ok().map(|info| info.len());
            (path, catalog, result, bytes)
        });
        cx.spawn(async move |this, cx| {
            let (path, catalog, decoded, bytes) = job.await;
            let _ = this.update(cx, |viewer, cx| {
                if request != viewer.request {
                    return;
                }
                viewer.path = Some(path);
                viewer.file_size = bytes;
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
        self.slideshow = None;
        if let Some(path) = self.catalog.step(by) {
            self.load(path, false, cx);
        }
    }

    fn set_zoom(&mut self, zoom: Zoom, cx: &mut Context<Self>) {
        if matches!(self.display, DisplayState::Ready(_)) {
            self.slideshow = None;
            self.zoom = zoom;
            cx.notify();
        }
    }

    fn nudge_zoom(&mut self, by: i32, cx: &mut Context<Self>) {
        let current = self.zoom_slider.read(cx).value().end() as i32;
        let percent = (current + by).clamp(1, i32::from(MAX_ZOOM)) as u16;
        self.set_zoom(Zoom::Percent(percent), cx);
    }

    /// Show the result of a title-bar action.
    fn report(&mut self, result: shell::ShellResult, done: &'static str, cx: &mut Context<Self>) {
        self.status = match result {
            Ok(()) if done.is_empty() => None,
            Ok(()) => Some(done.into()),
            Err(shell::ShellError::Cancelled) => None,
            Err(shell::ShellError::Unsupported) => Some(
                tr(
                    "当前系统不支持该操作",
                    "目前系統不支援該操作",
                    "This system does not support that action",
                )
                .into(),
            ),
            Err(shell::ShellError::Failed(message)) => Some(message),
        };
        cx.notify();
    }

    fn edit(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.report(
            shell::edit_with(hwnd, &path),
            tr(
                "已在外部编辑器中打开",
                "已在外部編輯器中開啟",
                "Opened in the external editor",
            ),
            cx,
        );
    }

    fn rotate_cw(&mut self, cx: &mut Context<Self>) {
        self.slideshow = None;
        let rotated = match &self.display {
            DisplayState::Ready(picture) => picture.rotate_cw(),
            _ => return,
        };
        let previous = std::mem::replace(&mut self.display, DisplayState::Ready(rotated));
        if let DisplayState::Ready(old) = previous {
            cx.drop_image(old.image, None);
        }
        self.modified = true;
        self.status = Some(
            tr(
                "已旋转 90°，尚未保存",
                "已旋轉 90°，尚未儲存",
                "Rotated 90° — not saved yet",
            )
            .into(),
        );
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if !self.modified {
            return;
        }
        let (Some(path), DisplayState::Ready(picture)) = (&self.path, &self.display) else {
            return;
        };
        let path = path.clone();
        self.status = match picture.save(&path) {
            Ok(()) => {
                self.modified = false;
                self.file_size = path.metadata().ok().map(|info| info.len());
                cx.remove_asset::<crate::picture::Thumbnail>(&path);
                Some(tr("已保存", "已儲存", "Saved").into())
            }
            Err(error) => Some(format!(
                "{}: {error}",
                tr("无法保存图片", "無法儲存圖片", "Could not save the image")
            )),
        };
        cx.notify();
    }

    fn revert(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.load(path, false, cx);
    }

    fn copy_file(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem {
            entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
                smallvec::SmallVec::from_vec(vec![path]),
            ))],
        });
        self.status = Some(
            tr(
                "已复制文件，可粘贴到聊天或文件夹",
                "已複製檔案，可貼上到聊天或資料夾",
                "File copied — paste it into a chat or folder",
            )
            .into(),
        );
        cx.notify();
    }

    fn copy_path(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(crate::catalog::display_path(
            &path,
        )));
        self.status = Some(tr("已复制文件路径", "已複製檔案路徑", "File path copied").into());
        cx.notify();
    }

    fn share(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.report(
            shell::share(hwnd, &path),
            tr("已打开系统分享", "已開啟系統分享", "System share opened"),
            cx,
        );
    }

    fn open_with(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.report(
            shell::open_with(hwnd, &path),
            tr(
                "已用所选应用打开",
                "已用所選應用程式開啟",
                "Opened with the chosen app",
            ),
            cx,
        );
    }

    fn reveal(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.report(
            shell::reveal(hwnd, &path),
            tr(
                "已在文件夹中显示",
                "已在資料夾中顯示",
                "Revealed in its folder",
            ),
            cx,
        );
    }

    fn confirm_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.slideshow = None;
        let name = file_name(&path);
        let viewer = cx.weak_entity();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let viewer = viewer.clone();
            dialog
                .confirm()
                .title(tr("删除图片", "刪除圖片", "Delete image"))
                .description(format!(
                    "{} {}？",
                    tr(
                        "确定要把这张图片移到回收站吗：",
                        "確定要把這張圖片移到資源回收筒嗎：",
                        "Move this image to the Recycle Bin:"
                    ),
                    name
                ))
                .ok_text(tr("删除", "刪除", "Delete"))
                .ok_variant(ButtonVariant::Danger)
                .cancel_text(tr("取消", "取消", "Cancel"))
                .on_ok(move |_, window, cx| {
                    let hwnd = shell::window_hwnd(window);
                    let _ = viewer.update(cx, |viewer, cx| viewer.delete_current(hwnd, cx));
                    true
                })
        });
    }

    fn delete_current(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        match shell::delete(hwnd, &path) {
            Ok(()) => {
                self.status = Some(tr("已删除", "已刪除", "Deleted").into());
                // Stand on the neighbour that slides into the deleted slot.
                match self.catalog.remove_current() {
                    Some(path) => self.load(path, false, cx),
                    None => {
                        self.request = self.request.wrapping_add(1);
                        self.path = None;
                        self.modified = false;
                        self.status = Some(tr("已删除", "已刪除", "Deleted").into());
                        self.display = DisplayState::Empty;
                        cx.notify();
                    }
                }
            }
            Err(shell::ShellError::Cancelled) => {}
            Err(error) => self.report(Err(error), "", cx),
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.key == "o" && (key.modifiers.control || key.modifiers.platform) && !key.modifiers.alt
        {
            self.choose_file(cx);
        } else if key.key == "s" && (key.modifiers.control || key.modifiers.platform) {
            self.save(cx);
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
                "escape" if self.slideshow.is_some() => self.toggle_slideshow(cx),
                "escape" if window.is_fullscreen() => window.toggle_fullscreen(),
                _ => return,
            }
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    fn preview(&self, scale: f32, cx: &mut Context<Self>) -> AnyElement {
        let panel = div().size_full().flex().items_center().justify_center();
        let dark = cx.theme().is_dark();
        match &self.display {
            DisplayState::Ready(picture) => {
                let width = px(picture.width as f32 * scale);
                let height = px(picture.height as f32 * scale);
                div()
                    .id(("zoom-preview", self.request as usize))
                    .size_full()
                    .overflow_scroll()
                    .child(
                        panel.min_w(width).min_h(height).child(
                            preview::image(picture.image.clone(), ObjectFit::Fill, dark)
                                .w(width)
                                .h(height)
                                .flex_shrink_0(),
                        ),
                    )
                    .into_any_element()
            }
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
                        )
                        .child(
                            div().mt_3().child(
                                Button::new("open-file")
                                    .outline()
                                    .icon(IconName::FolderOpen)
                                    .label(tr("打开图片", "開啟圖片", "Open image"))
                                    .on_click(cx.listener(|this, _, _, cx| this.choose_file(cx))),
                            ),
                        ),
                )
                .into_any_element(),
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let filmstrip = self.filmstrip && self.catalog.position().is_some();
        let scale = self.image_scale(window, filmstrip);
        let percent = (scale * 100.).round().max(1.) as u16;
        if self.zoom_slider.read(cx).value().end() != f32::from(percent) {
            self.zoom_slider.update(cx, |slider, cx| {
                slider.set_value(f32::from(percent), window, cx)
            });
        }

        v_flex()
            .id("viewer")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.load(path.clone(), true, cx);
                }
            }))
            .size_full()
            .bg(toolbar::surface(cx))
            .text_color(cx.theme().foreground)
            .child(self.title_bar(width, window.is_fullscreen(), cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .bg(if cx.theme().is_dark() {
                        rgb(0x161616)
                    } else {
                        rgb(0xf1f1f1)
                    })
                    .child(self.preview(scale / window.scale_factor(), cx))
                    .children(self.navigation(cx))
                    .when_some(self.status.clone(), |panel, message| {
                        panel.child(
                            h_flex()
                                .absolute()
                                .bottom(px(12.))
                                .w_full()
                                .justify_center()
                                .child(
                                    h_flex()
                                        .max_w(relative(0.9))
                                        .px_3()
                                        .py_1()
                                        .gap_2()
                                        .bg(toolbar::surface(cx))
                                        .border_1()
                                        .border_color(cx.theme().border)
                                        .rounded_lg()
                                        .shadow_sm()
                                        .text_sm()
                                        .child(div().min_w_0().truncate().child(message))
                                        .child(
                                            Button::new("dismiss-status")
                                                .xsmall()
                                                .ghost()
                                                .icon(IconName::Close)
                                                .tooltip(tr("关闭", "關閉", "Close"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.status = None;
                                                    cx.notify();
                                                })),
                                        ),
                                ),
                        )
                    }),
            )
            .when(filmstrip, |this| {
                this.child(self.filmstrip_view(width, window, cx))
            })
            .child(self.bottom_bar(width, percent, window, cx))
    }
}
