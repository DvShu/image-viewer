//! Toolbar glyphs. Use the same rounded, fine strokes for both bars.

use gpui_kit::component::Icon;

macro_rules! bundled {
    ($name:ident, $file:literal) => {
        pub(super) fn $name() -> Icon {
            Icon::default().data(include_bytes!(concat!("../../assets/icons/", $file)))
        }
    };
}

bundled!(edit, "image-edit.svg");
bundled!(trash, "trash.svg");

macro_rules! glyph {
    ($name:ident, $shapes:literal) => {
        pub(super) fn $name() -> Icon {
            Icon::default().data(concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">"#,
                $shapes,
                "</svg>"
            ).as_bytes())
        }
    };
}

glyph!(
    photos,
    r#"<rect x="2" y="3" width="16" height="14" rx="2"/><circle cx="7" cy="7.5" r="1.5"/><path d="m2 14 4-3 3 2 4.5-5 4.5 4.5"/>"#
);
glyph!(
    rotate,
    r#"<path d="M16.5 2v5h-5M16.5 7a7.3 7.3 0 1 0 .6 5"/>"#
);
glyph!(
    printer,
    r#"<path d="M5 6V2h10v4M5 14H3a1.5 1.5 0 0 1-1.5-1.5v-5A1.5 1.5 0 0 1 3 6h14a1.5 1.5 0 0 1 1.5 1.5v5A1.5 1.5 0 0 1 17 14h-2M5 11h10v7H5zM14.5 8.5H16"/>"#
);
glyph!(
    copy,
    r#"<rect x="6" y="2" width="11" height="13" rx="2"/><path d="M3 5.5V15a3 3 0 0 0 3 3h7.5"/>"#
);
glyph!(
    filmstrip,
    r#"<rect x="1.5" y="3.5" width="17" height="13" rx="2"/><path d="M2 13h16M5 13v3m3.3-3v3m3.4-3v3m3.3-3v3"/>"#
);
glyph!(
    play,
    r#"<rect x="1.5" y="2.5" width="17" height="15" rx="2.5"/><path d="M7.5 7a.65.65 0 0 1 1-.56l5 3a.65.65 0 0 1 0 1.12l-5 3a.65.65 0 0 1-1-.56z"/>"#
);
glyph!(
    pause,
    r#"<rect x="1.5" y="2.5" width="17" height="15" rx="2.5"/><path d="M8 7v6m4-6v6"/>"#
);
glyph!(
    dimensions,
    r#"<path d="M6 17H3a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v2"/><rect x="6" y="7" width="12.5" height="10" rx="1.5"/><path d="M12 17v-4.5a1 1 0 0 1 1-1h5"/>"#
);
glyph!(
    disk,
    r#"<path d="M2.5 2.5h12l3 3v12h-15zM6 2.5v5h7v-5m-2.5 1v2.3M6 17V11h8v6"/>"#
);
glyph!(
    info,
    r#"<circle cx="10" cy="10" r="8.5"/><path d="M10 9v5m0-8.3V6"/>"#
);
#[cfg(windows)]
glyph!(
    scan,
    r#"<path d="M2 7V5a3 3 0 0 1 3-3h2m6 0h2a3 3 0 0 1 3 3v2m0 6v2a3 3 0 0 1-3 3h-2m-6 0H5a3 3 0 0 1-3-3v-2M6 6.5h8m-10 3.5h12M6 13.5h8"/>"#
);
glyph!(
    fit,
    r#"<rect x="1" y="3.5" width="18" height="13" rx="1.5"/><path d="M3.5 8V6H6m8 0h2.5v2m0 4v2H14m-8 0H3.5v-2"/>"#
);
glyph!(
    zoom_out,
    r#"<circle cx="8" cy="8" r="6"/><path d="m12.5 12.5 5.5 5.5M5 8h6"/>"#
);
glyph!(
    zoom_in,
    r#"<circle cx="8" cy="8" r="6"/><path d="m12.5 12.5 5.5 5.5M5 8h6m-3-3v6"/>"#
);
glyph!(expand, r#"<path d="M3 17 17 3M11 3h6v6M3 11v6h6"/>"#);
glyph!(
    collapse,
    r#"<path d="M2 18 8 12m4-4 6-6M12 2v6h6M2 12h6v6"/>"#
);
