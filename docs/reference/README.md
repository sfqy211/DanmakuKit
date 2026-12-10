# 参考字典

本目录收录上游公开的类型契约，作为 `danmaku-kit` 的**字段字典**使用：解析器写之前先查这里，写完再用这里的定义校准。代码不从这里编译，运行时也不依赖这些文件。

| 文件 | 来源 | 许可 | 用途 |
| --- | --- | --- | --- |
| `laplace-event-types.md` | <https://chat.laplace.live/event-types/>（`@laplace.live/chat-sdk` 1.0.1） | Apache-2.0 | 39 个标准化事件的 `type` 判别值、字段名、字段类型与语义注释 |
| `bilibili-internal.d.ts` | `@laplace.live/internal` 1.3.42 的 `namespaces/bilibili.d.ts` | Apache-2.0 | B 站 WS 原始 payload、开放平台事件、HTTP 接口的全量字段定义 |
| `LICENSE-laplace-internal.txt` | `@laplace.live/internal` | Apache-2.0 | 上表的许可全文 |

原始副本在上游更新前保持不动；需要更新时重新抓取并整文件替换，不要手工编辑。

## 两份字典的分工

- **`laplace-event-types.md`** 描述"解析后应该长什么样"：一个 `DANMU_MSG` 最终会变成 `Message` 的哪些字段、`type` 该是什么值、时间单位是秒还是毫秒。校准 `DanmakuEvent` 和 UI 消费方看这份。
- **`bilibili-internal.d.ts`** 描述"解析前拿到的原始数据长什么样"：`info[0][9]` 是什么、`SEND_GIFT.data` 有哪些键、`LIVE_OPEN_PLATFORM_DM` 的嵌套结构。写 `protocol.rs` 的取值路径时查这份。

## 机器可读版本

`crates/danmaku-kit/data/laplace-events.json` 由 `scripts/build-event-dictionary.mjs` 从 `laplace-event-types.md` 生成，记录每个事件的 `type`、对应 cmd、字段列表，以及它是否已经在 `danmaku-kit` 里有实现。改完解析器后重新生成即可看到覆盖变化：

```sh
node scripts/build-event-dictionary.mjs
```

## 边界

- 字段名以本仓库的 `DanmakuEvent` 契约为准。上游命名（如 `message` / `origin` / `timestampNormalized`）只作参考，不直接照搬；两者有差异是正常的，差异本身要在校准表里记录原因。
- 上游是编译产物（`@laplace.live/chat-sdk` 的源码仓库未公开），这里只引用类型与文档，不复制其实现代码。
