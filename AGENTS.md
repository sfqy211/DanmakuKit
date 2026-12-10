# AGENTS.md

- 仓库名与本地目录为 `DanmakuKit`；npm 包 `@danmaku-kit/ui` 与 Rust crate `danmaku-kit` 保留技术名称。
- Rust workspace 位于根目录，库包为 `crates/danmaku-kit`。
- npm workspace 位于根目录，React 包为 `packages/ui`。
- 安装依赖使用 `npm ci`。
- 修改后运行 `cargo fmt --all` 与 `cargo fmt --all -- --check`。CI 会校验格式，未格式化的提交会直接失败。
- 修改后运行 `npm run typecheck`、`npm run build`、`npm test`、`cargo check --workspace --locked`、`cargo build --workspace --locked` 和 `cargo test --workspace --locked`。
- 修改导出或打包配置后，运行 `npm pack --workspace @danmaku-kit/ui --dry-run` 并检查产物。
- 业务抽取以 DeskRadio、LiveLoom 与 LiveLoom Recorder 的实际契约为依据，保留历史数据兼容。
- Rust 库保持平台无关，应用集成能力通过调用方适配。React 组件通过 props 接收应用数据与回调。
- 仅在用户当前消息明确要求时执行 `git commit`，采用中文描述的 conventional commit 单行主题。

## 发布

- 发布到 crates.io 与 npm 用 `./scripts/publish.sh --version x.y.z`；只发 Rust 包加 `--crate-only`；验证流程用 `--dry-run`。
- 发布前必须 `cargo login`，且 crates.io 账号已验证邮箱，否则返回 `400 Bad Request: A verified email address is required`。
- 新版本在镜像源上存在同步延迟：`rsproxy.cn` 几分钟，`mirrors.ustc.edu.cn` 可能数小时。消费方报 `no matching package` 时先确认镜像是否收录。
- 发布脚本会跑全部测试、打包预演、提交版本号并打 tag；不需要手工改版本或推送 tag。
- 消费方按精确版本锁定（`version = "=x.y.z"`），不用 `^`。升级方式见 [发布与升级文档](https://sfqy211.github.io/LiveLoom-Docs/danmaku-kit/release/)。
