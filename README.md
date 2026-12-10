# DanmakuKit

DanmakuKit 是 LiveLoom（万象）生态的共享内核，供主产品 LiveLoom Web、客户端产品 DeskRadio 与未来的 LiveLoom Recorder 共同使用，包含两个独立包。

| 消费方 | 用途 |
| --- | --- |
| LiveLoom Web | 网页前后端、云端录制、检索与分析 |
| DeskRadio | 桌面弹幕、直播音频与视频字幕 |
| LiveLoom Recorder | 跨平台录制节点，可选本地转写 |

| 包 | 路径 | 职责 |
| --- | --- | --- |
| `danmaku-kit` | `crates/danmaku-kit` | 平台无关的弹幕事件模型、Bilibili 协议解析、直播流/关键帧解析 |
| `@danmaku-kit/ui` | `packages/ui` | React 弹幕条目、表情正文、粉丝牌、金额与配色规则、浏览器画面抓帧 |

Rust 包已从 DeskRadio（原 BiliDanmu）抽取事件模型、Bilibili 二进制协议与命令解析，DeskRadio 通过固定 Git 修订接入，LiveLoom 与 LiveLoom Recorder 使用同一份实现。React 包已抽取弹幕展示组件、显示规则、独立样式与直播画面抓帧工具，调用方通过同级目录的本地包接入。

## 目录

```text
DanmakuKit/
├── crates/danmaku-kit/
│   ├── Cargo.toml
│   ├── data/laplace-events.json
│   ├── src/
│   │   ├── lib.rs
│   │   ├── bili/            # 凭据、WBI、buvid、HTTP 客户端、心跳、采样、主机探测
│   │   ├── models/          # B 站接口响应模型
│   │   ├── emoticon.rs      # 表情元信息与聚合
│   │   ├── events.rs        # 扩展事件解析器
│   │   ├── flv_demux.rs     # FLV 解封装取 AAC 帧
│   │   ├── identity.rs      # 消息 ID 与指纹
│   │   ├── timeline.rs      # 时间归一化与覆盖区间
│   │   ├── live.rs
│   │   ├── live_context.rs  # 直播间滚动上下文缓冲
│   │   ├── message.rs
│   │   ├── pb.rs
│   │   ├── protocol.rs
│   │   ├── reference.rs
│   │   ├── stream_proxy.rs  # 本地 HTTP 流代理
│   │   └── util.rs
│   └── tests/
│       ├── event_dictionary.rs
│       ├── event_parsers.rs
│       ├── migrated_api.rs
│       ├── migrated_core.rs
│       └── public_api.rs
├── docs/
│   ├── calibration.md
│   └── reference/
│       ├── README.md
│       ├── bilibili-internal.d.ts
│       └── laplace-event-types.md
├── scripts/
│   ├── build-event-dictionary.mjs
│   └── check-ui-events.mjs
├── packages/ui/
│   ├── package.json
│   ├── tsconfig.json
│   ├── scripts/copy-styles.mjs
│   └── src/
│       ├── index.ts
│       ├── events.ts
│       ├── DanmakuMessageItem.tsx
│       ├── InlineEmotText.tsx
│       ├── MedalBadge.tsx
│       ├── types.ts
│       ├── price-chip.ts
│       ├── display.ts
│       ├── image.tsx
│       ├── live-frame.ts
│       └── styles.css
├── Cargo.toml
├── Cargo.lock
├── package.json
└── package-lock.json
```

## 构建与校验

使用已安装的 Rust/Cargo、Node.js 和 npm。在仓库根目录执行以下命令。

```sh
npm ci
npm run typecheck
npm run build
npm test
cargo check --workspace --locked
cargo build --workspace --locked
cargo test --workspace --locked
# 可选能力需要显式启用 feature
cargo check -p danmaku-kit --features full
cargo test -p danmaku-kit --features full
```

前端构建输出位于 `packages/ui/dist/`，包含 JS、类型声明、独立 CSS 与许可文本。包使用 ESM，React 19 与 React DOM 19 作为 peer dependency，由调用方提供。`npm test` 使用 Node 内置测试运行器验证金额、配色、表情、图片适配和条目显示契约。Rust 构建输出位于根目录 `target/`。

## 参考字典与契约校准

`docs/reference/` 收录上游 LAPLACE Chat SDK 的事件类型文档与 B 站原始 payload 类型，作为写解析器时的字段字典；`docs/calibration.md` 记录 `DanmakuEvent` 与上游标准化事件的逐字段差异。

上游 39 个事件中 33 个已移植（其余 6 个是不参与解析的内部容器类型），覆盖弹幕、礼物、SC、SC 删除、上舰、点赞、进场、撤回、房管、禁言、在线榜、红包、天选、开播/下播以及开放平台全套事件。

解析器源码里的每个 `event_type` 都必须登记在字典中，`crates/danmaku-kit/tests/event_dictionary.rs` 会在 `cargo test` 时校验这一点，防止新增命令却漏登记覆盖状态。更新字典：

```sh
npm run dictionary
```

Rust 侧通过 `danmaku_kit::reference` 只读查询字典，例如 `event_type_of("Gift")`、`events_for_command("SEND_GIFT")`、`unimplemented_events()`。该模块只描述契约，不参与解析。

### 时间与事件标识契约

跨端交互必须用同一套时间单位和同一套消息 ID：

| 场景 | 单位 / 规则 | 入口 |
| --- | --- | --- |
| `DanmakuEvent::timestamp` | Unix **秒** | 解析器产出 |
| 录制覆盖、归档事件 | Unix **毫秒** | `timeline::to_unix_millis` / `secs_to_millis` |
| 覆盖区间 | 半开 `[start_ms, end_ms)` | `timeline::Interval` |
| 区间并集 | 排序后合并重叠与相邻 | `timeline::merge_intervals` |
| 缺口 | 观察窗口 − 覆盖并集 | `timeline::gaps_in_window` |
| 心跳证据 | 间隔 ≤ 65s 才计入覆盖 | `timeline::CoverageTracker` |
| 消息 ID | 原生 ID 优先，否则指纹 | `identity::message_id` |
| 指纹 | `(schema, room, ts_ms, author, text)` 的 SHA-256 | `identity::fingerprint_payload` |
| 去重 | 同 ID 同内容丢弃，不同内容冲突 | `identity::DedupWindow` |

`to_unix_millis` 按数量级识别秒 / 毫秒 / 微秒 / 纳秒，超出 2009–9999 年范围返回 `None`。指纹 schema 为 `danmaku-v1`，参与字段或顺序变化时必须升版本，否则同一场次新旧节点生成的 ID 不一致。

前端的 `@danmaku-kit/ui/display` 提供固定上海时区的 `formatArchiveDay` / `formatArchiveTime` / `formatArchiveDateTime`，归档按开播日期分组时使用，与观众本地时区无关。

跨语言一致性由 `packages/ui/tests/contract-parity.test.mjs` 校验：同一输入下 TS 与 Rust 必须得到逐字节相同的消息 ID 和毫秒值。

### 前端事件契约

`packages/ui/src/events.ts` 是同一份事件类型契约的 TypeScript 版本，供接收端使用：

- `DanmakuEventType`：与 `DanmakuEvent::event_type` 一一对应的 33 个类型
- `EVENT_KINDS`：运行时枚举
- `eventCategory(type)`：`chat` / `gift` / `activity` 三类，对应弹幕栏、礼物栏、活动栏
- `isGiftEvent`、`isActivityEvent`、`isSessionMarker`、`isBlockable`、`isSuperChat`
- `isDanmakuEventType`：运行时收窄

`DanmakuMessage` 上同时补齐了 Rust 侧 `EventExtra` 的各事件专属字段（`scIds`、`mods`、`rewardName`、`rankType` 等），前端消费新事件时不需要再自定义类型。

前端类型与 Rust 字典的一致性由 `npm run check:events` 校验，`npm run dictionary` 会顺带执行：Rust 侧新增事件而前端漏改时直接报错。

```sh
npm run check:events
# events.ts 与 Rust 字典一致：33 个事件类型
```

## B 站接入工具

除事件解析外，`danmaku-kit` 还包含从 DeskRadio 抽取的 B 站通用能力，供客户端与服务端共用：

| 模块 | 内容 |
| --- | --- |
| `bili::credential` | Cookie 解析、`csrf()`、`cookie_header()`、发送前校验、匿名凭据 |
| `bili::wbi` | WBI 签名（`mixin_key`、`sign_wbi`）、key 缓存与 URL 提取 |
| `bili::buvid` | buvid3/buvid4 生成与补全 |
| `bili`（根） | `APPKEY`、`APPSECRET`、`py_quote_plus`、`sign_params_sorted`、`unix_secs` |
| `models` | 房间、视频、礼物、账号、直播流的响应模型（Serde camelCase） |
| `live_context` | 弹幕/礼物/活动/字幕的环形缓冲，含去重、搜索、聚合与会话时长 |
| `emoticon` | 表情元信息、纯 emoji 判定、表情弹幕聚合 |
| `flv_demux` | FLV 解封装，提取 AAC 帧并补 ADTS 头 |
| `timeline` | 时间单位归一化（秒/毫秒/微秒/纳秒 → 毫秒）、覆盖区间并集、缺口计算、心跳证据累积 |
| `identity` | 事件消息 ID、原生 ID 内嵌规则、无 ID 时的指纹生成、去重窗口 |

### Feature 开关

基础模块始终编译；涉及网络与较重依赖的能力按 feature 门控，默认不引入：

| Feature | 内容 | 依赖 |
| --- | --- | --- |
| （默认） | 事件模型与解析、`bili` 凭据/WBI/buvid、`models`、`live_context`、`emoticon`、`flv_demux` | `serde`、`md-5`、`rand`、`base64` |
| `bili-api` | `BiliApiClient`：房间、视频、字幕、评论、收藏、礼物、发弹幕、点赞等 35 个接口 | `reqwest`、`regex`、`url`、`chrono` |
| `bili-live` | 直播心跳（Web + 移动端，含固定哈希链签名） | `indexmap`、`native-tls`、`sha2`、`sha3`、`blake2` |
| `bili-ws` | 弹幕主机并发探测与一次性只读采样连接 | `tokio-tungstenite`、`futures-util` |
| `stream-proxy` | 本地 HTTP 流代理（音频 / 点播 / 直播三路，可按需转发给 STT） | `hyper`、`hyper-util`、`http-body-util` |
| `video-danmaku` | 视频弹幕 protobuf 分段解码 | `prost` |
| `full` | 以上全部 | — |

```toml
# 只要事件解析
danmaku-kit = { git = "https://github.com/sfqy211/DanmakuKit.git" }
# 需要 B 站接口
danmaku-kit = { git = "...", features = ["bili-api"] }
```

这些模块都不依赖 Tauri；应用层能力（窗口、IPC、数据库）仍由各消费方承接。


```sh
npm pack --workspace @danmaku-kit/ui --dry-run
```

该命令会先构建前端包，再检查包内容。移除 `--dry-run` 可生成供其他项目安装的 `.tgz` 文件。

## 应用引用

### 发布与升级

两个包发布到公共仓库：

| 包 | 注册表 | 安装 |
| --- | --- | --- |
| `danmaku-kit` | crates.io | `cargo add danmaku-kit --features full` |
| `@danmaku-kit/ui` | npm | `npm install @danmaku-kit/ui` |

API 尚未稳定，消费方**用精确版本锁定**，不写 `^`：

```toml
# DeskRadio / LiveLoom Recorder 的 Cargo.toml
danmaku-kit = { version = "=0.1.0", features = ["full"] }
```

```json
// DeskRadio 的 package.json
"@danmaku-kit/ui": "0.1.0"
```

升级时只改版本号，然后：

```sh
cargo update -p danmaku-kit --precise 0.1.1
npm install @danmaku-kit/ui@0.1.1
```

发布新版本：

```sh
./scripts/publish.sh --version 0.1.1          # 真正发布
./scripts/publish.sh --version 0.1.1 --dry-run # 只校验不发布
```

脚本会：检查工作区与登录状态 → 改两个包版本 → 跑全部测试 → `cargo package` 与 `npm pack` 预演 → 发布 → 提交版本号并打 tag。

首次使用前需要 `cargo login` 与 `npm login`（npm 账号需拥有 `@danmaku-kit` scope）。

### 本地联调

需要同时改公共库和客户端时，用 Cargo 的 `patch` 指向本地源码，避免发布中间版本：

将两个仓库放在同级目录。从客户端的 `src-tauri/` 运行以下 PowerShell 命令，让 Cargo 使用本地公共源码，并将联调锁文件保存在被忽略的构建目录中。该锁文件配置需要 Cargo 1.97 及以上版本。

```powershell
New-Item -ItemType Directory -Force 'target/local-core' | Out-Null
Copy-Item -LiteralPath 'Cargo.lock' -Destination 'target/local-core/Cargo.lock'
cargo check `
  --config "patch.'https://github.com/sfqy211/DanmakuKit.git'.danmaku-kit.path='../../DanmakuKit/crates/danmaku-kit'" `
  --config "resolver.lockfile-path='target/local-core/Cargo.lock'"
```

同样的两个 `--config` 参数可用于 `cargo test --lib`。日常直接执行 Cargo 命令时会使用 crates.io 上的已发布版本。

### Rust API

- `danmaku_kit::{DanmakuEvent, Medal}` 及 `danmaku_kit::message` 提供共享事件类型，保留客户端现有 Serde 字段、事件名称与金额语义，消息时间统一为 Unix 秒。
- `protocol::{PacketHeader, ParsedPacket}`、`HEADER_SIZE` 和 `OP_*` 常量提供 Bilibili 包头与解包结果。
- `protocol::{auth_packet, heartbeat_packet, make_packet, decode_packets}` 负责二进制封包、解包及 Brotli/Zlib 压缩载荷。
- `protocol::{parse_danmaku_command, parse_danmaku_events}` 负责命令转事件。调用 `parse_danmaku_events` 可保留 `SEND_GIFT_V2` 一条消息产生多件礼物的结果。
- `protocol::parse_live_status` 供调用方完成房间筛选后构造开播/下播系统事件。

解析覆盖现有 `DANMU_MSG`、`SEND_GIFT`、`SEND_GIFT_V2`、`INTERACT_WORD`、`INTERACT_WORD_V2`、普通与日语 SC、`GUARD_BUY`、`LIVE`、`PREPARING` 及点赞命令。Protobuf 解码作为包内实现维护，保留原解析行为与测试样本来源说明。

客户端的 `models::message` 和 `bili::protocol` 保留薄重导出，现有调用路径直接使用共享实现。WebSocket 生命周期、房间筛选、SC 去重及 Tauri 事件广播继续由客户端承接。

### React 包

先从本公共仓库检出调用方固定的源码修订，完成 `npm ci` 和 `npm run build`，再在 React 应用目录安装前端包。

```sh
npm install ../DanmakuKit/packages/ui
```

本地目录依赖使用链接，共同开发时在公共仓库重新构建即可更新产物。包也可通过 `npm pack` 生成的 `.tgz` 安装，后续再配置包发布。

```ts
import "@danmaku-kit/ui";
import "@danmaku-kit/ui/styles.css";
```

公共 API 包括以下组件和规则。

- `DanmakuMessageItem` 展示普通弹幕、纯表情、礼物、SC、舰长、活动及开播/下播标记。
- `InlineEmotText` 与 `isEmoticonOnlyContent` 保留最长表情 token 优先、原始图片尺寸以及 image/text/hidden 三种展示模式。
- `MedalBadge` 保留七档等级色、未点亮状态与字号缩放。
- `DanmakuMessage`、`Medal`、`InlineEmoticon`、`BigEmoticonOptions`、`PriceColors` 等类型保留客户端现有字段。
- `formatMessagePrice`、`resolveMessageAccent`、`normalizePriceColors`、`DEFAULT_PRICE_COLORS` 和 `PRICE_TIERS` 保留 SC 人民币、礼物/舰长金瓜子单价乘数量以及旧配色补全规则。
- `formatTimestamp`、`formatDateTime` 和 `parseBubbleColor` 保留本地时间格式与 Android AARRGGBB 到 CSS 颜色的转换。

金额规则可从 `@danmaku-kit/ui/price-chip` 单独导入，时间与气泡规则可从 `@danmaku-kit/ui/display` 导入，类型可从 `@danmaku-kit/ui/types` 导入。

`DanmakuMessageItem` 通过 `appearance` 接收显示配置，字段沿用客户端的 `showMedal`、各项 `hide*`、`emoticonStyle`、`plainPriceMessages` 和 `priceColors`。图片能力通过 `imageComponent` 与 `resolveImageUrl` 注入，`persistent` 仍按原始 URL 的缓存集合判断。默认图片实现使用浏览器 `<img>`。荣耀等级图标沿用 `wealth-level://<level>` 标识，宿主通过图片组件或 URL 解析回调映射到自己的资源。

`onMention`、`onBlockUser`、`onOpenUrl` 和 `onCopy` 将操作交给调用方。屏蔽菜单项在提供 `onBlockUser` 时显示。默认打开链接与复制使用浏览器能力，右键菜单支持键盘打开、方向键导航和 Escape 关闭。

样式通过 `@danmaku-kit/ui/styles.css` 显式导入，所有选择器限定在组件类名内。主题默认跟随 `.dark`，也可为条目传入 `theme="light"` 或 `theme="dark"`。调用方可在文档根层设置成对的 `--danmaku-text-light/dark`、`--danmaku-muted-light/dark`、`--danmaku-menu-bg-light/dark` 等变量。隐藏用户等级颜色时，用户名使用宿主 `--ink`，缺省时回退主题正文色。`--sc-accent` 与 `--bubble-*` 继续承接逐条配色。字体由容器继承，`fontSize` 控制文字与标记缩放。

DeskRadio 注入原有 `ProxiedImage`、Tauri opener 和屏蔽持久化回调，设置对象与数据库字段保持现有契约。Vite 对 `react` 和 `react-dom` 配置去重，以支持本地链接包。

DeskRadio 前端依赖为 `file:../DanmakuKit/packages/ui`，typecheck、renderer build 和 renderer dev 入口会先构建共享包。本地和云端都使用同级目录布局，公共源码修订与客户端 Rust 依赖的固定修订保持一致。LiveLoom 与 LiveLoom Recorder 复用同一 React 包，文档站独立构建。

## 后续抽取

LiveLoom 的录制与摄入契约是下一阶段的主要依据：事件标识、时间单位、金额语义与场次文件格式先在网站侧定稿，再回到本仓库补充可复用的解析与客户端能力。Tauri 事件、窗口、凭据、网络连接管理和数据库服务仍由各应用层承接。

React 侧后续可继续抽取其他两个消费方都需要的展示模块。应用状态、路由、图片代理与桌面能力由调用方接入，公共样式按组件范围组织。

## 许可与来源

本仓库保留 DeskRadio（原 BiliDanmu）的 AGPLv3 许可、上游 MIT 与 CC BY-NC 4.0 来源及原有声明，完整文本见 `LICENSE`、`LICENSES/` 和 `THIRD_PARTY_NOTICES.md`。
