# AGENTS.md

- 仓库名与本地目录为 `DanmakuKit`；npm 包 `@danmaku-kit/ui` 与 Rust crate `danmaku-kit` 保留技术名称。
- Rust workspace 位于根目录，库包为 `crates/danmaku-kit`。
- npm workspace 位于根目录，React 包为 `packages/ui`。
- 安装依赖使用 `npm ci`。
- 修改后运行 `npm run typecheck`、`npm run build`、`npm test`、`cargo check --workspace --locked`、`cargo build --workspace --locked` 和 `cargo test --workspace --locked`。
- 修改导出或打包配置后，运行 `npm pack --workspace @danmaku-kit/ui --dry-run` 并检查产物。
- 业务抽取以 DeskRadio、LiveLoom、LiveLoom Recorder 与 LiveLoom Docs 的实际契约为依据，保留历史数据兼容。
- Rust 库保持平台无关，应用集成能力通过调用方适配。React 组件通过 props 接收应用数据与回调。
- 仅在用户当前消息明确要求时执行 `git commit`，采用中文描述的 conventional commit 单行主题。
