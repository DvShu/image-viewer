use super::*;
use crate::picture::Thumbnail;
use gpui_kit::component::Icon;

const STRIP_HEIGHT: f32 = 74.;

fn fit_scale(view: Size<Pixels>, dpi: f32, strip: bool, width: u32, height: u32) -> f32 {
    let available_height = f32::from(view.height)
        - toolbar::TOP
        - toolbar::BOTTOM
        - if strip { STRIP_HEIGHT } else { 0. };
    let x = (f32::from(view.width) - 32.).max(1.) * dpi / width as f32;
    let y = (available_height - 32.).max(1.) * dpi / height as f32;
    x.min(y).min(1.)
}

impl Viewer {
    pub(super) fn image_scale(&self, window: &Window, strip: bool) -> f32 {
        match (&self.display, self.zoom) {
            (DisplayState::Ready(source), Zoom::Fit) => {
                let picture = self.rotated.as_ref().unwrap_or(source);
                fit_scale(
                    window.viewport_size(),
                    window.scale_factor(),
                    strip,
                    picture.width,
                    picture.height,
                )
            }
            (_, Zoom::Percent(level)) => f32::from(level) / 100.,
            _ => 1.,
        }
    }

    pub(super) fn navigation(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let mut arrows = Vec::new();
        for (by, id, icon, label) in [
            (
                -1,
                "prev",
                IconName::ChevronLeft,
                tr("上一张", "上一張", "Previous"),
            ),
            (
                1,
                "next",
                IconName::ChevronRight,
                tr("下一张", "下一張", "Next"),
            ),
        ] {
            if !self.catalog.can_step(by) {
                continue;
            }
            let edge = div()
                .id(id)
                .absolute()
                .top(relative(0.5))
                .mt(-px(44.))
                .w(px(56.))
                .h(px(88.))
                .flex()
                .items_center()
                .justify_center()
                .when(by < 0, |this| this.left_0())
                .when(by > 0, |this| this.right_0())
                .opacity(0.)
                .hover(|this| this.opacity(1.))
                .child(
                    Button::new(("step", (by + 1) as usize))
                        .icon(icon)
                        .tooltip(label)
                        .w(px(32.))
                        .h(px(54.))
                        .bg(toolbar::surface(cx))
                        .shadow_sm()
                        .on_click(cx.listener(move |this, _, _, cx| this.step(by, cx))),
                );
            arrows.push(div().absolute().inset_0().child(edge));
        }
        arrows
    }

    pub(super) fn filmstrip_view(
        &self,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = (((width - 32.) / 76.) as usize).clamp(1, 15);
        let mut row = h_flex()
            .w_full()
            .flex_shrink_0()
            .h(px(STRIP_HEIGHT))
            .justify_center()
            .gap(px(4.))
            .bg(toolbar::surface(cx));
        for (offset, path) in self.catalog.neighbours(count) {
            let current = offset == 0;
            let thumbnail = match (&self.display, current) {
                (DisplayState::Ready(pic), true) => Some(pic.image.clone()),
                _ => window
                    .use_asset::<Thumbnail>(&path.to_path_buf(), cx)
                    .flatten(),
            };
            let content = match thumbnail {
                Some(image) => img(image)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
                None => Icon::new(IconName::File).into_any_element(),
            };
            let cell = div()
                .id(("thumbnail", (offset + count as isize) as usize))
                .role(Role::Button)
                .aria_label(file_name(path))
                .flex()
                .items_center()
                .justify_center()
                .w(px(72.))
                .h(px(54.))
                .rounded(px(5.))
                .overflow_hidden()
                .border_2()
                .border_color(if current {
                    toolbar::accent(cx)
                } else {
                    cx.theme().border
                })
                .hover(|style| style.opacity(0.8))
                .child(content)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if offset != 0 {
                        this.step(offset, cx);
                    }
                }));
            row = row.child(cell);
        }
        row
    }

    pub(super) fn toggle_slideshow(&mut self, cx: &mut Context<Self>) {
        if self.slideshow.take().is_none() && self.catalog.can_step(1) {
            self.slideshow = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(3)).await;
                    let running = this.update(cx, |this, cx| {
                        if matches!(this.display, DisplayState::Loading) {
                            return true;
                        }
                        if let Some(path) = this.catalog.step(1) {
                            this.load(path, false, cx);
                        }
                        if !this.catalog.can_step(1) {
                            this.slideshow = None;
                            cx.notify();
                            return false;
                        }
                        true
                    });
                    if !matches!(running, Ok(true)) {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    }

    #[cfg(windows)]
    pub(super) fn recognize_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let DisplayState::Ready(picture) = &self.display else {
            return;
        };
        self.slideshow = None;
        self.recognizing = true;
        let image = picture.image.clone();
        let original = image.clone();
        let (width, height) = (picture.width, picture.height);
        cx.notify();
        let task = cx.background_spawn(async move {
            shell::recognize_text(image.as_bytes(0).unwrap_or_default(), width, height)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |viewer, window, cx| {
                viewer.recognizing = false;
                cx.notify();
                if !matches!(&viewer.display, DisplayState::Ready(pic) if std::sync::Arc::ptr_eq(&pic.image, &original)) {
                    return;
                }
                let text = match result {
                    Ok(text) if !text.trim().is_empty() => text,
                    Ok(_) => {
                        viewer.status = Some(tr("未识别到文字", "未辨識到文字", "No text detected").into());
                        return;
                    }
                    Err(error) => {
                        viewer.status = Some(format!("{} · {error}", tr("无法识别文字", "無法辨識文字", "Could not recognize text")));
                        return;
                    }
                };
                window.open_dialog(cx, move |dialog, _, _| {
                    let copy = text.clone();
                    dialog.title(tr("识别文字", "辨識文字", "Recognized text")).w(px(480.))
                        .child(v_flex().gap_3()
                            .child(div().id("ocr-content").max_h(px(200.)).overflow_y_scroll().child(text.clone()))
                            .child(div().child(Button::new("copy-ocr").icon(IconName::Copy)
                                .label(tr("复制文字", "複製文字", "Copy text"))
                                .on_click(move |_, window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                                    window.close_dialog(cx);
                                }))))
                });
            });
        }).detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{fit_scale, px, size, toolbar};

    #[test]
    fn fit_uses_both_axes_and_does_not_enlarge_small_images() {
        let view = size(px(1032.), px(toolbar::TOP + toolbar::BOTTOM + 632.));
        assert_eq!(fit_scale(view, 1., false, 2000, 400), 0.5);
        assert_eq!(fit_scale(view, 1., false, 400, 1200), 0.5);
        assert_eq!(fit_scale(view, 2., false, 400, 1200), 1.);
        assert_eq!(fit_scale(view, 1., false, 80, 80), 1.);
        assert!(fit_scale(view, 1., true, 400, 1200) < 0.5);
    }
}
