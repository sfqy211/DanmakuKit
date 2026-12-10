// 校验前端事件契约与 Rust 侧字典一致。
//
// 用法：node scripts/check-ui-events.mjs
//
// 事实来源是 crates/danmaku-kit/data/laplace-events.json（由
// build-event-dictionary.mjs 从上游文档生成）。前端 packages/ui/src/events.ts
// 的 EVENT_KINDS 必须与之一致，否则解析器新增事件而 UI 没跟上时前端会静默丢弃。

import { readFile } from 'node:fs/promises'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const dictionaryPath = join(root, 'crates/danmaku-kit/data/laplace-events.json')
const eventsPath = join(root, 'packages/ui/src/events.ts')

const dictionary = JSON.parse(await readFile(dictionaryPath, 'utf8'))
const rustTypes = new Set(dictionary.danmakuKit.covered.map((entry) => entry.danmakuKit))

const source = await readFile(eventsPath, 'utf8')
const kindsBlock = source.match(/export const EVENT_KINDS = \[([\s\S]*?)\] as const/)
if (!kindsBlock) {
  console.error('无法在 packages/ui/src/events.ts 中找到 EVENT_KINDS 数组')
  process.exit(1)
}
const uiTypes = new Set([...kindsBlock[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]))

const missingInUi = [...rustTypes].filter((type) => !uiTypes.has(type)).sort()
const extraInUi = [...uiTypes].filter((type) => !rustTypes.has(type)).sort()

if (missingInUi.length || extraInUi.length) {
  if (missingInUi.length) {
    console.error(`前端缺少以下事件类型：${missingInUi.join(', ')}`)
  }
  if (extraInUi.length) {
    console.error(`前端多出以下事件类型（字典中没有）：${extraInUi.join(', ')}`)
  }
  process.exit(1)
}

console.log(`events.ts 与 Rust 字典一致：${uiTypes.size} 个事件类型`)
