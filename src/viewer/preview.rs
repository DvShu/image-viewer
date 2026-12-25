use std::sync::Arc;

use gpui_kit::*;

pub(super) fn image(image: Arc<RenderImage>, fit: ObjectFit, dark: bool) -> Div {
    let image_size = image.size(0);
    let image_fit = match fit {
        ObjectFit::Contain => ObjectFit::Contain,
        ObjectFit::Fill => ObjectFit::Fill,
        _ => unreachable!("viewer only supports contain and fill"),
    };
    div()
        .relative()
        .child(
            canvas(
                |_, _, _| (),
                move |viewport, (), window, _| {
                    draw_checkerboard(fit.get_bounds(viewport, image_size), dark, window);
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
        .child(img(image).size_full().object_fit(image_fit))
}

fn draw_checkerboard(image: Bounds<Pixels>, dark: bool, window: &mut Window) {
    const TILE: f32 = 12.;
    let visible = image.intersect(&window.content_mask().bounds);
    if visible.size.width <= px(0.) || visible.size.height <= px(0.) {
        return;
    }
    let (base, alternate) = if dark {
        (rgb(0x303238), rgb(0x393c43))
    } else {
        (rgb(0xf3f4f6), rgb(0xe7e9ed))
    };
    window.paint_quad(fill(visible, base));

    // Anchor the grid to the image so it scrolls with the pixels, and only draw visible tiles.
    let first = |offset: Pixels| (f32::from(offset) / TILE).floor() as i32;
    let end = |offset: Pixels| (f32::from(offset) / TILE).ceil() as i32;
    let left = first(visible.left() - image.left());
    let right = end(visible.right() - image.left());
    for row in first(visible.top() - image.top())..end(visible.bottom() - image.top()) {
        for column in ((left + (left + row).rem_euclid(2))..right).step_by(2) {
            let tile = Bounds {
                origin: point(
                    image.left() + px(column as f32 * TILE),
                    image.top() + px(row as f32 * TILE),
                ),
                size: size(px(TILE), px(TILE)),
            };
            window.paint_quad(fill(tile.intersect(&visible), alternate));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn checkerboard_uses_fitted_image_bounds_without_letterbox() {
        let viewport = Bounds {
            origin: point(px(10.), px(20.)),
            size: size(px(400.), px(400.)),
        };
        let portrait =
            ObjectFit::Contain.get_bounds(viewport, size(DevicePixels(100), DevicePixels(200)));
        let landscape =
            ObjectFit::Contain.get_bounds(viewport, size(DevicePixels(200), DevicePixels(100)));
        assert_eq!(portrait.origin, point(px(110.), px(20.)));
        assert_eq!(portrait.size, size(px(200.), px(400.)));
        assert_eq!(landscape.origin, point(px(10.), px(120.)));
        assert_eq!(landscape.size, size(px(400.), px(200.)));
    }
}
