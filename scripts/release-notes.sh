#!/usr/bin/env bash
# CHANGELOG.md から、その版のリリースノートを取り出す。日本語と英語が揃っていなければ止まる（CI と release.sh が使う）。
# 使い方: scripts/release-notes.sh [版]（省略時は VERSION の版）
#   日本語の見出し（### 🐛 直したこと など）→「### English」と英語の見出し（#### 🐛 Fixed など）→「くわしく」（<details>）の順に書く。
#   アプリのお知らせは <details> の手前までを出し、端末の言語のほうを選ぶ（UpdateUi.kt の plainNotes）
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-$(tr -d '[:space:]' < VERSION)}
fail() { echo "CHANGELOG.md の「## ${version}」$1" >&2; exit 1; }

# 先頭の書き方の見本（``` で囲んだ所）にある見出しは数えない
notes=$(awk -v v="$version" '/^```/ { fence = !fence } !fence && /^## / { if (found) exit; found = ($2 == v); next } found' CHANGELOG.md | sed '/./,$!d')
[[ -n "$notes" ]] || fail "の節がありません"
shown=$(sed '/^<details/,$d' <<<"$notes")
ja=$(sed '/^### English$/,$d' <<<"$shown")
en=$(sed '1,/^### English$/d' <<<"$shown")
grep -q '^### ' <<<"$ja" || fail "に「### 🐛 直したこと」などの見出しがありません"
grep -q '^#### ' <<<"$en" || fail "に英語がありません。<details> の手前に「### English」と「#### 🐛 Fixed」などを書いてください"
items() { grep -c '^- ' <<<"$1" || true; }
[[ "$(items "$ja")" == "$(items "$en")" ]] || fail "の項目の数が、日本語（$(items "$ja")）と英語（$(items "$en")）で違います"
printf '%s\n' "$notes"
