# Image Viewer

English · [简体中文](README.zh-CN.md)

![Image Viewer logo](assets/logo.svg)

A native desktop viewer for local images, built with Rust, GPUI, and [GPUI Kit](https://docs.rs/gpui-kit/1.1.0/gpui_kit/). It does not require a WebView or upload your images.

## Download for Windows

Get the Windows x64 build from [GitHub Releases](https://github.com/DvShu/image-viewer/releases/latest).

| Package | How to use it |
| --- | --- |
| **Setup** (`-setup.exe`) | Run the installer. It installs for the current user without administrator privileges and adds a Start menu shortcut and an uninstall entry. A desktop shortcut is optional. |
| **Portable** (`.zip`) | Extract the archive and run `image-viewer.exe`. No installation is required. |

The installer adds Image Viewer to **Open with** without changing your default app. The installer is not code-signed, so Windows may show an unknown-publisher warning.

## Using Image Viewer

- Open a local image from the toolbar, drag and drop it, or pass its path on the command line.
- Browse images in the same folder in filename order. The viewer does not wrap at either end.
- A checkerboard background makes transparent and semi-transparent areas visible without modifying the image.
- Supported formats: PNG, JPEG, WebP, GIF, BMP, TIFF, and ICO. The viewer shows static images only; it does not play animations or browse multiple TIFF pages.

| Action | Shortcut |
| --- | --- |
| Open image | `Ctrl+O` (`⌘O` on macOS) |
| Previous / next image | `←` / `→` |
| Zoom out / in | `-` / `+` (25%–400%) |
| Fit to window / 100% | `0` / `1` |
| Toggle fullscreen | `F11` |

Open **Settings** in the bottom-right corner to change appearance (System, Light, or Dark), choose the display language (System, 简体中文, 繁體中文, or English), or open Windows default-app settings. Appearance and language preferences are saved. When following the system language, restart the app after changing the Windows display language. The installer follows Windows display language independently.

Under **Settings → About**, select **Check for updates** to look for a newer stable Windows release. This is the only time the app checks GitHub. Release notes are shown as published; downloads open in your browser and are never installed automatically.

## Build from source

On Windows, use **Rust 1.100 or later** with the MSVC toolchain and install the **Desktop development with C++** workload (including the Windows SDK) in Visual Studio Build Tools. For other platforms, see the [GPUI Kit installation guide](https://gpui-kit.com/docs/installation).

```powershell
cargo run --locked
cargo run --locked -- "D:\Pictures\example.png"
```

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
```

## Windows packaging and releases

To build an installer locally, install Inno Setup 6.5 or later. Run the following from the project root; the installer version is read from Cargo:

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
$version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$version" installer/windows.iss
```

The [release workflow](.github/workflows/release.yml) runs on version tags such as `vX.Y.Z`, checks that the tag matches the Cargo version, runs tests, and publishes both the setup executable and portable ZIP. See the [release conventions](AGENTS.md) for version updates, release notes, and tagging.

## Source layout

- [`src/main.rs`](src/main.rs) — startup and window creation.
- [`src/viewer.rs`](src/viewer.rs) — viewer UI, preview, settings dialog, and input handling.
- [`src/catalog.rs`](src/catalog.rs) and [`src/picture.rs`](src/picture.rs) — folder navigation and background image decoding.
- [`src/settings.rs`](src/settings.rs) and [`src/i18n.rs`](src/i18n.rs) — preferences, themes, and interface language.
- [`src/updates.rs`](src/updates.rs) — GitHub release checks and Windows download selection.
- [`installer/windows.iss`](installer/windows.iss) — Windows installer configuration.
