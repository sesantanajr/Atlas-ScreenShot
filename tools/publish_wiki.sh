#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WIKI_SRC="${REPO_ROOT}/docs/wiki"
REPO_SLUG="${1:-sesantanajr/Atlas-ScreenShot}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

TOKEN="${GITHUB_TOKEN:-$(gh auth token 2>/dev/null || true)}"
if [[ -n "$TOKEN" ]]; then
  WIKI_URL="https://x-access-token:${TOKEN}@github.com/${REPO_SLUG}.wiki.git"
else
  WIKI_URL="https://github.com/${REPO_SLUG}.wiki.git"
fi

echo "Checking GitHub Wiki repository for ${REPO_SLUG}..."
if ! git ls-remote "$WIKI_URL" >/dev/null 2>&1; then
  echo "ERROR: GitHub Wiki repository '${REPO_SLUG}.wiki.git' is not initialized yet." >&2
  echo "Open https://github.com/${REPO_SLUG}/wiki and click 'Create the first page' -> 'Save Page' once, then re-run this script." >&2
  exit 2
fi

git clone "$WIKI_URL" "$TMP_DIR/wiki"
find "$TMP_DIR/wiki" -maxdepth 1 -type f -name '*.md' -delete
cp "${WIKI_SRC}"/*.md "$TMP_DIR/wiki/"

cd "$TMP_DIR/wiki"
git config user.name "${GIT_AUTHOR_NAME:-Atlas ScreenShot Docs Bot}"
git config user.email "${GIT_AUTHOR_EMAIL:-docs@jornada365.cloud}"
git add -A
if git diff --cached --quiet; then
  echo "Wiki is already up to date."
  exit 0
fi

git commit -m "docs(wiki): publish trilingual Atlas ScreenShot v1.2.3 guides (EN, PT-BR, ES)"
git push origin HEAD:master
echo "OK: Published $(ls -1 *.md | wc -l) wiki pages to https://github.com/${REPO_SLUG}/wiki"
