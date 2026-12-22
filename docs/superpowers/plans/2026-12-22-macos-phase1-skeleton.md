# macOS 版・段階 1（骨組み）の作業計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** gpui の窓の中で、見えない WKWebView が Spotify Web Player を動かす。ログインすると、ミニプレーヤーで再生・一時停止・次へ・前へができ、メディアキーとコントロールセンターでも操作できる。

**Architecture:** `mac/` に Rust のクレートを 1 つ置く。WKWebView（wry）を gpui の窓の子として 1×1 で置き、Android と共有の `polyfill.js`・`bridge.js` を、Mac の連絡口（`shim.js`）のあとに入れる。ページとは `__mb.call` と IPC でやりとりし、画面は gpui で描く。

**Tech Stack:** Rust（edition 2024）、gpui 0.3、wry 0.58、objc2 0.6（`objc2-foundation`・`objc2-web-kit`・`objc2-media-player`）、serde_json、futures、Node（JS のテスト）

**Spec:** `docs/superpowers/specs/2026-12-22-macos-app-design.md`

段階 2〜5（主な画面・残りの画面・Glass・つなぎ目と広告）は、この段階が終わってから、それぞれ別の計画にする。

## Global Constraints

- `polyfill.js`・`bridge.js` は `include_str!("../../app/src/main/assets/…")` で読む。写しを作らない。段階 1 ではどちらも変えない
- ページに入れるのは open.spotify.com のメインフレームだけ。順番は `shim.js` → `polyfill.js` → `bridge.js`
- UA：`Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15`
- 非公開の設定（false にする）：WKPreferences の `_setHiddenPageDOMTimerThrottlingEnabled:`・`_setHiddenPageDOMTimerThrottlingAutoIncreases:`・`_setPageVisibilityBasedProcessSuppressionEnabled:`、WKWebView の `_setWindowOcclusionDetectionEnabled:`。呼ぶ前に必ず `respondsToSelector:` で確かめ、無ければログに `web.private <名前> missing` を残して先へ進む
- `mediaTypesRequiringUserActionForPlayback = none`（wry の `with_autoplay(true)`）
- 置き場所：設定 `~/Library/Application Support/spotfy/settings.json`、覚えておく結果 `…/spotfy/cache.json`、ログ `~/Library/Logs/spotfy/debug-full.log`
- 設定のキーと初めの値は Android と同じ：`theme=classic`・`accent=green`・`amoled=false`・`adblock=true`・`crossfade=0`・`gapless=true`・`prewarm=true`・`background=true`
- ログと保存するファイルに、トークン・Cookie（`sp_dc` など）・`authorization` の値を書かない
- 版の番号は `mac/Cargo.toml` の `version`（`0.1.0` から）。`VERSION`・`MIN_VERSION`・`release.sh` には触れない
- 署名・公証・配布はしない
- コメント・コミットメッセージは日本語。まわりのコードの書き方に合わせる

## Review Focus

- **ページの読み直し・ログイン画面へ移ったとき**：返事を待っている `__mb.call` が、そのまま 40 秒待ち続けない。すぐに失敗して返る → Task 3 の `reset_rejects_pending`、Task 5 で移動のたびに `reset()`
- **呼び出しの名前や引数に `"` や `</script>` が入っていても**：ページで余計なコードとして動かない → Task 3 の `call_script_escapes`
- **設定のファイルが壊れていても**：起動できる。壊れたファイルは消さずに `settings.json.bad` として残す → Task 2 の `broken_file_is_kept`
- **ログに認証の値が混ざっても**：伏せ字にしてから書く → Task 6 の `redacts_secrets`
- **Spotify が中の部品を変えて `bstate` の形が変わっても**：知らない欄や欠けた欄で落ちず、初めの値で埋める → Task 3 の `state_tolerates_missing_fields`

---

### Task 1: クレートの骨組みと仕様書

**Files:**
- Create: `mac/Cargo.toml`, `mac/src/main.rs`, `docs/spec/13-mac-host.html`
- Modify: `.gitignore`（`mac/target/` を足す）, `docs/spec/index.html`（目次とカードに 13 を足す。ほかのページの `<nav>` にも足す）

- [ ] **Step 1: 仕様書の節を書く**：`docs/spec/13-mac-host.html` を、ほかのページと同じ形（`<nav>`・`style.css`）で作る。中身は設計書の「組み立て」「ページに入れるもの」「制約」を写す
- [ ] **Step 2: `mac/Cargo.toml`**：`name = "spotfy-mac"`・`version = "0.1.0"`・`edition = "2024"`。依存は上の Tech Stack。版は `Cargo.lock` で固定して、コミットに入れる
- [ ] **Step 3: `main.rs`**：gpui の `Application` で、タイトル「spotfy」、900×640 の窓を開く。中身は背景 `#121212` だけ
- [ ] **Step 4: 確かめる**：`cd mac && cargo build` が通る。`cargo run` で窓が出る
- [ ] **Step 5: コミット**：`mac: 骨組み（gpui の窓）と仕様書の macOS ホストの節`

### Task 2: 設定と覚えておく結果（`store`）

**Files:** Create `mac/src/store.rs`（単体テストも同じファイルの `#[cfg(test)]` に）

**Interfaces:**
- Produces: `Store::open(dir: &Path) -> Store`、`Store::get(&self, name: &str, fallback: &str) -> String`、`Store::set(&mut self, name: &str, value: &str) -> io::Result<()>`、`Store::settings_json(&self) -> String`（ページに埋め込む JSON。値はすべて文字列）、`Store::cache_get(&self, key: &str) -> Option<String>`、`Store::cache_set(&mut self, key: &str, json: &str) -> io::Result<()>`

- [ ] **Step 1: 失敗するテストを書く**（`tempfile` を dev-dependency に足す）
  - `missing_file_uses_fallback`：空のフォルダで `get("theme", "classic") == "classic"`
  - `set_persists`：`set("accent", "blue")` → 開き直すと `get("accent", "green") == "blue"`
  - `broken_file_is_kept`：`settings.json` に `{` だけ書いて開く → `get` は fallback を返し、`settings.json.bad` の中身が `{` のまま残っている
  - `cache_roundtrip`：`cache_set("home", "[1]")` → 開き直すと `cache_get("home") == Some("[1]")`
- [ ] **Step 2: 走らせて失敗を見る**：`cargo test store` → コンパイルエラー
- [ ] **Step 3: 作る**：書くときは同じフォルダの一時ファイルに書いてから `rename` する（途中で落ちても壊れたファイルを残さない）
- [ ] **Step 4: 走らせて通るのを見る**：`cargo test store` → 4 件 PASS
- [ ] **Step 5: コミット**：`mac: 設定と覚えておく結果を JSON で置く`

### Task 3: 橋のやりとり（`bridge`）

**Files:** Create `mac/src/bridge.rs`

**Interfaces:**
- Consumes: なし（ページへの送り方は引数でもらう）
- Produces:
  - `pub fn call_script(id: u64, method: &str, args: &serde_json::Value) -> String` → `window.__mb && __mb.call(<id>, <method を JSON 文字列に>, <args を JSON に>)`
  - `pub struct Bridge`、`Bridge::new(eval: Arc<dyn Fn(String) + Send + Sync>) -> Bridge`
  - `Bridge::call(&self, method: &str, args: Value) -> impl Future<Output = Result<Value, BridgeError>>`：準備（`bready`）の前は送らずに待つ。40 秒で `BridgeError::Timeout`
  - `Bridge::on_message(&self, raw: &str) -> Option<PageEvent>`
  - `Bridge::reset(&self)`：準備を「まだ」に戻し、待っている呼び出しをすべて `BridgeError::Reset` で返す
  - `pub enum PageEvent { Ready, Health(Vec<String>), State(PlayerState), Playing(bool), Debug { event: String, detail: String }, Other(Value) }`（`bres` は `on_message` の中で済ませて `None`）
  - `pub enum BridgeError { Timeout, Reset, Js(String) }`
  - `pub struct PlayerState`（`serde(default)`）：`has, title, artist, album, image, artist_uri, device, device_type, context_name, context_uri, playing, buffering, pos: f64, dur: f64, shuffle, repeat: i64, liked, uri` と、受け取った時刻 `received_at: Instant`。`position_now(&self) -> f64` は Android の `positionNow()` と同じ（再生中なら経った時間を足し、`dur` を超えない）

- [ ] **Step 1: 失敗するテストを書く**（`futures::executor::block_on` で待つ）
  - `call_script_escapes`：`call_script(7, "a\"b</script>", &json!({"x":"\""}))` の中の method と args を `serde_json` で読み戻すと元に戻る
  - `waits_for_ready`：`call` を始めても、`bready` までは `eval` が呼ばれない。`on_message(r#"{"type":"bready"}"#)` のあとで 1 回呼ばれる
  - `bres_ok_resolves`：`{"type":"bres","id":1,"ok":true,"value":[1]}` → `Ok(json!([1]))`
  - `bres_error`：`ok:false,error:"x"` → `Err(BridgeError::Js("x"))`
  - `unknown_id_and_garbage_ignored`：知らない id、`not json`、`{}` を渡しても落ちず、`None` または `Other`
  - `reset_rejects_pending`：`call` の途中で `reset()` → `Err(BridgeError::Reset)`
  - `state_tolerates_missing_fields`：`{"type":"bstate","value":{"title":"t","extra":1}}` → `title=="t"`、ほかは初めの値
  - `position_now_caps_at_dur`：`playing=true, pos=1000, dur=1500` で、受け取りを 1 秒前にすると `1500`
- [ ] **Step 2: 走らせて失敗を見る**：`cargo test bridge`
- [ ] **Step 3: 作る**：待っている呼び出しは `Mutex<HashMap<u64, oneshot::Sender<…>>>`。id は `AtomicU64` で 1 から
- [ ] **Step 4: 走らせて通るのを見る**：`cargo test bridge` → 8 件 PASS
- [ ] **Step 5: コミット**：`mac: 橋の呼び出しと、ページからの知らせを受け取る`

### Task 4: ページに入れるもの（`shim.js` と `page`）

**Files:** Create `mac/src/shim.js`, `mac/src/page.rs`, `mac/tests/shim-test.mjs`

**Interfaces:**
- Produces: `pub fn init_script(settings_json: &str, device_name: &str) -> String`。中身は `if (location.host === 'open.spotify.com' && window.top === window) { window.__macSettings = <settings_json>; window.__macDeviceName = <device_name を JSON 文字列に>; <shim.js> <polyfill.js> <bridge.js> }`
- `shim.js` が作る `window.__native`：`send(msg)`（`window.ipc.postMessage(JSON.stringify(msg))`）、`relay(id, url, method, headers, body)`、`setPlaying(v)`（`send({type:'playing', value:v})`）、`setSetting(name, value)`（覚えて `send({type:'setting', name, value})`）、`getSetting(name, fallback)`（`deviceName` なら `__macDeviceName`、ほかは `__macSettings`）
- `relay`：`polyfill.js` より先に控えた `fetch` で、`credentials: 'omit'` で送る。返ってきたら `__relayDone(id, status, content-type, 本文)`、失敗は `__relayDone(id, 0, null, '')`

- [ ] **Step 1: 失敗するテストを書く**
  - `mac/tests/shim-test.mjs`（`node:vm` で偽の `window`・`fetch`・`Response`・`Headers`・`WebSocket` を作り、`shim.js` と `polyfill.js` を流す）
    - `relay_roundtrip`：`fetch('https://spclient.wg.spotify.com/connect-state/v1/devices/x', {method:'PUT', body:'{}'})` → 偽の `fetch` が `credentials:'omit'` で呼ばれ、返した 200 の本文が `Response` で返る
    - `relay_failure`：偽の `fetch` が失敗すると `TypeError('Failed to fetch')` で失敗する
    - `device_name`：`"name":"Web Player (Safari)"` を含む本文が、`__macDeviceName` の名前に書き換わって送られる
    - `polyfill_keeps_mac_native`：`polyfill.js` を流したあとも `window.__native` は `shim.js` のもの（`AndroidBridge` が無いので上書きされない）
  - `page.rs` の `#[cfg(test)]`：`init_script_is_valid_js`：`init_script("{}", "Mac \"x\"")` を一時ファイルに書き、`node --check` が通る。`shim.js` → `polyfill.js` → `bridge.js` の順に出てくる
- [ ] **Step 2: 走らせて失敗を見る**：`node mac/tests/shim-test.mjs`、`cargo test page`
- [ ] **Step 3: 作る**
- [ ] **Step 4: 走らせて通るのを見る**：上の 2 つが PASS
- [ ] **Step 5: コミット**：`mac: ページに入れる連絡口（relay はページの中の fetch で）`

### Task 5: 見えない WKWebView（`web`）

**Files:** Create `mac/src/web.rs`. Modify `mac/src/main.rs`

**Interfaces:**
- Consumes: `page::init_script`、`Bridge::on_message`・`reset`
- Produces:
  - `Web::new(window: &impl HasWindowHandle, script: &str, on_ipc: impl Fn(String) + 'static, on_nav: impl Fn(String) + 'static) -> anyhow::Result<Web>`：wry の `build_as_child`、UA・autoplay・初期化スクリプト・Global Constraints の非公開の設定。`on_nav` は移動先の URL（ページを読み直すたびに呼ばれる）
  - `Web::eval(&self, js: &str)`
  - `Web::set_full(&self, full: bool, size: (f64, f64))`：`true` なら窓いっぱい（ログイン）、`false` なら 1×1・透明
  - `Web::is_logged_in(&self) -> bool`：open.spotify.com の Cookie に `sp_dc` があるか（値は読んでも残さない）

- [ ] **Step 1: gpui の窓に子として置けるか確かめる**：gpui 0.3 の `Window` から `HasWindowHandle` が取れるかを見る。取れなければ、`objc2-web-kit` で `WKWebView` を作って、窓の `contentView` に `addSubview` する（`Web` の形は同じにする）
- [ ] **Step 2: 作る**：`main.rs` で、起動したら `Web` を作る。IPC を `Bridge::on_message` へ渡し、移動のたびに `Bridge::reset()` する。ログインしていなければ `set_full(true)`。`bready` が来て、ログインしていれば `set_full(false)`
- [ ] **Step 3: 確かめる（数字で）**：環境変数 `SPOTFY_PROBE=1` のときだけ、試作と同じ 50 ms のタイマーを測る小さなスクリプトを足して、5 秒ごとにログへ書く。窓を ⌘H で隠し、ほかの窓で覆って、曲を 1 分流す
  - タイマーの平均が 60 ms 以下
  - ログに `web.private … missing` が無い
  - `bready` が来る。ログインの前後で、WebView が窓いっぱいと 1×1 に切り替わる
- [ ] **Step 4: コミット**：`mac: 見えない WKWebView で Web Player を動かす（窓を隠してもタイマーを遅らせない）`

### Task 6: デバッグログ（`log`）

**Files:** Create `mac/src/log.rs`. Modify `mac/src/main.rs`（`PageEvent::Debug` と `bridge.timeout` などを書く）

**Interfaces:**
- Produces: `Log::open(dir: &Path) -> Log`、`Log::write(&self, event: &str, detail: &str)`（1 行 `<ISO 時刻> <event> <detail>`）、`pub fn redact(s: &str) -> String`
- 8 MB を超えたら `debug-full.log.1` に名前を変えて、新しく始める（Android と同じ）

- [ ] **Step 1: 失敗するテストを書く**
  - `redacts_secrets`：`Bearer abc.def`・`sp_dc=XYZ;`・`"authorization":"tok"`・`access_token=q` が、それぞれ値だけ `***` になる。ほかの文字は残る
  - `rotates_at_limit`：上限を小さくしたテスト用の `Log` で書き続けると `.1` ができ、元のファイルは上限より小さい
- [ ] **Step 2: 走らせて失敗を見る**：`cargo test log`
- [ ] **Step 3: 作る**：`write` は必ず `redact` を通す
- [ ] **Step 4: 走らせて通るのを見る**：`cargo test log` → PASS
- [ ] **Step 5: コミット**：`mac: デバッグログ（認証の値は伏せる）`

### Task 7: ミニプレーヤーと窓のふるまい（`ui`）

**Files:** Create `mac/src/theme.rs`, `mac/src/ui/mod.rs`, `mac/src/ui/mini_player.rs`. Modify `mac/src/main.rs`

**Interfaces:**
- Consumes: `Bridge::call`、`PageEvent::State`、`Store::get`
- Produces: `theme::Colors { bg, fg, sub, accent }`、`theme::classic(accent: &str, amoled: bool) -> Colors`（値は `Theme.kt` と同じ：`bg` は `#121212`、amoled なら `#000000`。`fg` は `#FFFFFF`、`sub` は `#B3B3B3`。アクセントは `Theme.kt` の 9 色）

- [ ] **Step 1: 失敗するテストを書く**：`classic_colors`：`classic("blue", false).accent == 0x509BF5`、`classic("nope", true).bg == 0x000000` かつ accent は green の `0x1ED760`
- [ ] **Step 2: 走らせて失敗を見る**：`cargo test theme`
- [ ] **Step 3: 作る**
  - 窓の下に、ジャケット・曲名・アーティストを並べる。前へ・再生／一時停止・次へのボタンで、`bridge` の `prev`・`toggle`・`next` を呼ぶ
  - 左の一覧と真ん中の中身は、段階 2 まで空の面にしておく
  - スペースで `toggle`
  - 窓を閉じたら、窓を隠すだけで終わらない（`background` が `false` なら `pause` を呼ぶ）。Dock のアイコンで窓が戻る。⌘Q で終わる
- [ ] **Step 4: 確かめる**：`cargo test theme` → PASS。手で動かす：曲名が出る、3 つのボタンとスペースが効く、窓を閉じても鳴り続け、Dock で戻る
- [ ] **Step 5: コミット**：`mac: ミニプレーヤー（再生・一時停止・次へ・前へ）`

### Task 8: メディアキーとコントロールセンター（`media`）

**Files:** Create `mac/src/media.rs`. Modify `mac/src/main.rs`

**Interfaces:**
- Consumes: `PlayerState`、`Web::eval`
- Produces: `Media::new(on_action: impl Fn(&str, Option<f64>) + 'static) -> Media`、`Media::update(&self, s: &PlayerState)`
- 操作はページの `window.__mMedia(action, pos)` へ渡す（Android の通知と同じ入り口）。`action` は `play`・`pause`・`next`・`prev`・`seek`

- [ ] **Step 1: 作る**：`MPNowPlayingInfoCenter` に、曲名・アーティスト・アルバム・長さ・位置・再生の速さ（0 か 1）を入れる。ジャケットは段階 2 で入れる。`MPRemoteCommandCenter` の再生・一時停止・切り替え・次・前・位置の変更に、手続きを付ける
- [ ] **Step 2: 確かめる**：キーボードの ⏯ ⏭ ⏮ が効く。コントロールセンターに曲名が出て、そこからシークできる。**WebKit が自分の「再生中」を別に出していないか**を見る。2 つ出るなら、ページの音（`HTMLMediaElement`）の扱いをどう止めるかを調べて報告する（ここでは直さない）
- [ ] **Step 3: コミット**：`mac: メディアキーとコントロールセンターから操作する`

### Task 9: CI と決まりごと

**Files:** Modify `.github/workflows/ci.yml`, `CLAUDE.md`

- [ ] **Step 1: CI に `mac` の仕事を足す**：`runs-on: macos-latest`。`dtolnay/rust-toolchain@stable` の版を固定し、`cd mac && cargo test && cargo build --release`、`node mac/tests/shim-test.mjs` を走らせる
- [ ] **Step 2: `CLAUDE.md`**：「しくみ」に `mac/` の 1 行を足す。「テスト」に `cd mac && cargo test` と `node mac/tests/shim-test.mjs` を足す。「CI が全部通ったら」の数に `mac` を足す
- [ ] **Step 3: 確かめる**：PR で `mac` の仕事が通る。今までの 3 つも通る
- [ ] **Step 4: コミット**：`CI：macOS 版のビルドとテストを足す`
