/**
 * 表情身份字段的归一化。
 *
 * B 站原始下发（后端直传的归档）用 snake_case，本包的公开类型与既有消费方
 * 用 camelCase。所有读取点都走这里：两种拼写同时出现时以 camelCase 为准，
 * 避免旧字段覆盖新值；调用方不必各自散落 `??` 兜底。
 */
export function resolveEmoticonIdentity(source?: {
  emoticonId?: number;
  emoticon_id?: number;
  emoticonUnique?: string;
  emoticon_unique?: string;
}): { emoticonId?: number; emoticonUnique?: string } {
  if (!source) return {};
  return {
    emoticonId: source.emoticonId ?? source.emoticon_id,
    emoticonUnique: source.emoticonUnique ?? source.emoticon_unique,
  };
}
