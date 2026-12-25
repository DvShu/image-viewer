# Third-party notices / 第三方许可说明

Image Viewer is distributed under the [MIT License](LICENSE). Third-party code,
icons and translations retain their own copyrights and license terms.
Please keep this notice and the `licenses` directory with redistributions.

图片查看器的项目代码采用 [MIT 许可证](LICENSE)。第三方代码、图标和译文保留各自的著作权及许可条款。再分发时请一并保留本文件和 `licenses` 目录。

## Icons / 图标

The app uses [Lucide](https://lucide.dev/license) icons through GPUI Kit Assets.
The local `share.svg` and `trash.svg` use Lucide paths with adjusted stroke widths.
Lucide includes icons derived from [Feather](https://github.com/feathericons/feather).
The [complete upstream notice](licenses/LICENSE-LUCIDE.txt) lists the affected icons
and includes both permission notices.

- Lucide Icons and Contributors, copyright © 2026, ISC
- Cole Bemis, copyright © 2013–present, MIT for the Feather-derived icons

工具栏和组件使用了 Lucide 图标。其中分享和删除图标调整了描边宽度。源自 Feather 的图标及相应署名详见[图标许可原文](licenses/LICENSE-LUCIDE.txt)。

## Rust dependencies / Rust 依赖

The [Windows x64 inventory](licenses/windows-dependencies.txt) lists the locked
dependencies, their declared licenses and the corresponding notice texts.
It includes transitive dependencies, procedural macros and build tools.
Some crates offer a choice of licenses. Where a crate offers Apache-2.0
and ships no license file, the inventory provides the Apache-2.0 terms.

| Component | License choices |
| --- | --- |
| GPUI, GPUI Kit and supporting crates | Apache-2.0 for the code |
| image, reqwest, semver, serde, serde_json, smallvec | MIT or Apache-2.0 |
| raw-window-handle | MIT, Apache-2.0 or Zlib |
| windows, windows-collections, windows-sys | MIT or Apache-2.0 |
| embed-resource (build tool) | MIT |

The unmodified **option-ext 0.2.0** crate is available in
[source form](https://crates.io/api/v1/crates/option-ext/0.2.0/download)
under the Mozilla Public License 2.0. The license text is in the inventory.

For **taffy 0.16.1**, the [MIT license](licenses/LICENSE-TAFFY.txt) comes from
the [upstream commit](https://github.com/DioxusLabs/taffy/blob/d0ab9cf7344d702d2d24774d31e5237bde989c14/LICENSE)
identified by the published crate. The rust-i18n subcrates use the notice
from the corresponding rust-i18n release. For seahash 4.1.0 the inventory includes
the declared authors and MIT terms, as the crate omits a separate license file.

[Windows 依赖清单](licenses/windows-dependencies.txt)包含锁定版本、许可名称和对应文本，也列出了构建工具。未经修改的 option-ext 0.2.0 采用 MPL 2.0，可[下载对应源码](https://crates.io/api/v1/crates/option-ext/0.2.0/download)。

## Windows installer / Windows 安装程序

The installer uses [Inno Setup](https://jrsoftware.org/isinfo.php) by Jordan Russell
and Martijn Laan. The Chinese translations are unmodified files from
[Inno Setup 6.7.1](https://github.com/jrsoftware/issrc/tree/is-6_7_1/Files/Languages/Unofficial).
See the [Inno Setup license](licenses/LICENSE-INNO-SETUP.txt).

- Simplified Chinese / 简体中文 — Zhenghan Yang
- Traditional Chinese / 繁體中文 — Enfeng Tsao, based on translations by Samuel Lee
