# 来源与许可声明

## BiliDanmu

`crates/danmaku-kit/src/message.rs`、`protocol.rs` 与相关测试从 sfqy211 维护的 DeskRadio（原 BiliDanmu）抽取，保留原有字段、解析行为和来源注释。根目录 `LICENSE` 原样保留其 GNU Affero General Public License v3.0 全文。

`packages/ui` 的弹幕条目、表情正文、粉丝牌、金额及显示规则同样从 DeskRadio（原 BiliDanmu）抽取，图片、设置与桌面操作通过参数解耦。前端包构建产物携带该许可全文。

[DeskRadio](https://github.com/sfqy211/DeskRadio)

## JLiverTool

`crates/danmaku-kit/src/pb.rs` 的实现参考 JLiverTool，`protocol.rs` 中 `SEND_GIFT_V2` 的 `SAMPLE_PB` 测试样本也来自该项目。原始版权为 `Copyright (c) 2021-2023 Xinrea`，MIT 许可全文保留在 `LICENSES/JLiverTool-MIT.txt`。

[JLiverTool](https://github.com/Xinrea/JLiverTool)

## bilibili-API-collect

协议字段参考以及 `protocol.rs` 中 `parse_super_chat_jpn_variant` 的日语 SC 测试样本来自 bilibili-API-collect。原项目采用 Creative Commons Attribution-NonCommercial 4.0 International，许可全文保留在 `LICENSES/CC-BY-NC-4.0.txt`。样本随解析测试迁移，源文件中的来源说明予以保留。

BiliDanmu 原 README 的相关声明原样保留如下。

> `bilibili-API-collect` 采用 CC BY-NC 4.0 许可（禁止商业使用），本项目的 B 站 API 文档参考自该项目，同样禁止将本项目用于商业用途。

[bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect) · [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/)

`SEND_GIFT_V2` 字段说明还保留了对 sjh8130/bili_danmaku 的原始参考注释。

## LAPLACE Chat SDK

`docs/reference/laplace-event-types.md` 是 <https://chat.laplace.live/event-types/> 的离线存档，`docs/reference/bilibili-internal.d.ts` 取自 `@laplace.live/internal` 1.3.42 的 `namespaces/bilibili.d.ts`。两者版权归 Copyright 2026 LAPLACE Live LLC 所有，均采用 Apache License 2.0；上游随包附带的版权与许可声明保留在 `LICENSES/Laplace-NOTICE.txt`。

这些文件只作为字段字典与契约参考随仓库分发，不参与编译，也不构成对上游实现的复用。`crates/danmaku-kit/src/reference.rs` 与 `data/laplace-events.json` 是本地生成的索引，不含上游代码。

`crates/danmaku-kit/src/events.rs` 与 `src/util.rs` 中的解析逻辑与工具函数按上游 `@laplace.live/chat-sdk` 的 `dist/parsers/` 与 `dist/utils/` 移植（Apache-2.0），字段语义、匿名 uid 哈希与时长分档保持一致；本地实现改写为 Rust，并按本仓库的 `DanmakuEvent` 契约统一时间单位与事件命名。

[LAPLACE Chat SDK](https://www.npmjs.com/package/@laplace.live/chat-sdk) · [event-types](https://chat.laplace.live/event-types/) · [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0)

## DeskRadio 通用能力抽取

`crates/danmaku-kit/src/bili/`（`credential.rs`、`wbi.rs`、`buvid.rs`）、`src/models/`、`src/live_context.rs`、`src/emoticon.rs` 与 `src/flv_demux.rs` 从 sfqy211 维护的 DeskRadio 抽取，保留原有字段、解析行为与测试。源文件中的 `crate::bili::*`、`crate::models::*` 路径在抽取后保持原样，`chrono` 依赖改为标准库实现以避免给共享内核增加依赖。

`models/settings.rs` 与 `locale.rs` 属于客户端配置，依赖 Tauri，未抽取。

[DeskRadio](https://github.com/sfqy211/DeskRadio)

### 第二批抽取（B 站接口层）

`crates/danmaku-kit/src/bili/api.rs`（`BiliApiClient`）、`heartbeat.rs`、`room_sample.rs`、`video_danmaku.rs` 与 `src/stream_proxy.rs` 同样从 DeskRadio 抽取，保留原有的请求路径、参数签名与响应解析逻辑。

按依赖强度拆成 Cargo feature（`bili-api` / `bili-live` / `bili-ws` / `stream-proxy` / `video-danmaku`），默认不引入 `reqwest`、`hyper`、`native-tls` 等重量级依赖。

抽取时做的调整：
- `select_best_danmu_host` 从 `ws_client.rs` 移到 `bili/ws.rs`，去掉对 mock 分支的依赖
- `PipelineMessage` 原本定义在 `stt/pipeline.rs`，现由 `stream_proxy` 自行声明，避免共享内核依赖 STT 原生库
- `api.rs` 中的 `danmaku_kit::` 自引用改为 `crate::`
- 未迁移 `bili/ws_client.rs` 与 `bili/mock.rs`：前者含 Tauri 的 AppHandle/事件分发，后者是客户端专用调试设施
