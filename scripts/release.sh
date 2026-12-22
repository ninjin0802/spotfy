#!/usr/bin/env bash
# リリース：VERSION の版でビルドし、タグを付けて push、GitHub Releases に APK を上げる。
# 使い方: scripts/release.sh（Mac 版も一緒に出すときは MAC=1、Mac 版だけなら MAC=only を付ける。Apple シリコンの Mac で）
#   前もって VERSION を上げ、CHANGELOG.md に「## <版>」の節を書き、PR で main に入れておく（CI が通ったものだけ main に入る）。
#   main に入ったコミットからだけリリースできる。
# GitHub の操作は GH_TOKEN（ninjin0802 のトークン）で行う。
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(tr -d '[:space:]' < VERSION)
tag="v$version"
repo="ninjin0802/spotfy"

[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "VERSION が「数字.数字.数字」ではありません: $version" >&2; exit 1; }
[[ -z "$(git status --porcelain)" ]] || { echo "コミットしていない変更があります" >&2; exit 1; }
git fetch -q origin main --tags
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then echo "$tag はもうあります。VERSION を上げてください" >&2; exit 1; fi
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || { echo "今のコミットが origin/main と違います。PR を main にマージしてから、main の最新でリリースしてください" >&2; exit 1; }

# CHANGELOG の「## 2.0.9」から次の「## 」までをリリースノートにする
# 先頭の書き方の見本（``` で囲んだ所）にある見出しは数えない
notes=$(awk -v v="$version" '/^```/ { fence = !fence } !fence && $0 ~ "^## " { if (found) exit; found = ($2 == v); next } found' CHANGELOG.md | sed '/./,$!d')
[[ -n "$notes" ]] || { echo "CHANGELOG.md に「## $version」の節がありません" >&2; exit 1; }
grep -q '^### ' <<<"$notes" || { echo "CHANGELOG.md の「## $version」に「### 🐛 直したこと」などの見出しがありません（書き方は CHANGELOG.md の先頭）" >&2; exit 1; }
# README のダウンロードのリンクが、出す版だけを指しているか
links() {
  local got; got=$(grep -ohE "download/v[0-9.]+/$1-[0-9.]+\.$2" README.md README.en.md | sort -u)
  [[ "$got" == "download/$tag/$1-$version.$2" ]] || { echo "README のダウンロードのリンクが $version ではありません: ${got:-なし}" >&2; exit 1; }
}
[[ "${MAC:-}" == only ]] || links spotfy apk
[[ -z "${MAC:-}" ]] || links spotfy-mac zip
# 最後にダウンロードの案内と、前の版からの差分のリンクを足す
prev=$(git tag -l 'v*' --sort=-v:refname | head -1)
notes+=$'\n\n---'
[[ "${MAC:-}" != only ]] && notes+=$'\n\n'"📦 [spotfy-$version.apk](https://github.com/$repo/releases/download/$tag/spotfy-$version.apk) を入れてください（アプリの設定の「アップデート」からも入れられます）"
[[ -n "${MAC:-}" ]] && notes+=$'\n\n'"💻 Mac（Apple シリコン）は [spotfy-mac-$version.zip](https://github.com/$repo/releases/download/$tag/spotfy-mac-$version.zip)。最初の 1 回は[開き方](https://github.com/$repo#mac)を見てください"
[[ -n "$prev" ]] && notes+=$'\n\n'"全部の変更: [$prev...$tag](https://github.com/$repo/compare/$prev...$tag)"

mkdir -p build
files=()
# Android のアプリは releases/latest の APK を見に行くので、APK の無いリリースは「最新」にしない
latest=false
if [[ "${MAC:-}" != only ]]; then
  latest=true
  ./gradlew -q assembleRelease
  # 起動まわりをエミュレーターで確かめてから出す（急ぐときだけ SKIP_SMOKE=1）
  if [[ "${SKIP_SMOKE:-}" != 1 ]]; then scripts/smoke-test.sh || { echo "スモークテストに失敗したのでリリースを止めました" >&2; exit 1; }; fi
  apk="build/spotfy-$version.apk"
  cp app/build/outputs/apk/release/app-release.apk "$apk"
  files+=("$apk")
fi
if [[ -n "${MAC:-}" ]]; then scripts/mac-app.sh; files+=("build/spotfy-mac-$version.zip"); fi

git tag -a "$tag" -m "$tag"
git push origin "$tag"
gh release create "$tag" "${files[@]}" -R "$repo" --title "$tag" --notes "$notes" --latest="$latest"
echo "リリースしました: https://github.com/$repo/releases/tag/$tag"
