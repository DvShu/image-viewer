# 项目发布约定

使用 `git-release` 技能处理「发布版本: x.y.z」。发布到 GitHub Release，不发布到 crates.io。

1. 确认并同步 GitHub `origin` 的默认分支；如果仓库、远程或发布分支尚未配置，先向用户确认，不自行创建发布目标。以已发布标签为基线，确认待发布版本尚未使用。
2. 将请求版本写入根目录 `Cargo.toml` 的 `[package].version`。同步根目录 `Cargo.lock` 中 `image-viewer` 自身的版本条目（该条目没有 `source`），不顺带升级第三方依赖。未显式指定版本时按 `git-release` 的规则推断。
3. 按本次净差异撰写 `release-notes/v<版本号>.md`，写面向使用者的更新内容，不凭空添加功能或修复。
4. 执行 `cargo fmt --all -- --check`、`cargo check --locked --all-targets` 和 `cargo test --locked`。提交版本文件、发布说明与其他确认属于本次发布的改动，再给该提交打带注释的 `v<版本号>` 标签。分支与标签尽可能一并推送。
5. 由 `.github/workflows/release.yml` 构建并创建 Release；不要手动重复创建。核对 Release 说明、`image-viewer-v<版本号>-windows-x64-setup.exe` 和 `image-viewer-v<版本号>-windows-x64.zip` 均已发布。保留 ZIP 以兼容旧版检查更新。
