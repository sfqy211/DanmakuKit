# @danmaku-kit/ui

平台无关的 React 弹幕展示组件与显示规则，从 DeskRadio 抽取，LiveLoom 生态共用。

- 不依赖 Tauri / Electron，纯 React；`display` / `price-chip` 等规则函数在 Node 与浏览器均可直接调用
- 组件只做展示与规则计算，网络与状态由调用方持有
- `captureLiveFrame` 依赖 DOM，仅在浏览器环境可用
- 与 Rust 侧 `danmaku-kit` 的事件指纹、时间分档实现逐字节对齐

## 安装

```bash
npm i @danmaku-kit/ui react react-dom
```

`react` / `react-dom` 为 peer 依赖（`^19.0.0`），由宿主应用提供。

## 使用

```tsx
import { DanmakuMessageItem } from "@danmaku-kit/ui";
import "@danmaku-kit/ui/styles.css";

<DanmakuMessageItem item={message} fontSize={16} />
```

## 导出

| 入口 | 内容 |
| --- | --- |
| `@danmaku-kit/ui` | 全部组件、类型与工具函数 |
| `@danmaku-kit/ui/styles.css` | 组件样式，需自行引入 |
| `@danmaku-kit/ui/price-chip` | 金额分档、付费等级配色与金额文本 |
| `@danmaku-kit/ui/display` | 时间格式化、气泡配色、显示规则等纯函数 |
| `@danmaku-kit/ui/types` | 弹幕消息、粉丝牌、表情等类型定义 |
| `@danmaku-kit/ui/events` | 事件分类、栏目归属与运行时收窄 |

主要组件：

- `DanmakuMessageItem` — 单条弹幕，含粉丝牌、等级、金额与正文
- `InlineEmotText` — 表情正文渲染，支持图片适配器与纯文本降级
- `MedalBadge` — 粉丝牌徽章
- `captureLiveFrame` — 从 mpegts 播放器抓取直播画面帧

## 许可

AGPL-3.0-or-later。第三方资源与许可见随包 `THIRD_PARTY_NOTICES.md` 与 `LICENSES/`。
