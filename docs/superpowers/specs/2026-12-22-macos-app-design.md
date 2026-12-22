# macOS 版（Rust・gpui）の設計

## ねらい

Android 版（2.7.0）と同じ画面と機能を、Mac でも使えるようにする。公式のデスクトップアプリ（Chromium を同梱）より軽く動かしたいので、画面は Rust のネイティブで描く。しくみは Android 版と同じで、見えない WebView で Spotify Web Player を動かし、`bridge.js` でデータの取得と再生の操作を受け持つ。

## ゴール

- Android 版と同じ画面がそろう：ホーム・検索・ライブラリ・見つける（Glass のみ）・ページ（アルバム・プレイリスト・アーティスト・ジャンル）・プロフィール・最近・新着・設定・プレーヤー（ミニ・全画面）・歌詞・キュー・デバイス・メニュー
- テーマがそろう：Classic と Glass。アクセントは 9 色、AMOLED ブラック、Glass は Mac のライト／ダークに合わせる
- 再生の機能がそろう：広告の倍速＋ミュート、クロスフェード、ギャップレス、音質
- 窓を閉じても（隠しても）再生が続く。メディアキーとコントロールセンターの「再生中」で操作できる
- Android 版と `bridge.js`・`polyfill.js` を共有する（写しを作らない）

## 作らないもの

- Android 専用の機能：`ConnectRelay` を端末から送ること（WebView が付ける X-Requested-With の回避。Mac ではページの中の `fetch` で足りる）、画面の向き、通信量（モバイル回線）で音質を分けること、Bluetooth の出力の切り替え
- Windows・Linux 版
- アプリ内アップデート、署名・公証、GitHub Releases での配布（利用者が自分で使うだけのため）

## やってはいけないこと（動いても失敗）

- 公式アプリより明らかに重い（目安：再生中のメモリが合計 1 GB を超えたままになる）
- 窓を隠すと、つなぎ目が崩れる、または止まる
- `bridge.js`・`polyfill.js` を Mac 用に別に持ち、Android と食い違っていく
- トークンや Cookie をログやファイルに残す

## 制約（2026-12-22 の試作で確かめたこと）

- WKWebView で FairPlay が使え、Spotify は DRM 付きで鳴る。Widevine は無い。UA は Safari を名乗る
- 窓を隠すと、ページのタイマーが 50 ms から 1000 ms に遅れる。次の非公開の設定を false にすると 52 ms に戻る
  - WKPreferences：`_setHiddenPageDOMTimerThrottlingEnabled:`、`_setHiddenPageDOMTimerThrottlingAutoIncreases:`、`_setPageVisibilityBasedProcessSuppressionEnabled:`
  - WKWebView：`_setWindowOcclusionDetectionEnabled:`
  - 非公開なので、呼ぶ前に `respondsToSelector:` で確かめる。無ければログに残して先へ進む
- WebKit は、ほかの要素が鳴っているあいだ、音ありの `play()` を `NotAllowedError` で断る（`mediaTypesRequiringUserActionForPlayback = none` でも同じ）。`bridge.js` の `seamStart` で、2 台目を音量 0 で始めて `resume()` のあとで戻すと、ギャップレスが通る（ずれは −17 ms と −5 ms）
- 広告の 16 倍速は効く（実際は 14.5 倍）
- メモリは約 780 MB（Web Player のページだけで 612 MB）。画面をネイティブにすると増えるのは数十 MB で済む

## 方式の比較

| | gpui | iced | Slint |
|---|---|---|---|
| Glass のすりガラス | Mac のぼかしをそのまま使える | 本物のぼかしは無い（ぼかした画像で代わりにする） | iced と同じ |
| 軽さ | GPU で描く。Mac での実績あり（Zed） | よい | よい |
| 部品 | 少ない（`gpui-component` で補う） | そろっている | そろっている |
| 安定性 | 1.0 前 | 中くらい | 高い |

**gpui に決めた**（利用者が選んだ）。Glass を本物のぼかしで出せるのは gpui だけで、軽さも Mac で実績がある。部品の少なさは、Android 版も自分で組んだ部品が中心なので困りにくい。版は `Cargo.lock` で固定する。

## 決まったこと

- 言語は Rust。画面は gpui（0.3 系）。足りない部品は `gpui-component` から使う
- Web Player は WKWebView（`wry` か `objc2-web-kit` で直接）で動かす。画面の窓の中に、見えない子として置く（大きさ 1×1・透明、マウスは通さない）。ほかの窓に隠れても、閉じる操作で窓を隠しても、上の非公開の設定で止まらないようにする
- テーマは Classic と Glass の両方を入れる

## 組み立て

リポジトリに `mac/` を足す（Cargo の 1 つのクレート）。`polyfill.js` と `bridge.js` は `include_str!("../../app/src/main/assets/…")` で読み込み、写しは作らない。

### ページに入れるもの（この順で、open.spotify.com のメインフレームにだけ）

1. Mac の連絡口（Rust の中の短い JS）。ページの `fetch` を `polyfill.js` より先に控えておき、`window.__native` を作る
   - `send(msg)`：`window.webkit.messageHandlers.spotfy` で Rust へ
   - `relay(id, url, method, headers, body)`：控えた `fetch` でそのまま送り、`__relayDone(id, status, contentType, body)` を呼ぶ（失敗は status 0）。Android は X-Requested-With を避けるために端末から送り直すが、Mac は WebView が余計なヘッダーを付けないので、ページの中で足りる
   - `setPlaying`・`setSetting`・`getSetting`：設定は起動時に JSON で埋め込み、変えたら IPC で Rust に知らせる
   - `deviceName` には Mac のコンピューター名を入れる（ほかの機器から「Web Player (Safari)」ではなくこの名前で見える）
2. `polyfill.js`（そのまま）。2 つ目の部分は `__native` がもうあるので何もしない。1 つ目の部分が `navigator.mediaSession` を横取りし、3 つ目の部分が `__mConnect` を作る
3. `bridge.js`（そのまま。下の `seamStart` の直しだけ）

ログインしていない（`sp_dc` の Cookie が無い）あいだは、Android と同じように WebView を窓いっぱいに出して、Spotify のログインページをそのまま使う。ログインできたら 1×1 に戻して、ネイティブの画面を出す。ログインしていても open.spotify.com の外へ移されたら、窓いっぱいに出す。Cookie は WKWebView の永続のデータストアに置く。ログアウトは、そのデータストアを消す。

| 部品 | 受け持つこと | Android でいうと |
|---|---|---|
| `web` | WKWebView を作る。非公開の設定、UA、`window.__native` の差し込み（`send` は IPC、`getSetting` は設定を JSON で先に渡しておく）。`bridge.js` は open.spotify.com でだけ入れる | `SpotifyWebView.kt`・`AwakeWebView.kt`・`MainActivity` の差し込み |
| `bridge` | `__mb.call(id, method, args)` を送り、`bres` を id で待つ。`bstate`・`bready`・`bhealth`・`debug` を受ける。前回の結果を覚えておいて先に出す（ホーム・ライブラリ・プレーヤー） | `Bridge.kt` |
| `store` | 設定と覚えておく結果を `~/Library/Application Support/spotfy/` に JSON で置く。キーは Android と同じ（`theme`・`accent`・`amoled`・`adblock`・`crossfade`・`gapless`・`prewarm`・`quality`・`background`・`language`） | `AppHost.setting` |
| `shim.js`（mediaSession） | WebKit の本物の `navigator.mediaSession` に曲名・画像・位置を入れ、再生・一時停止・次・前・シークを `__mMedia` へ渡す。WebKit が鳴っているページを自分でコントロールセンターに出すため、`MPNowPlayingInfoCenter` を自分で使うと上書きされる（段階 1 で確かめた） | `MediaControls.kt`・`PlaybackService.kt` |
| `ui` | 画面。テーマの色の名前（`Bg`・`Fg`・`Sub` など）は `Theme.kt` と同じ名前・同じ値にする | `*Screen.kt`・`Player.kt`・`Glass*.kt`・`Theme.kt` |
| `log` | デバッグログ（`seam.*`・`xf.*`・`gap.*`・`ad.*`）を `~/Library/Logs/spotfy/` に書く。トークン・Cookie は書かない | `DebugLog.kt` |

### 設定の画面（私の判断）

Android の設定から、Mac で意味の無いもの（モバイル回線の音質・画面の向き・出力の切り替え）を除く。音質は 1 つだけにする。`background`（裏で再生を続ける）は、オフなら窓を閉じたときに一時停止する。⌘Q で終了、Dock のアイコンを押すと窓が戻る。言語は Mac の言語に合わせる（Android と同じ決め方）。

### Mac の画面の並び（私の判断。違えば直す）

スマホの「下にタブ」は、横に広い窓では使いにくい。なので、画面の中身は Android と同じにして、並べ方だけ Mac に合わせる。

```
┌───────────┬──────────────────────────────┐
│ ホーム     │                              │
│ 見つける   │   いまの画面（ページを積む）     │
│ 検索       │                              │
│ ライブラリ │                              │
│ ───────── │                              │
│ プレイ     │                              │
│ リスト…    │                              │
├───────────┴──────────────────────────────┤
│ ▶ ミニプレーヤー（押すと全画面プレーヤー）     │
└──────────────────────────────────────────┘
```

- 左は Android のタブ＋サイドメニュー。Glass では、すりガラスの面にする
- 戻る操作は、⌘[・マウスの戻るボタン・Esc で、Android と同じ順に閉じる（プレーヤー → 設定 → ページの積み重ね）
- 長押しのメニューは右クリックで出す
- スペースで再生・一時停止、⌘F で検索

### `bridge.js` を変えること（Android と共有）

- `seamStart`：2 台目の `resume()` が `NotAllowedError` で断られたときだけ、音量 0 で始め直し、済んだら（ギャップレスなら）`gain2` に戻す。いつも音量 0 で始めると、Android では音を出した瞬間に 0.5 秒ほど遅れるので、断られたときに限る。`seam-test.mjs` と実機の両方で確かめる。この壊れ方（`play()` を断られる）は、`seam-test.mjs` に「音ありの `play()` を断る再生要素」を足して捕まえる

## 進める順

1. （済み）骨組み：`mac/` のクレート、gpui の窓、その中に見えない WKWebView、ログイン、`bridge`、`store`。ミニプレーヤーで再生・一時停止・次へができる。gpui の窓の中に置いた状態で、試作と同じ数字（タイマー・`play()`）を測り直す。WebKit が自分でコントロールセンターに「再生中」を出してしまい、`media` とぶつからないかも見る
2. （済み）主な画面（Classic）：ホーム・検索・ライブラリ・ページ・全画面プレーヤー・メディアキー
3. （済み）残りの画面：歌詞・キュー・デバイス・メニュー・プロフィール・最近・新着・設定
4. Glass：すりガラス、流れる背景、見つける、プレーヤーの中の歌詞とキュー、ライト／ダーク
5. つなぎ目と広告：`bridge.js` の直し、Mac と Android での確かめ、メモリを測る

1 つ終わるごとに、動くものを見てもらう。

## 確かめ方

- `bridge` のやりとり（id の対応・失敗・前回の結果）は、Rust の単体テストで見る
- `bridge.js` は今のテスト（`ad-test.mjs`・`seam-test.mjs`）を Mac の変更のあとも通す
- 再生・つなぎ目・広告は、デバッグログの数字で確かめる（窓を隠したまま、つなぎ目のずれ ±50 ms 以内、タイマー 60 ms 以下）
- メモリは `footprint` で測り、公式アプリと並べる
- CI に `mac/` のビルドとテスト（macOS のランナー）を足す

## 仕様書

`docs/spec/` に「macOS ホスト」の節を足し、テーマの節（6.5）を 2.7.0 の Classic と Glass に直す。仕様書はいま 2.4.2 のままで、Glass が書かれていない。

## 使う人と配り方（利用者が決めた）

利用者が自分の Mac で使うだけ。なので、署名・公証・GitHub Releases・アプリ内アップデートは作らない。`cargo build --release` で作ったアプリを手元で使う。

版の番号は `mac/Cargo.toml` の `version` に置く（私の判断）。リリースが無いので、`VERSION`・`MIN_VERSION`・`release.sh` とは切り離す。Android の版の決まりはそのまま。

## 作る人に任せること

- ~~`wry` を使うか、`objc2-web-kit` で WKWebView を直接作るか~~ → 段階 1 で、objc2 の `msg_send` で直接作ることにした
- 画像の読み込みと覚えておく量の上限
- 部品の分け方、ファイルの分け方
