# 图片查看器

[English](README.md) · 简体中文

![图片查看器 Logo](assets/logo.svg)

基于 Rust、GPUI 和 [GPUI Kit](https://docs.rs/gpui-kit/1.1.0/gpui_kit/) 的原生桌面图片查看器。无需 WebView，不会上传本地图片。

## 下载 Windows 版

在 [GitHub Releases](https://github.com/DvShu/image-viewer/releases/latest) 下载 Windows x64 版本。

| 下载包 | 使用方式 |
| --- | --- |
| **安装版（Setup，`-setup.exe`）** | 运行安装程序。仅为当前用户安装，无需管理员权限，提供开始菜单快捷方式和卸载入口，桌面快捷方式可选。 |
| **免安装版（Portable，`.zip`）** | 解压后运行 `image-viewer.exe`，无需安装。 |

安装版会将 Image Viewer 加入 Windows「打开方式」，不会更改默认应用。安装包未签名，Windows 可能提示未知发布者。

## 使用说明

- 从工具栏打开图片、拖入图片，或通过命令行传入图片路径。
- 按文件名顺序浏览同目录图片，到达两端后不循环。
- 棋盘格背景可显示透明和半透明区域，不修改图片本身。
- 支持 PNG、JPEG、WebP、GIF、BMP、TIFF 和 ICO。只显示静态画面，不播放动画或浏览多页 TIFF。

| 操作 | 快捷键 |
| --- | --- |
| 打开图片 | `Ctrl+O`（macOS 可用 `⌘O`） |
| 上一张／下一张 | `←` / `→` |
| 缩小／放大 | `-` / `+`（25%–400%） |
| 适应窗口／100% | `0` / `1` |
| 切换全屏 | `F11` |

点击右下角「设置」，可切换外观（跟随系统、明亮、暗黑），选择界面语言（跟随系统、简体中文、繁體中文、English），或打开 Windows「默认应用」设置。外观和语言偏好会保存。界面语言跟随系统时，更改 Windows 显示语言后请重启应用。安装向导独立跟随 Windows 显示语言。

在「设置 → 关于」中点击「检查更新」，可查询较新的 Windows 正式版本。应用仅在点击后检查 GitHub，发布说明按原文显示，下载通过浏览器进行，不会自动安装。

## 从源码构建

Windows 需要 **Rust 1.100 或更新版本**（MSVC 工具链），以及 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载（含 Windows SDK）。其他平台的依赖见 [GPUI Kit 安装文档](https://gpui-kit.com/docs/installation)。

```powershell
cargo run --locked
cargo run --locked -- "D:\Pictures\示例.png"
```

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
```

## Windows 打包与发布

本地打包需安装 Inno Setup 6.5 或更新版本。在工程根目录执行下列命令，安装包版本从 Cargo 读取：

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
$version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$version" installer/windows.iss
```

[发布工作流](.github/workflows/release.yml) 由 `vX.Y.Z` 等版本标签触发，会校验标签与 Cargo 版本是否一致、运行测试，并发布安装版与免安装 ZIP。版本更新、发布说明和打标签的步骤见[项目发布约定](AGENTS.md)。

## 工程结构

- [`src/main.rs`](src/main.rs)：应用入口和窗口初始化。
- [`src/viewer.rs`](src/viewer.rs)：主界面、预览、设置窗口和输入处理。
- [`src/catalog.rs`](src/catalog.rs) 和 [`src/picture.rs`](src/picture.rs)：目录浏览和后台图片解码。
- [`src/settings.rs`](src/settings.rs) 和 [`src/i18n.rs`](src/i18n.rs)：用户偏好、主题和界面语言。
- [`src/updates.rs`](src/updates.rs)：GitHub 版本检查和 Windows 下载包选择。
- [`installer/windows.iss`](installer/windows.iss)：Windows 安装包配置。
