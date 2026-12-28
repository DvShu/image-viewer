# <img src="assets/logo.png" width="40" alt=""> Image Viewer

English · [简体中文](README.zh-CN.md)

A native desktop viewer for local images, built with Rust, GPUI, and [GPUI Kit](https://docs.rs/gpui-kit/1.1.0/gpui_kit/). It does not require a WebView or upload your images.

Image Viewer is an independent open-source project by DvShu. It is not affiliated with, sponsored by, or endorsed by Microsoft Corporation. Microsoft and Windows are trademarks of the Microsoft group of companies. Other trademarks belong to their respective owners.

## Download for Windows

Get the Windows x64 build from [GitHub Releases](https://github.com/DvShu/image-viewer/releases/latest).

| Package | How to use it |
| --- | --- |
| **Setup** (`-setup.exe`) | Run the installer. It installs for the current user without administrator privileges and adds a Start menu shortcut and an uninstall entry. A desktop shortcut is optional. |
| **Portable** (`.zip`) | Extract the archive and run `image-viewer.exe`. No installation is required. |

The installer adds Image Viewer to **Open with** without changing your default app. The installer is not code-signed, so Windows may show an unknown-publisher warning.

## Using Image Viewer

- Select **Open** or **… → Open image**, drop an image onto the viewer, or pass its path on the command line.
- The title bar shows the filename in the center. On Windows, the controls on the left are **Edit**, **Rotate**, **Delete**, **Print** and **More**. Use **…** to copy the file or its path.
- **Print** or `Ctrl+P` passes the original file path to the Windows **Print Pictures** wizard. Windows handles preview, layout, printing and cancellation. Rotating or zooming in the viewer has no effect on the printed image. If the wizard is unavailable, use **Open with** to open the file in Windows Photos and print from there.
- On Windows, **Open with** offers three choices. **File Explorer** selects the original file in its folder, **Windows Photos** opens it in the registered Photos app, and **Other apps** opens the Windows app picker.
- **Rotate** turns the preview 90° clockwise without changing the file. Switching images or reopening a file resets the rotation.
- On Windows, **Edit** opens the original file directly in Paint. After saving the same file in Paint or an app selected via **Open with**, switch back to see your changes with the preview rotation preserved.
- The left side of the bottom bar shows the file format, dimensions and size alongside thumbnails and slideshow controls. The slideshow advances every three seconds. The center offers file information and local text recognition on Windows. The right side controls fit, actual size, zoom presets, the zoom slider and fullscreen. Narrow windows hide the file size.
- Browse images in the same folder in filename order. The viewer does not wrap at either end.
- A checkerboard background makes transparent and semi-transparent areas visible without modifying the image.
- Supported formats: PNG, JPEG, WebP, GIF, BMP, TIFF, and ICO. The viewer shows static images only; it does not play animations or browse multiple TIFF pages.

| Action | Shortcut |
| --- | --- |
| Open image | `Ctrl+O` (`⌘O` on macOS) |
| Print image (Windows) | `Ctrl+P` |
| Previous / next image | `←` / `→` |
| Zoom out / in | `-` / `+` (1%–800%) |
| Fit to window / 100% | `0` / `1` |
| Toggle fullscreen | `F11` |

Open **… → Settings** in the title bar to change appearance (System, Light, or Dark), choose the display language (System, 简体中文, 繁體中文, or English), or open Windows default-app settings. Appearance and language preferences are saved. When following the system language, restart the app after changing the Windows display language. The installer follows Windows display language independently.

Under **Settings → About**, select **MIT License** to open the [license on GitHub](https://github.com/DvShu/image-viewer/blob/main/LICENSE) in your default browser. For offline access, open the `LICENSE` file next to the executable.

Select **Check for updates** to look for a newer stable Windows release. The app only checks for updates on request. Downloads open in your browser and are never installed automatically.

## Build from source

On Windows, use **Rust 1.100 or later** with the MSVC toolchain and install the **Desktop development with C++** workload (including the Windows SDK) in Visual Studio Build Tools. For other platforms, see the [GPUI Kit installation guide](https://gpui-kit.com/docs/installation).

```powershell
cargo run --locked
cargo run --locked -- "D:\Pictures\example.png"
```

On Windows, running a build from a low-integrity directory can prevent Paint and other apps from starting. Extract the portable ZIP into a regular user folder or run `cargo run --locked --target-dir "$env:LOCALAPPDATA\ImageViewer\target"` from a normal terminal. No administrator privileges are needed.

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
```

## Windows packaging and releases

Both packages include the [MIT license](LICENSE), [third-party notices](THIRD_PARTY_NOTICES.md) and referenced license files. After changing dependencies, run `python scripts/windows-notices.py` and review the generated inventory. Pass `--check` to verify the current copy.

To build an installer locally, install Inno Setup 6.5 or later. Run the following from the project root; the installer version is read from Cargo:

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
$version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$version" installer/windows.iss
```

The [release workflow](.github/workflows/release.yml) runs on annotated tags such as `vX.Y.Z`, checks the Cargo version, runs tests, and publishes both the setup executable and portable ZIP. Put the full release notes in the tag annotation. GitHub Releases and the in-app update dialog display those notes. See the [release conventions](AGENTS.md) for details.

## Source layout

- [`src/main.rs`](src/main.rs) — startup and window creation.
- [`src/viewer.rs`](src/viewer.rs) — viewer UI, settings dialog, and input handling.
- [`src/viewer/`](src/viewer/) — title bar, bottom bar, filmstrip, slideshow, and image rendering.
- [`src/shell.rs`](src/shell.rs) — platform file actions and Windows text recognition.
- [`src/catalog.rs`](src/catalog.rs) and [`src/picture.rs`](src/picture.rs) — folder navigation and background image decoding.
- [`src/settings.rs`](src/settings.rs) and [`src/i18n.rs`](src/i18n.rs) — preferences, themes, and interface language.
- [`src/updates.rs`](src/updates.rs) — GitHub release checks and Windows download selection.
- [`installer/windows.iss`](installer/windows.iss) — Windows installer configuration.
