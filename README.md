# 图片查看器

![图片查看器 Logo](assets/logo.svg)

原生桌面图片查看器的 Rust 开发工程。界面通过 [GPUI Kit](https://docs.rs/gpui-kit/1.1.0/gpui_kit/) 使用 GPUI 及现成的按钮、标签和主题组件；本地图片由 `image` 解码。不需要 WebView，也不会上传图片。

## 开发运行

Windows 使用 Rust **1.100 或更新的 stable**（MSVC 工具链），并安装 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载和 Windows SDK。旧的 stable 可用 `rustup update stable` 更新。其他平台的系统依赖见 [GPUI Kit 安装文档](https://gpui-kit.com/docs/installation)。首次构建需要访问 Cargo 软件包仓库，耗时通常比增量构建长。

```powershell
cargo run
cargo run -- "D:\Pictures\示例.jpg"
```

```powershell
cargo fmt --all -- --check
cargo check --all-targets
cargo test
cargo build --release
```

## 在 GitHub 发布 Windows 版

关联 GitHub 仓库后，可用「发布版本: 0.1.0」调用 `git-release`。技能按项目发布约定同步 Cargo 版本及锁文件，撰写 `release-notes/v0.1.0.md`，验证后提交并推送标签。手工发布时也要先提交对应的版本文件和工作流，再打标签：

```powershell
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

GitHub Actions 会核对标签与 Cargo 包版本是否一致，随后运行测试并构建 **Windows x64（MSVC）** 的 release 版。Release 优先使用对应的发布说明文件，没有该文件才由 GitHub 生成说明。后续发布同时包含 `image-viewer-v<版本号>-windows-x64-setup.exe`（安装版）和 `image-viewer-v<版本号>-windows-x64.zip`（免安装版，兼容旧版检查更新）。手工发布预发布版时，Cargo 版本和标签均须包含同样的预发布后缀（例如 `0.1.0-rc.1` 和 `v0.1.0-rc.1`）。发布使用仓库自带的 `GITHUB_TOKEN`，不需要另配密钥。

安装版默认仅为当前用户安装，无需管理员权限，提供开始菜单快捷方式、可选桌面快捷方式和卸载入口。安装后可在 Windows「打开方式」中选择 Image Viewer，不会自动更改默认应用。安装包未配置代码签名。

在本机验证打包时，先安装 Inno Setup 6.5 或更新版本，再从项目根目录运行以下命令（示例版本需与 Cargo 版本一致）：

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /DAppVersion=0.1.0 installer/windows.iss
```

## 操作

| 操作 | 快捷键 / 说明 |
| --- | --- |
| 打开本地图片 | `Ctrl+O`（macOS 也可用 `⌘O`）、工具栏按钮，或拖入图片 |
| 浏览同目录图片 | `←` / `→`，按文件名排序，到达两端后不循环 |
| 缩放 | `-` / `+`，固定比例范围 25%–400%；放大后可滚动查看 |
| 适应窗口 / 100% | `0` / `1`；固定缩放比例按逻辑像素计算 |
| 进入 / 退出全屏 | `F11` 或工具栏按钮 |
| 检查更新 | 点击右下角「检查更新」，查看当前版本、更新说明和下载入口 |

支持 PNG、JPEG、WebP、GIF、BMP、TIFF、ICO。这个版本只显示静态画面，不播放动画、不浏览多页 TIFF，也不修改原文件。打开图片后，状态栏显示文件名、像素尺寸、缩放模式与目录位置。

更新检查只在点击按钮后联网，直接查询 [GitHub Releases](https://github.com/DvShu/image-viewer/releases)，仅提示有可用 Windows x64 下载的较新正式版本。优先提供安装版，没有安装版时回退到免安装 ZIP。点击下载会打开默认浏览器，不会自动安装或替换当前程序。

## 工程结构

- [`assets/logo.svg`](assets/logo.svg)：Logo 矢量原稿；Windows 构建会将 [`assets/logo.ico`](assets/logo.ico) 嵌入可执行文件。
- [`src/main.rs`](src/main.rs)：应用入口和窗口初始化。
- [`src/viewer.rs`](src/viewer.rs)：界面、文件选择、拖放与快捷键。解码使用 GPUI 后台执行器；快速切换时忽略过期结果。
- [`src/catalog.rs`](src/catalog.rs)：同目录图片索引、扩展名筛选及导航测试。
- [`src/picture.rs`](src/picture.rs)：图片解码、方向修正和 GPUI 像素格式转换。
- [`src/updates.rs`](src/updates.rs)：GitHub Release 查询、版本比较和发布资产校验。

手工验收建议：尝试打开一张带透明通道的 PNG；用左右键浏览同目录的 JPEG；放大后检查滚动与适应窗口；打开一个损坏的图片文件，确认错误可见且仍可继续打开其他图片。
