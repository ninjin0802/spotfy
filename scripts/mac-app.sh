#!/usr/bin/env bash
# Mac 版を spotfy.app にまとめ、build/spotfy-mac-<版>.zip を作る（Apple シリコン用）。
# 使い方: scripts/mac-app.sh
# Apple の開発者の署名と公証はしない（その場しのぎの署名だけ）。入れた人は、最初の 1 回だけ「このまま開く」を押す。
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(tr -d '[:space:]' < VERSION)
app="build/mac/spotfy.app"
zip="build/spotfy-mac-$version.zip"

# 実行ファイルに、このパソコンのユーザー名の入ったパスを残さない。ふだんのビルドと混ざらないよう、置き場も分ける
export CARGO_TARGET_DIR="$PWD/mac/target/app"
export RUSTFLAGS="--remap-path-prefix=$PWD=spotfy --remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup"
(cd mac && cargo build --release --locked --target aarch64-apple-darwin)

rm -rf build/mac "$zip"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" build/mac/icon.iconset
cp "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/spotfy-mac" "$app/Contents/MacOS/spotfy"
strip -x "$app/Contents/MacOS/spotfy"
# grep -c は最後まで読む（-q だと strings が途中で切られ、pipefail で「見つからない」ことになる）
if [[ "$(strings -a "$app/Contents/MacOS/spotfy" | grep -cF "$HOME" || true)" != 0 ]]; then echo "実行ファイルに $HOME のパスが残っています" >&2; exit 1; fi

for s in 16 32 128 256 512; do
  sips -z $s $s docs/icon.png --out "build/mac/icon.iconset/icon_${s}x${s}.png" >/dev/null
  if (( s < 512 )); then sips -z $((s * 2)) $((s * 2)) docs/icon.png --out "build/mac/icon.iconset/icon_${s}x${s}@2x.png" >/dev/null; fi
done
iconutil -c icns build/mac/icon.iconset -o "$app/Contents/Resources/spotfy.icns"

# 使っているライブラリのライセンス（配るときに付ける決まり）。全文が入っていないものは、作者と MIT の本文を補う。補えないものがあれば止まる
crates=$(cd mac && cargo metadata --format-version 1 --locked --filter-platform aarch64-apple-darwin |
  jq -r '.packages[] | select(.source) | [.name, .version, .license // "-", (.authors | join(", ") | if . == "" then "-" else . end), .repository // "-", .manifest_path] | @tsv')
apache=$(cut -f6 <<<"$crates" | while read -r m; do ls "$(dirname "$m")/LICENSE-APACHE" 2>/dev/null || true; done | sed -n 1p)
[[ -n "$apache" ]] || { echo "Apache-2.0 の本文が見つかりません" >&2; exit 1; }
{
  cat LICENSE; echo; echo "==== Lucide"; cat mac/icons/LICENSE
  while IFS=$'\t' read -r name ver license authors repo manifest; do
    printf '\n==== %s %s (%s)\n' "$name" "$ver" "$license"
    dir=$(dirname "$manifest")
    texts=$(find "$dir" -maxdepth 1 -type f \( -iname 'licen[sc]e*' -o -iname 'copying*' -o -iname 'notice*' \))
    if [[ -n "$texts" ]]; then
      while read -r f; do cat "$f"; echo; done <<<"$texts"
    elif [[ "$license" == *MIT* ]]; then
      printf 'MIT License\n\nCopyright (c) %s\n%s\n\n' "$([[ "$authors" == - ]] && echo "$name contributors" || echo "$authors")" "$repo"
      sed -n '/^Permission is hereby/,$p' LICENSE
    elif [[ "$license" == *Apache-2.0* ]]; then
      printf 'Copyright %s\n%s\n\n' "$([[ "$authors" == - ]] && echo "$name contributors" || echo "$authors")" "$repo"
      cat "$apache"
    else
      echo "$name $ver のライセンス（$license）の全文がありません" >&2; exit 1
    fi
  done <<<"$crates"
} > "$app/Contents/Resources/LICENSES.txt"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>com.ninjin.spotfy.mac</string>
  <key>CFBundleName</key><string>spotfy</string>
  <key>CFBundleExecutable</key><string>spotfy</string>
  <key>CFBundleIconFile</key><string>spotfy</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleDevelopmentRegion</key><string>ja</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$zip"
echo "$zip"
