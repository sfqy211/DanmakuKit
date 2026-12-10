# danmaku-kit

B 站直播事件解析与接入工具。可桌面、可服务端，不依赖 Tauri 或任何 UI 框架。

完整文档见 [仓库 README](https://github.com/sfqy211/DanmakuKit#readme)。

## 模块

| 模块 | 内容 |
| --- | --- |
| `protocol` | 二进制封包编解码、brotli/zlib 解压、认证与心跳包 |
| `events` | 33 种事件解析器，含开放平台与 V2 protobuf |
| `message` | `DanmakuEvent` / `EventExtra` 事件契约 |
| `pb` | protobuf wire 解码器 |
| `timeline` | 时间单位归一化、覆盖区间、缺口计算 |
| `identity` | 消息 ID 与指纹、去重 |
| `live` | 直播流地址与关键帧解析 |
| `stream_proxy` | 本地 HTTP 流代理（feature `stream-proxy`） |
| `bili` | 凭据、WBI、buvid、API 客户端（feature 门控） |
| `models` | B 站接口响应模型 |
| `live_context` | 直播间滚动上下文缓冲 |
| `emoticon` | 表情元信息与聚合 |
| `flv_demux` | FLV 解封装取 AAC 帧 |
| `reference` | 上游事件字典查询 |

## Features

默认只有事件解析与纯逻辑模块；网络与重依赖按需开启：

```toml
danmaku-kit = { version = "0.1", features = ["bili-api"] }
```

- `bili-api` — B 站 HTTP 接口客户端
- `bili-live` — 直播心跳
- `bili-ws` — 弹幕主机探测与采样连接
- `stream-proxy` — 本地流代理
- `video-danmaku` — 视频弹幕 protobuf
- `full` — 全部

## 许可

AGPL-3.0-or-later。完整文本见仓库根目录 `LICENSE`。
