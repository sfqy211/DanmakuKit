// 从 docs/reference/laplace-event-types.md 生成机器可读的事件字典。
//
// 用法：node scripts/build-event-dictionary.mjs
// 输出：crates/danmaku-kit/data/laplace-events.json
//
// 字典只保存 LAPLACE Chat SDK 的公开类型契约（事件名、type 判别值、
// 对应 B 站 cmd、字段名与类型），用于校准 danmaku-kit 自己的解析器。

import { readFile, writeFile, mkdir } from 'node:fs/promises'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const sourcePath = join(root, 'docs/reference/laplace-event-types.md')
const outputPath = join(root, 'crates/danmaku-kit/data/laplace-events.json')

/** 事件名 → danmaku-kit 当前事件类型；null 表示尚未实现。 */
const danmakuKitMapping = {
  Message: 'danmaku',
  Interaction: 'entry',
  Gift: 'gift',
  Toast: 'guard',
  LikeClick: 'like',
  LiveStart: 'live',
  LiveEnd: 'preparing',
  SuperChat: 'superChat',
  SuperChatDelete: 'superChatDelete',
  RecallDanmaku: 'recall',
  LikesUpdate: 'likes',
  OnlineUpdate: 'online',
  OnlineRankUpdate: 'onlineRank',
  WatchedUpdate: 'watched',
  RoomMetaUpdate: 'roomMeta',
  RoomNameUpdate: 'roomName',
  RoomMuteOn: 'roomMuteOn',
  RoomMuteOff: 'roomMuteOff',
  UserBlock: 'userBlock',
  LiveWarning: 'liveWarning',
  LiveCutoff: 'liveCutoff',
  System: 'system',
  Notice: 'notice',
  EntryEffect: 'entryEffect',
  EffectMessage: 'effectMessage',
  Mvp: 'mvp',
  ModAssign: 'modAssign',
  ModRevoke: 'modRevoke',
  ModList: 'modList',
  LotteryStart: 'lotteryStart',
  LotteryResult: 'lotteryResult',
  RedEnvelopeStart: 'redEnvelopeStart',
  RedEnvelopeResult: 'redEnvelopeResult'
}

/**
 * 不打算映射的上游内部类型：它们是容器/内部模型，不是 WS 命令，
 * 或属于 LAPLACE 内部使用（System 已单独映射为 system）。
 */
const intentionallyUnmapped = new Set(['OnlineRankV3', 'OnlineRankV3_OnlineList', 'OnlineRankV3_OnlineList_UInfo', 'OnlineRankV3_OnlineList_UInfo_Base', 'OnlineRankV3_OnlineList_UInfo_Guard', 'UInfoAnon'])

/** 从 See 段落提取 B 站原始 cmd。 */
function extractCommands(section) {
  const commands = new Set()
  const patterns = [
    /BilibiliInternal\.(?:WebSocket\.(?:Prod|OpenPlatform)|HTTPS[.\w]*)\.([A-Z][A-Z0-9_]+)/g,
    /LaplaceInternal\.WebSocket\.Prod\.([A-Z][A-Z0-9_]+)/g
  ]
  for (const pattern of patterns) {
    for (const match of section.matchAll(pattern)) commands.add(match[1])
  }
  // room_admin_entrance 等小写 cmd 在 See 文本里以纯文本出现
  for (const match of section.matchAll(/\b(room_admin_entrance|room_admin_revoke)\b/g)) {
    commands.add(match[1])
  }
  return [...commands]
}

/** 解析 ```ts 代码块，按花括号深度提取顶层字段。 */
function extractSignature(section) {
  const fence = section.match(/```ts\n([\s\S]*?)```/)
  return fence ? fence[1] : ''
}

function parseFields(signature) {
  const fields = []
  let depth = 0
  for (const rawLine of signature.split('\n')) {
    const line = rawLine.trim()
    if (!line) continue
    const isField = depth === 1 ? line.match(/^([A-Za-z_$][\w$]*)(\?)?:\s*(.+)$/) : null
    if (isField) {
      const [, name, optional, rest] = isField
      let type = rest.replace(/;\s*$/, '').trim()
      // 内联对象类型在 Markdown 转换时被拆行，去掉未闭合的括号部分
      if (type.endsWith('{')) type = '{ … }'
      fields.push({ name, optional: Boolean(optional), type })
    }
    for (const char of line) {
      if (char === '{') depth += 1
      else if (char === '}') depth = Math.max(0, depth - 1)
    }
  }
  return fields
}

function parseTypeAlias(signature) {
  const match = signature.match(/^(\w+):\s*([\s\S]*)$/)
  return match ? { name: match[1], type: match[2].replace(/\s+/g, ' ').trim() } : null
}

function parseSections(markdown) {
  const sections = []
  const lines = markdown.split(/\r?\n/)
  let current = null
  for (const line of lines) {
    const heading = line.match(/^# (Interface|Type Alias) (.+)$/)
    if (heading) {
      current = { kind: heading[1], name: heading[2], body: [] }
      sections.push(current)
      continue
    }
    if (current) current.body.push(line)
  }
  return sections
}

const markdown = await readFile(sourcePath, 'utf8')
const sections = parseSections(markdown)

const events = []
const types = []
for (const section of sections) {
  const body = section.body.join('\n')
  const signature = extractSignature(body)
  const commands = extractCommands(body)

  if (section.kind === 'Type Alias') {
    const alias = parseTypeAlias(signature)
    if (alias) types.push({ name: alias.name, type: alias.type })
    continue
  }

  const discriminator = signature.match(/type:\s*"([^"]+)"/)
  events.push({
    name: section.name,
    type: discriminator ? discriminator[1] : null,
    commands,
    fields: parseFields(signature),
    danmakuKit: danmakuKitMapping[section.name] ?? null
  })
}

const covered = events.filter((event) => event.danmakuKit)
const missing = [
  ...new Set(
    events
      .filter((event) => !event.danmakuKit && !intentionallyUnmapped.has(event.name))
      .map((event) => event.name)
  )
]
const internal = [...new Set(events.filter((event) => intentionallyUnmapped.has(event.name)).map((event) => event.name))]

const dictionary = {
  $comment:
    'Generated by scripts/build-event-dictionary.mjs from docs/reference/laplace-event-types.md. Do not edit by hand.',
  source: {
    url: 'https://chat.laplace.live/event-types/',
    package: '@laplace.live/chat-sdk',
    license: 'Apache-2.0',
    archivedAt: '2026-12-01'
  },
  danmakuKit: {
    mapped: danmakuKitMapping,
    covered: covered.map((event) => ({ laplace: event.name, type: event.type, danmakuKit: event.danmakuKit })),
    missing,
    internal
  },
  events,
  types
}

await mkdir(dirname(outputPath), { recursive: true })
await writeFile(outputPath, `${JSON.stringify(dictionary, null, 2)}\n`, 'utf8')

console.log(
  `wrote ${outputPath}: ${events.length} events (${covered.length} mapped, ${missing.length} missing, ${internal.length} internal), ${types.length} type aliases`
)
