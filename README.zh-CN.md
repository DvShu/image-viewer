# <img src="assets/logo.png" width="40" alt=""> 图片查看器

[English](README.md) · 简体中文

基于 Rust、GPUI 和 [GPUI Kit](https://docs.rs/gpui-kit/1.1.0/gpui_kit/) 的原生桌面图片查看器。无需 WebView，不会上传本地图片。

这是由 DvShu 独立开发的开源项目，与 Microsoft Corporation 无隶属、合作或官方授权关系。Windows 和 Microsoft 是微软集团公司的商标。其他商标归各自权利人所有。

## 下载 Windows 版

在 [GitHub Releases](https://github.com/DvShu/image-viewer/releases/latest) 下载 Windows x64 版本。

| 下载包 | 使用方式 |
| --- | --- |
| **安装版（Setup，`-setup.exe`）** | 运行安装程序。仅为当前用户安装，无需管理员权限，提供开始菜单快捷方式和卸载入口，桌面快捷方式可选。 |
| **免安装版（Portable，`.zip`）** | 解压后运行 `image-viewer.exe`，无需安装。 |

安装版会将 Image Viewer 加入 Windows「打开方式」，不会更改默认应用。安装包未签名，Windows 可能提示未知发布者。

## 使用说明

- 点击「打开」或标题栏「… → 打开图片」，也可以拖入图片，或通过命令行传入图片路径。
- 标题栏中间显示文件名，Windows 版左侧依次为编辑、旋转、删除、打印和更多。点击「…」可以复制文件或文件路径。
- 点击「打印」或按 `Ctrl+P`，查看器会把原文件路径交给 Windows「打印图片」向导。预览、排版、打印和取消均由系统处理。查看器中的旋转和缩放不会改变打印内容。若向导不可用，可通过「打开方式」在系统「照片」中打开图片后打印。
- Windows 右上角的「打开方式」提供三个选项。「文件资源管理器」打开所在文件夹并选中原图，「系统应用（照片）」使用 Windows 注册的「照片」应用，「其它应用」打开系统应用选择器。
- 每次点击「旋转」将预览顺时针旋转 90°，不会修改原文件。切换或重新打开图片时恢复原方向。
- 在 Windows 上，「编辑」直接用画图打开原文件。用画图或「打开方式」里选择的应用保存原文件后，切回查看器即可看到更新，预览会保留旋转角度。
- 底栏左侧显示格式、尺寸和文件大小，可展开缩略图或每 3 秒自动播放下一张。中间可以查看文件信息，Windows 上还可在本地识别文字。右侧可在适应窗口与实际大小之间切换、选择缩放比例、拖动滑块或进入全屏。窄窗口会隐藏文件大小。
- 按文件名顺序浏览同目录图片，到达两端后不循环。
- 棋盘格背景可显示透明和半透明区域，不修改图片本身。
- 支持 PNG、JPEG、WebP、GIF、BMP、TIFF 和 ICO。只显示静态画面，不播放动画或浏览多页 TIFF。

| 操作 | 快捷键 |
| --- | --- |
| 打开图片 | `Ctrl+O`（macOS 可用 `⌘O`） |
| 打印图片（Windows） | `Ctrl+P` |
| 上一张／下一张 | `←` / `→` |
| 缩小／放大 | `-` / `+`（1%–800%） |
| 适应窗口／100% | `0` / `1` |
| 切换全屏 | `F11` |

点击标题栏「… → 设置」，可切换外观（跟随系统、明亮、暗黑），选择界面语言（跟随系统、简体中文、繁體中文、English），或打开 Windows「默认应用」设置。外观和语言偏好会保存。界面语言跟随系统时，更改 Windows 显示语言后请重启应用。安装向导独立跟随 Windows 显示语言。

在「设置 → 关于」中点击「MIT 许可证」，默认浏览器会打开 GitHub 上的[许可原文](https://github.com/DvShu/image-viewer/blob/main/LICENSE)。离线时可以查看程序目录中的 `LICENSE` 文件。

点击「检查更新」可查询较新的 Windows 正式版本。应用仅在点击后检查更新，发布说明按原文显示，下载通过浏览器进行，不会自动安装。

## 从源码构建

Windows 需要 **Rust 1.100 或更新版本**（MSVC 工具链），以及 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载（含 Windows SDK）。其他平台的依赖见 [GPUI Kit 安装文档](https://gpui-kit.com/docs/installation)。

```powershell
cargo run --locked
cargo run --locked -- "D:\Pictures\示例.png"
```

Windows 下如果构建目录被标记为低完整性，直接运行其中的程序可能导致画图等应用启动失败。可将免安装 ZIP 解压到普通用户目录运行，或在普通终端中用 `cargo run --locked --target-dir "$env:LOCALAPPDATA\ImageViewer\target"` 指定构建目录。无需管理员权限。

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
```

## Windows 打包与发布

安装版和免安装版均附带项目的 [MIT 许可证](LICENSE)、[第三方许可说明](THIRD_PARTY_NOTICES.md)及其引用的许可文件。更新依赖后，运行 `python scripts/windows-notices.py` 重新生成 Windows 依赖清单并检查变更。可用 `--check` 校验现有清单。

本地打包需安装 Inno Setup 6.5 或更新版本。在工程根目录执行下列命令，安装包版本从 Cargo 读取：

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
$version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DAppVersion=$version" installer/windows.iss
```

[发布工作流](.github/workflows/release.yml) 由 `vX.Y.Z` 等带注释的版本标签触发，会核对 Cargo 版本、运行测试，并发布安装版与免安装 ZIP。将完整更新说明写入标签注释，GitHub Release 和应用内的更新提示会显示这份说明。具体步骤见[项目发布约定](AGENTS.md)。

## 工程结构

- [`src/main.rs`](src/main.rs)：应用入口和窗口初始化。
- [`src/viewer.rs`](src/viewer.rs)：主界面、设置窗口和输入处理。
- [`src/viewer/`](src/viewer/)：标题栏、底栏、缩略图、幻灯片和预览绘制。
- [`src/shell.rs`](src/shell.rs)：系统文件操作与 Windows 文字识别。
- [`src/catalog.rs`](src/catalog.rs) 和 [`src/picture.rs`](src/picture.rs)：目录浏览和后台图片解码。
- [`src/settings.rs`](src/settings.rs) 和 [`src/i18n.rs`](src/i18n.rs)：用户偏好、主题和界面语言。
- [`src/updates.rs`](src/updates.rs)：GitHub 版本检查和 Windows 下载包选择。
- [`installer/windows.iss`](installer/windows.iss)：Windows 安装包配置。
