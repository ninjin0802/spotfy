# 開発の手引き

[README](../README.md) ・ [仕様書](spec/index.html) ・ [English](development.en.md)

## 仕組み

画面はアプリ側で描き、データの取得と再生は、裏で動かす [open.spotify.com](https://open.spotify.com)（Spotify Web Player）に任せています。
Web Player 自身と同じ通信（GraphQL など）を直接呼ぶので、Web のページを組み替えていた v1 より軽く動きます。

```mermaid
flowchart LR
    subgraph App["Android アプリ"]
        UI["Compose の画面<br/>NativeApp・Screens・Sheets"]
        Bridge["Bridge.kt"]
        Media["通知・バックグラウンド再生<br/>MediaControls・PlaybackService"]
        subgraph WV["WebView（画面には出さない）"]
            JS["bridge.js<br/>GraphQL・PlayerAPI・広告処理"]
            Poly["polyfill.js<br/>Connect 操作の送り直し"]
            WP["Spotify Web Player<br/>再生（DRM を含む）"]
        end
    end
    Spotify[("Spotify")]

    UI <--> Bridge
    Bridge <-->|"WebMessageListener<br/>open.spotify.com のみ"| JS
    JS <--> WP
    Poly --> Spotify
    WP <--> Spotify
    UI --> Media
```

- Mac 版も同じしくみです。見えない WKWebView で Web Player を動かし、`bridge.js`・`polyfill.js` は Android 版と同じファイルを使います（[仕様](spec/13-mac-host.html)）
- Android WebView はすべての通信に `X-Requested-With` ヘッダーを付けるため、Spotify Connect の再生コマンドが届かなくなります。再生操作の通信だけをアプリから送り直して解決しています
- 検索・履歴は Web Player 自身の GraphQL ローダーを呼び、結果をアプリ側で描画しています（[Myspoti](https://github.com/kota-zo/myspoti) と同じ考え方。コードは流用していません）

## 開発

```bash
./gradlew assembleDebug      # デバッグ版
./gradlew assembleRelease    # リリース版（署名鍵が必要）
scripts/smoke-test.sh        # エミュレーターで起動まわりを確認

(cd mac && cargo run --release)   # Mac 版を動かす（Rust が必要）
(cd mac && cargo test)            # Mac 版のテスト
scripts/mac-app.sh                # Mac 版を spotfy.app にまとめる（build/ に zip）
```

| 項目 | バージョン |
|:--|:--|
| minSdk / targetSdk | 26 / 36 |
| Android Gradle Plugin | 9.4.1 |
| Kotlin | 2.4.21 |
| 依存ライブラリ | `androidx.webkit`、Jetpack Compose、Coil、Palette |

## 署名鍵

リリース版の署名鍵は `~/.config/spotfy/keystore.properties`（リポジトリ外）から読み込みます。

```properties
storeFile=/path/to/release.jks
storePassword=...
keyAlias=...
keyPassword=...
```

## リリースの手順

版の番号はリポジトリ直下の `VERSION`（`メジャー.マイナー.パッチ`）だけで管理します。
`versionName` はこの値、`versionCode` はここから計算（`2.1.0` → `20100`）するので、手で書き換える場所はありません。

1. `VERSION` を上げる（不具合の修正はパッチ、機能追加はマイナー）
2. [`CHANGELOG.md`](../CHANGELOG.md) の先頭に `## <版>` の節を書く（✨ 新しく・🐛 直したこと・🔧 開発まわりの見出しに分ける。形は CHANGELOG.md の先頭）
3. `README.md` と `README.en.md` のダウンロードのリンク（ボタンとインストールの手順）を、出すほう（Android・Mac）だけ新しい版にする
4. 作業ブランチで PR を作り、CI が通ったら main にマージする
5. main の最新で `scripts/release.sh` を実行する
   - 署名付きでビルドし、`v<版>` のタグを付けて push、GitHub Releases に APK とその節の内容を上げます（最後に APK の案内と、前の版からの差分のリンクを足します）
   - Mac 版も一緒に出すときは `MAC=1 scripts/release.sh`（Apple シリコンの Mac で。`spotfy-mac-<版>.zip` も上げます）。Mac 版だけなら `MAC=only`（Android のアップデートが見に行く「最新」の印は付けません）
   - 同じ版のタグがある・コミットしていない変更がある・今のコミットが main の最新でない・CHANGELOG に節がない（見出し `###` が無い）、のどれかなら止まります
   - タグを付ける前に `scripts/smoke-test.sh` を実行し、失敗したら止まります（急ぐときだけ `SKIP_SMOKE=1`）

## CI とスモークテスト

GitHub Actions（[`.github/workflows/ci.yml`](../.github/workflows/ci.yml)）が、PR と main への push のたびに次を行います。main へは PR で入れ、CI が通ったものだけマージします。

- `bridge.js`・`polyfill.js`・スクリプトの構文チェック
- 広告の処理のテスト（`scripts/ad-test.mjs`。偽物の Web Player で広告を流し、ミュート・16 倍速・安全装置・ログを確かめる）
- つなぎ目のテスト（`scripts/seam-test.mjs`。偽物の Web Player で実機の再生要素のくせ（音を出し始めると遅れる・シークの時間がばらつく・鍵の処理が重いと鳴っている方が止まる）をまね、クロスフェード・ギャップレスで聞こえる音が途切れない・巻き戻らない・ぶつっと切り替わらないことを確かめる。つなぎ目のあとの音量、短い曲、曲のあいだの広告、つなぎ目の途中の一時停止・シークも確かめる）
- リリース設定でのビルド（CI には署名鍵が無いのでデバッグ鍵で署名）
- エミュレーターでのスモークテスト（Android 15 と Android 8）
- Mac 版のテストとリリースビルド

`scripts/smoke-test.sh` が確かめること：

- 初回起動でログイン画面が出る
- 通信できないときに「Spotify に接続できません」が出て、つながると自動でログイン画面に戻る
- WebView が使えない端末（Android 8 の素のイメージ）で、落ちずに更新の案内が出る

手元では AVD を `SMOKE_AVD`（既定 `keyboard-test`）と `SMOKE_AVD_OLD`（既定 `keyboard-test-api26`）で指定します。
起動済みのエミュレーターを使うときは `SMOKE_SERIAL` と `SMOKE_CASES`（`modern` / `old`）を指定します。

## Spotify の更新で壊れたとき

Web Player の中の部品を使っているので、Spotify の更新で一部の機能が動かなくなることがあります。

- 起動して少しすると、使っている部品が揃っているかを確かめます。足りなければ設定のいちばん上に「⚠ 一部の機能が使えません」と出ます
- 部品の確認結果（`bridge.health`）、呼び出しの失敗（`bridge.error`・`bridge.timeout`）、広告の処理、ページの読み込みエラーはデバッグログに残ります
- 設定の「デバッグログを共有」で送ってもらうか、adb で次のように取り出せます

```bash
adb shell am start -n com.ninjin.spotifyweb/.MainActivity --ez dumpDebugLog true
adb logcat -s spotfy-debug
```
