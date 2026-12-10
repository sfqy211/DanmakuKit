#!/usr/bin/env bash
# 发布 danmaku-kit 到 crates.io 与 @danmaku-kit/ui 到 npm。
#
# 用法：
#   ./scripts/publish.sh --version 0.1.1          # 同时发布 crate 与 npm 包
#   ./scripts/publish.sh --version 0.1.1 --dry-run # 只做检查，不真正发布
#   ./scripts/publish.sh --version 0.1.1 --crate-only
#   ./scripts/publish.sh --version 0.1.1 --npm-only
#
# 前提：
#   - cargo login 已完成（~/.cargo/credentials.toml 存在）
#   - npm login 已完成，且拥有 @danmaku-kit scope 的发布权限
#   - 工作区干净，测试全绿
set -euo pipefail

VERSION=""
DRY_RUN=false
PUBLISH_CRATE=true
PUBLISH_NPM=true

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --dry-run) DRY_RUN=true; shift ;;
    --crate-only) PUBLISH_NPM=false; shift ;;
    --npm-only) PUBLISH_CRATE=false; shift ;;
    *) echo "未知参数：$1" >&2; exit 1 ;;
  esac
done

if [[ -z "$VERSION" ]]; then
  echo "必须指定 --version，例如 --version 0.1.1" >&2
  exit 1
fi

if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "版本号必须是 x.y.z 形式：$VERSION" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> 检查工作区"
if [[ -n "$(git status --porcelain)" ]]; then
  echo "工作区有未提交的改动，请先提交或清理：" >&2
  git status --short >&2
  exit 1
fi

if $PUBLISH_CRATE && [[ ! -f "$HOME/.cargo/credentials.toml" ]]; then
  echo "缺少 cargo 凭据，请先运行：cargo login" >&2
  exit 1
fi

if $PUBLISH_NPM && ! npm whoami >/dev/null 2>&1; then
  echo "npm 未登录，请先运行：npm login" >&2
  exit 1
fi

echo "==> 更新版本号到 $VERSION"
# crate 版本
sed -i.bak "s/^version = \".*\"/version = \"$VERSION\"/" crates/danmaku-kit/Cargo.toml
rm -f crates/danmaku-kit/Cargo.toml.bak
# npm 包版本
(cd packages/ui && npm version "$VERSION" --no-git-tag-version --allow-same-version >/dev/null)
# 根 workspace 无版本号，跳过

echo "==> 校验"
cargo test --workspace --locked
cargo check -p danmaku-kit --features full
npm test
npm run typecheck

if $PUBLISH_CRATE; then
  echo "==> 打包检查（crate）"
  cargo package -p danmaku-kit --allow-dirty
  if $DRY_RUN; then
    echo "[dry-run] 跳过 cargo publish"
  else
    echo "==> 发布到 crates.io"
    cargo publish -p danmaku-kit
  fi
fi

if $PUBLISH_NPM; then
  echo "==> 打包检查（npm）"
  (cd packages/ui && npm pack --dry-run)
  if $DRY_RUN; then
    echo "[dry-run] 跳过 npm publish"
  else
    echo "==> 发布到 npm"
    (cd packages/ui && npm publish --access public)
  fi
fi

echo "==> 提交版本号"
git add -A
git commit -m "chore: 发布 v$VERSION" || echo "（没有版本号变更需要提交）"

if ! $DRY_RUN; then
  echo "==> 打 tag"
  git tag "v$VERSION"
  git push origin main --tags
fi

echo
echo "完成。消费方升级方式："
echo "  Rust : cargo update -p danmaku-kit --precise $VERSION"
echo "  npm  : npm install @danmaku-kit/ui@$VERSION"
