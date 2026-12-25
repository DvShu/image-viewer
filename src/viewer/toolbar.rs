use super::*;
use gpui_kit::{
    base::{Slider, SliderIndicator, SliderThumb, SliderTrack},
    component::{
        Icon, TitleBar,
        menu::{DropdownMenu, PopupMenuItem},
    },
};

pub(super) const TOP: f32 = 48.;
pub(super) const BOTTOM: f32 = 40.;

pub(super) fn surface(cx: &App) -> Hsla {
    rgb(if cx.theme().is_dark() {
        0x272727
    } else {
        0xf9f9f9
    })
    .into()
}

pub(super) fn accent(cx: &App) -> Hsla {
    rgb(if cx.theme().is_dark() {
        0xff93d2
    } else {
        0xb50068
    })
    .into()
}

fn separator(height: f32, cx: &App) -> Div {
    div()
        .w(px(1.))
        .h(px(height))
        .flex_shrink_0()
        .bg(cx.theme().foreground.opacity(0.09))
}

fn icon_button(id: &'static str, icon: impl Into<Icon>, label: &'static str, width: f32) -> Button {
    Button::new(id)
        .ghost()
        .with_size(px(28.))
        .w(px(width))
        .h(px(32.))
        .rounded(px(5.))
        .icon(icon.into())
        .tooltip(label)
}

// GPUI only keeps a third of the available width for the tail of a middle
// ellipsis. Reserve short extensions separately so even ".webp" stays intact.
fn title_parts(mut name: String, modified: bool) -> (String, Option<String>) {
    let extension = name
        .rfind('.')
        .filter(|&dot| dot > 0 && (2..=5).contains(&(name.len() - dot)))
        .map(|dot| name.split_off(dot));
    if modified {
        name.insert_str(0, "* ");
    }
    (name, extension)
}

impl Viewer {
    pub(super) fn title_bar(
        &self,
        width: f32,
        fullscreen: bool,
        cx: &mut Context<Self>,
    ) -> TitleBar {
        let ready = matches!(self.display, DisplayState::Ready(_));
        let viewer = cx.weak_entity();
        let name = self
            .path
            .as_deref()
            .map(file_name)
            .unwrap_or_else(|| app_name().into());
        let (stem, extension) = title_parts(name, self.modified);
        let compact = width < 800.;
        let button_width = if compact { 32. } else { 40. };
        let edit_button = Button::new("edit-image")
            .primary()
            .w(px(80.))
            .px(px(6.))
            .h(px(32.))
            .rounded(px(5.))
            .bg(accent(cx))
            .text_color(rgb(if cx.theme().is_dark() {
                0x191919
            } else {
                0xffffff
            }))
            .icon(if ready {
                icons::edit()
            } else {
                IconName::FolderOpen.into()
            })
            .label(if ready {
                tr("编辑", "編輯", "Edit")
            } else {
                tr("打开", "開啟", "Open")
            })
            .tooltip(if ready {
                tr(
                    "在外部编辑器中打开",
                    "在外部編輯器中開啟",
                    "Open in an external editor",
                )
            } else {
                tr("打开图片", "開啟圖片", "Open image")
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if ready {
                    this.edit(shell::window_hwnd(window), cx);
                } else {
                    this.choose_file(cx);
                }
            }));
        let rotate_button = icon_button(
            "rotate-image",
            icons::rotate(),
            tr("旋转 90°", "旋轉 90°", "Rotate 90°"),
            button_width,
        )
        .disabled(!ready)
        .on_click(cx.listener(|this, _, _, cx| this.rotate_cw(cx)));
        let delete_button = icon_button(
            "delete-image",
            icons::trash(),
            tr("删除", "刪除", "Delete"),
            button_width,
        )
        .disabled(!ready)
        .on_click(cx.listener(|this, _, window, cx| this.confirm_delete(window, cx)));
        let copy_button = icon_button(
            "copy-image",
            icons::copy(),
            tr(
                "复制文件到剪贴板",
                "複製檔案到剪貼簿",
                "Copy file to clipboard",
            ),
            button_width,
        )
        .disabled(!ready)
        .on_click(cx.listener(|this, _, _, cx| this.copy_file(cx)));
        let share_button = icon_button(
            "share-image",
            icons::share(),
            tr("分享", "分享", "Share"),
            button_width,
        )
        .disabled(!ready || !cfg!(windows))
        .on_click(cx.listener(|this, _, window, cx| this.share(shell::window_hwnd(window), cx)));
        let more_viewer = viewer.clone();
        let more_modified = self.modified;
        let more_button = icon_button(
            "more-actions",
            IconName::Ellipsis,
            tr("更多操作", "更多操作", "More actions"),
            button_width,
        )
        .dropdown_menu(move |menu, _, _| {
            let open_viewer = more_viewer.clone();
            let save_viewer = more_viewer.clone();
            let revert_viewer = more_viewer.clone();
            let path_viewer = more_viewer.clone();
            let reveal_viewer = more_viewer.clone();
            let fit_viewer = more_viewer.clone();
            let actual_viewer = more_viewer.clone();
            let settings_viewer = more_viewer.clone();
            menu.item(
                PopupMenuItem::new(tr("打开图片…", "開啟圖片…", "Open image…"))
                    .icon(IconName::FolderOpen)
                    .on_click(move |_, _, cx| {
                        let _ = open_viewer.update(cx, |viewer, cx| viewer.choose_file(cx));
                    }),
            )
            .separator()
            .item(
                PopupMenuItem::new(tr("保存", "儲存", "Save"))
                    .disabled(!more_modified)
                    .on_click(move |_, _, cx| {
                        let _ = save_viewer.update(cx, |viewer, cx| viewer.save(cx));
                    }),
            )
            .item(
                PopupMenuItem::new(tr("还原", "還原", "Revert"))
                    .icon(IconName::Undo2)
                    .disabled(!more_modified)
                    .on_click(move |_, _, cx| {
                        let _ = revert_viewer.update(cx, |viewer, cx| viewer.revert(cx));
                    }),
            )
            .separator()
            .item(
                PopupMenuItem::new(tr("复制文件路径", "複製檔案路徑", "Copy file path"))
                    .icon(IconName::Copy)
                    .disabled(!ready)
                    .on_click(move |_, _, cx| {
                        let _ = path_viewer.update(cx, |viewer, cx| viewer.copy_path(cx));
                    }),
            )
            .item(
                PopupMenuItem::new(tr("在文件夹中显示", "在資料夾中顯示", "Show in folder"))
                    .icon(IconName::FolderOpen)
                    .disabled(!ready)
                    .on_click(move |_, window, cx| {
                        let hwnd = shell::window_hwnd(window);
                        let _ = reveal_viewer.update(cx, |viewer, cx| viewer.reveal(hwnd, cx));
                    }),
            )
            .separator()
            .item(
                PopupMenuItem::new(tr("适应窗口", "符合視窗", "Fit to window"))
                    .icon(IconName::ResizeCorner)
                    .disabled(!ready)
                    .on_click(move |_, _, cx| {
                        let _ = fit_viewer.update(cx, |viewer, cx| viewer.set_zoom(Zoom::Fit, cx));
                    }),
            )
            .item(
                PopupMenuItem::new("100%")
                    .disabled(!ready)
                    .on_click(move |_, _, cx| {
                        let _ = actual_viewer
                            .update(cx, |viewer, cx| viewer.set_zoom(Zoom::Percent(100), cx));
                    }),
            )
            .item(
                PopupMenuItem::new(tr("全屏", "全螢幕", "Fullscreen"))
                    .icon(IconName::Maximize)
                    .on_click(|_, window, _| window.toggle_fullscreen()),
            )
            .separator()
            .item(
                PopupMenuItem::new(tr("设置", "設定", "Settings"))
                    .icon(IconName::Settings)
                    .on_click(move |_, window, cx| {
                        let _ = settings_viewer
                            .update(cx, |viewer, cx| viewer.open_settings(window, cx));
                    }),
            )
        });

        let open_viewer = viewer;
        let open_with = Button::new("open-with")
            .ghost()
            .h(px(32.))
            .w(px(108.))
            .rounded(px(5.))
            .label(tr("打开方式", "開啟方式", "Open with"))
            .dropdown_caret(true)
            .disabled(!ready)
            .tooltip(tr(
                "选择打开这张图片的应用",
                "選擇開啟這張圖片的應用程式",
                "Choose which app opens this image",
            ))
            .dropdown_menu(move |menu, _, _| {
                let chooser = open_viewer.clone();
                let editor = open_viewer.clone();
                menu.item(
                    PopupMenuItem::new(tr("选择其他应用…", "選擇其他應用…", "Choose another app…"))
                        .icon(IconName::ExternalLink)
                        .disabled(!ready)
                        .on_click(move |_, window, cx| {
                            let hwnd = shell::window_hwnd(window);
                            let _ = chooser.update(cx, |viewer, cx| viewer.open_with(hwnd, cx));
                        }),
                )
                .item(
                    PopupMenuItem::new(tr(
                        "在外部编辑器中打开",
                        "在外部編輯器中開啟",
                        "Open in an external editor",
                    ))
                    .icon(IconName::File)
                    .disabled(!ready)
                    .on_click(move |_, window, cx| {
                        let hwnd = shell::window_hwnd(window);
                        let _ = editor.update(cx, |viewer, cx| viewer.edit(hwnd, cx));
                    }),
                )
            });

        // Balance the action groups including the three 34 px system buttons.
        let inset = if cfg!(target_os = "macos") { 80. } else { 12. };
        let controls = if cfg!(target_os = "macos") || fullscreen {
            0.
        } else {
            102.
        };
        let side = if compact { 256. } else { 322. };
        // Intrinsic text width otherwise expands GPUI's non-shrinking drag area.
        let name_width = (width - 2. * (side + inset)).max(0.);
        TitleBar::new()
            .window_controls(!fullscreen)
            .w_full()
            .h(px(TOP))
            .pl(px(inset))
            .bg(surface(cx))
            .border_b_0()
            .child(
                h_flex()
                    // Exclude the buttons from Windows' non-client caption hit test.
                    .occlude()
                    .w(px(side))
                    .flex_shrink_0()
                    .gap(px(if compact { 2. } else { 6. }))
                    .child(edit_button)
                    .child(rotate_button)
                    .child(delete_button)
                    .child(separator(18., cx))
                    .child(copy_button)
                    .child(share_button)
                    .child(more_button),
            )
            .child(
                h_flex()
                    .w(px(name_width))
                    .max_w(px(name_width))
                    .min_w_0()
                    .justify_center()
                    .px_2()
                    .overflow_hidden()
                    .text_size(px(14.))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis_middle()
                            .text_right()
                            .child(stem),
                    )
                    .when_some(extension, |row, ext| {
                        row.child(div().flex_shrink_0().child(ext))
                    }),
            )
            .child(
                h_flex()
                    .w(px(side + inset - controls))
                    .flex_shrink_0()
                    .justify_end()
                    .pr(px(if compact { 5. } else { 16. }))
                    .child(div().occlude().child(open_with)),
            )
    }

    pub(super) fn bottom_bar(
        &self,
        width: f32,
        percent: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ready = matches!(self.display, DisplayState::Ready(_));
        let playing = self.slideshow.is_some();
        let narrow = width < 980.;
        let compact = width < 780.;
        let button_width = if narrow { 32. } else { 40. };
        let tool = |id, icon, label| icon_button(id, icon, label, button_width);

        let strip = tool(
            "filmstrip",
            icons::filmstrip(),
            tr("缩略图", "縮圖", "Filmstrip"),
        )
        .disabled(self.catalog.position().is_none())
        .selected(self.filmstrip)
        .toggled(self.filmstrip)
        .on_click(cx.listener(|this, _, _, cx| {
            this.filmstrip = !this.filmstrip;
            cx.notify();
        }));
        let play = tool(
            "slideshow",
            if playing {
                icons::pause()
            } else {
                icons::play()
            },
            if playing {
                tr("暂停幻灯片", "暫停投影片", "Pause slideshow")
            } else {
                tr("播放幻灯片", "播放投影片", "Start slideshow")
            },
        )
        .disabled(!playing && (!ready || !self.catalog.can_step(1)))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_slideshow(cx)));
        let mut left = h_flex()
            .gap(px(if narrow { 3. } else { 10. }))
            .child(strip)
            .child(play);
        if let DisplayState::Ready(picture) = &self.display {
            let muted = if cx.theme().is_dark() {
                rgb(0xcacaca)
            } else {
                rgb(0x545454)
            };
            let details = h_flex()
                .ml(px(if narrow { 4. } else { 10. }))
                .gap(px(if narrow { 6. } else { 10. }))
                .text_color(muted)
                .text_size(px(if narrow { 13. } else { 14. }))
                .whitespace_nowrap()
                .child(self.format_label())
                .child(separator(14., cx))
                .when(!compact, |row| row.child(icons::dimensions().size(px(15.))))
                .child(format!("{} × {}", picture.width, picture.height))
                .when(!compact, |row| {
                    row.when_some(self.file_size, |row, bytes| {
                        row.child(separator(14., cx))
                            .child(icons::disk().size(px(15.)))
                            .child(file_size(bytes))
                    })
                });
            left = left.child(details);
        }

        let middle = h_flex().gap(px(if narrow { 2. } else { 10. })).child(
            tool(
                "information",
                icons::info(),
                tr("文件信息", "檔案資訊", "File information"),
            )
            .disabled(!ready)
            .on_click(cx.listener(|this, _, window, cx| this.show_information(window, cx))),
        );
        #[cfg(windows)]
        let middle = middle.child(
            tool(
                "scan-text",
                icons::scan(),
                tr("识别文字", "辨識文字", "Recognize text"),
            )
            .disabled(!ready || self.recognizing)
            .loading(self.recognizing)
            .on_click(cx.listener(|this, _, window, cx| this.recognize_text(window, cx))),
        );

        let fit = matches!(self.zoom, Zoom::Fit);
        let fit_label = tr("适应窗口", "符合視窗", "Fit to window");
        let fit_button = tool(
            "fit",
            icons::fit(),
            if fit {
                tr("实际大小", "實際大小", "Actual size")
            } else {
                fit_label
            },
        )
        .disabled(!ready)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_zoom(if fit { Zoom::Percent(100) } else { Zoom::Fit }, cx)
        }));
        let viewer = cx.weak_entity();
        let presets = Button::new("zoom-presets")
            .outline()
            .w(px(if narrow { 94. } else { 100. }))
            .when(narrow, |this| this.px(px(7.)))
            .h(px(28.))
            .rounded(px(5.))
            .border_color(cx.theme().foreground.opacity(0.09))
            .label(if ready {
                format!("{percent}%")
            } else {
                "—".into()
            })
            .tooltip(tr("缩放比例", "縮放比例", "Zoom level"))
            .dropdown_caret(true)
            .disabled(!ready)
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |mut menu, _, _| {
                let target = viewer.clone();
                menu =
                    menu.item(PopupMenuItem::new(fit_label).checked(fit).on_click(
                        move |_, _, cx| {
                            let _ = target.update(cx, |this, cx| this.set_zoom(Zoom::Fit, cx));
                        },
                    ))
                    .separator();
                for value in [25, 50, 75, 100, 150, 200, 400, MAX_ZOOM] {
                    let target = viewer.clone();
                    menu = menu.item(
                        PopupMenuItem::new(format!("{value}%"))
                            .checked(!fit && percent == value)
                            .on_click(move |_, _, cx| {
                                let _ = target
                                    .update(cx, |this, cx| this.set_zoom(Zoom::Percent(value), cx));
                            }),
                    );
                }
                menu
            });
        let minus = tool(
            "zoom-less",
            icons::zoom_out(),
            tr("缩小", "縮小", "Zoom out"),
        )
        .disabled(!ready || percent <= 1)
        .on_click(cx.listener(|this, _, _, cx| this.nudge_zoom(-25, cx)));
        let plus = tool("zoom-more", icons::zoom_in(), tr("放大", "放大", "Zoom in"))
            .disabled(!ready || percent >= MAX_ZOOM)
            .on_click(cx.listener(|this, _, _, cx| this.nudge_zoom(25, cx)));
        let full = window.is_fullscreen();
        let fullscreen = tool(
            "fullscreen",
            if full {
                icons::collapse()
            } else {
                icons::expand()
            },
            if full {
                tr("退出全屏", "退出全螢幕", "Exit fullscreen")
            } else {
                tr("全屏", "全螢幕", "Fullscreen")
            },
        )
        .on_click(|_, window, _| window.toggle_fullscreen());

        let right = h_flex()
            .gap(px(if narrow {
                5.
            } else if width < 1150. {
                9.
            } else {
                15.
            }))
            .child(fit_button)
            .child(presets)
            .child(minus)
            .child(self.slider(width, ready, cx))
            .child(plus)
            .child(separator(28., cx))
            .child(fullscreen);
        // At wider widths the middle pair stays centered independently of metadata.
        let centered = width >= 1024.;
        h_flex()
            .h(px(BOTTOM))
            .flex_shrink_0()
            .w_full()
            .justify_between()
            .px(px(if narrow { 6. } else { 12. }))
            .bg(surface(cx))
            .child(left.when(centered, |row| row.flex_1().min_w_0()))
            .child(middle)
            .child(right.when(centered, |row| row.flex_1().min_w_0().justify_end()))
    }

    fn slider(&self, width: f32, ready: bool, cx: &App) -> Div {
        let slider = &self.zoom_slider;
        let progress = relative(slider.read(cx).percentage().end);
        let length = if width < 780. {
            76.
        } else if width < 1060. {
            100.
        } else {
            125.
        };
        let thumb = SliderThumb::new(slider)
            .disabled(!ready)
            .absolute()
            .left(progress)
            .ml(-px(13.))
            .top(-px(10.5))
            .flex()
            .items_center()
            .justify_center()
            .size(px(26.))
            .rounded_full()
            .bg(if cx.theme().is_dark() {
                rgb(0x474747)
            } else {
                rgb(0xffffff)
            })
            .border_1()
            .border_color(cx.theme().foreground.opacity(0.08))
            .shadow_sm()
            .child(div().size(px(13.)).rounded_full().bg(accent(cx)));
        let bar = SliderIndicator::new(slider)
            .relative()
            .w_full()
            .h(px(5.))
            .rounded_full()
            .bg(cx.theme().foreground.opacity(0.48))
            .child(
                div()
                    .absolute()
                    .h_full()
                    .w(progress)
                    .rounded_full()
                    .bg(accent(cx)),
            )
            .child(thumb);
        let track = SliderTrack::new(slider)
            .disabled(!ready)
            .flex()
            .items_center()
            .h(px(32.))
            .w_full()
            .child(bar);
        div()
            .mx(px(if width < 940. { 9. } else { 14. }))
            .w(px(length))
            .flex_shrink_0()
            .when(!ready, |this| this.opacity(0.35))
            .child(
                Slider::new(slider)
                    .disabled(!ready)
                    .w_full()
                    .accessibility_label(tr("缩放", "縮放", "Zoom"))
                    .child(track),
            )
    }

    fn format_label(&self) -> String {
        self.path
            .as_deref()
            .and_then(|path| path.extension())
            .map(|ext| ext.to_string_lossy().to_ascii_uppercase())
            .filter(|s| !s.is_empty() && s.len() <= 5)
            .unwrap_or_else(|| "—".into())
    }

    fn show_information(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(path), DisplayState::Ready(picture)) = (&self.path, &self.display) else {
            return;
        };
        self.slideshow = None;
        let (i, total) = self.catalog.position().unwrap_or((1, 1));
        let details = format!(
            "{}   ·   {} × {} px   ·   {}   ·   {i} / {total}",
            self.format_label(),
            picture.width,
            picture.height,
            self.file_size.map(file_size).unwrap_or_else(|| "—".into())
        );
        let path = crate::catalog::display_path(path);
        let viewer = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let viewer = viewer.clone();
            dialog
                .title(tr("文件信息", "檔案資訊", "File information"))
                .w(px(480.))
                .child(
                    v_flex()
                        .gap_3()
                        .child(details.clone())
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(path.clone()),
                        )
                        .child(
                            div().child(
                                Button::new("info-copy-path")
                                    .small()
                                    .icon(IconName::Copy)
                                    .label(tr("复制文件路径", "複製檔案路徑", "Copy file path"))
                                    .on_click(move |_, _, cx| {
                                        let _ = viewer.update(cx, |this, cx| this.copy_path(cx));
                                    }),
                            ),
                        ),
                )
        });
    }
}

fn file_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64;
    for unit in ["KB", "MB", "GB", "TB"] {
        size /= 1024.;
        if size < 1024. || unit == "TB" {
            return format!("{size:.1} {unit}");
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::{file_size, title_parts};

    #[test]
    fn title_keeps_the_last_extension_separate_from_the_edit_marker_and_stem() {
        assert_eq!(
            title_parts("照片.第2版.002.WeBp".into(), true),
            ("* 照片.第2版.002".into(), Some(".WeBp".into()))
        );
        for name in ["图片查看器", ".png", "照片.", "照片.verylongsuffix"] {
            assert_eq!(title_parts(name.into(), false), (name.into(), None));
        }
    }

    #[test]
    fn file_sizes_use_the_smallest_readable_unit() {
        assert_eq!(file_size(875), "875 B");
        assert_eq!(file_size(1024), "1.0 KB");
        assert_eq!(file_size(1_258_291), "1.2 MB");
    }
}
