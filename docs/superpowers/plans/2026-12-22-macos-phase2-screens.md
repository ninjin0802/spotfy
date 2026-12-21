# macOS 版・段階 2（主な画面・Classic）の作業計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** ログインすると、左の一覧（ホーム・検索・ライブラリ・自分のプレイリスト）と、ホーム・検索・ライブラリ・ページ（アルバム・プレイリスト・アーティスト・ジャンル・お気に入りの曲）・全画面プレーヤーが Android の Classic と同じ中身で出て、押すと Android と同じことが起きる。

**Architecture:** 段階 1 の `Bridge::call` の上に、型の付いた呼び出し（`api.rs`）と、JSON を読む部分（`model.rs`）を置く。画面は `ui/` に 1 つずつ置き、移動の状態（タブごとのページの積み重ね・戻る順）は描画から切り離した `nav.rs` で持つ。アイコンは Android の `Theme.kt` のパスをビルドのときに読んで SVG にし、画像は Spotify の画像の置き場だけを読む小さな HTTP の口で読む。

**Tech Stack:** Rust、gpui 0.3（`img`・`svg`・`uniform_list`）、`ureq` 3（画像の取得）、`build.rs`（アイコン）

**Spec:** `docs/superpowers/specs/2026-12-22-macos-app-design.md`（段階 2）、`docs/spec/06-ui.html`（6.1〜6.4）、`docs/spec/05-bridge.html`（5.5）、`docs/spec/13-mac-host.html`

## Global Constraints

- 画面の中身・文言・押したときの動きは Android の Classic と同じ（下の各 Task に値を書く）。並べ方だけ Mac に合わせる：左に一覧、下にミニプレーヤー（設計書「Mac の画面の並び」）
- 色は `theme::Colors` の名前で使う。Classic の値：`Bg #121212`（AMOLED なら `#000000`）・`Fg #FFFFFF`・`Sub #B3B3B3`・`Surface #242424`・`Surface2 #3A3A3A`・`Card2 #2A2A2A`・`OnAccent #000000`・`Accent` は設定の `accent`
- アイコンは `app/src/main/java/com/ninjin/spotifyweb/Theme.kt` の `ClassicIcons`・`GlassIcons` をそのまま使う（利用者の指示）。写しを作らず、ビルドのときに読む
- 文言は `tr(ja, en)`：Mac の言語が日本語なら日本語、ほかは英語（Android の `I18n.kt` と同じ決め方）
- 画像の取得は `https` で、Spotify の画像の置き場（`*.scdn.co`・`*.spotifycdn.com`）だけ。1 枚 8 MB まで。Cookie・認証の値は送らない
- 寸法は Android の dp を、そのまま gpui の px にする（Mac の 1 pt = Android の 1 dp とみなす）
- 段階 2 で作らないもの（段階 3）：デバイス・キュー・メニュー（⋮ の中身）・歌詞・プロフィール・最近・新着・設定・作成シート。押す所は置き、押しても何もしない（ログに `ui.todo <名前>` を残す）
- ジャケットから色を取る（Android の `rememberArtColor`）のは段階 3 に回す。段階 2 では、その色の所に `Surface` を使う
- 段階 1 の Global Constraints はそのまま

## Review Focus

- **画像の URL が Spotify の置き場でない・http・とても大きい**：読まずに空の四角を出す（ほかのサイトへ通信しない）→ Task 2 の `image_host_allowlist`・`image_too_large`
- **Spotify が返す JSON の欄が欠けている・null・型が違う**：落ちずに空の値で埋める（Android の `optString` と同じ）→ Task 3 の `card_tolerates_nulls`・`page_tolerates_missing`
- **ライブラリのフォルダ（`spotify:user:…:folder:…`）を押したとき**：プロフィールとして開かない → Task 3 の `route_folder_is_not_profile`
- **検索で速く打ったとき**：打つたびに呼ばず、最後の入力の 220 ms 後に 1 回だけ呼ぶ。古い返事が新しい結果を上書きしない → Task 9 の `debounce_keeps_last`・`stale_result_dropped`
- **起動直後（準備ができる前）**：ホーム・ライブラリ・検索のタイル・ミニプレーヤーは、前回覚えた中身を先に出す → Task 4 の `cache_roundtrip`

---

### Task 1: アイコン（Android の `Theme.kt` から）

**Files:** Create `mac/build.rs`、`mac/src/icons.rs`。Modify `mac/src/main.rs`（`Application::with_assets`）

**Interfaces:**
- Produces: `icons::Assets`（`gpui::AssetSource`）。`icons::icon(name: &'static str) -> gpui::Svg`（`svg().path("icons/<name>.svg")`。`name` は `ClassicIcons` の名前。Glass は `glass/<name>`）。色は呼ぶ側が `.text_color()` で付ける
- `build.rs` は `OUT_DIR/icons.rs` に `pub static ICONS: &[(&str, &str)]`（名前と SVG の中身）を書く

- [ ] **Step 1: テストを書く**（`icons.rs`）：`classic_icons_all_present`（`home search browse library play pause next prev down more shuffle repeat add check device share queue back close gear` の 20 個がある）、`line_icon_is_stroked`（`shuffle` の SVG に `stroke-width="1.8"` と `stroke-linecap="round"` があり `fill="none"`）、`fill_icon_is_filled`（`play` に `fill="white"`）、`glass_icons_present`（`glass/lyrics` がある）
- [ ] **Step 2: 失敗を見る**：`cd mac && cargo test icons` → 落ちる
- [ ] **Step 3: 作る**：`build.rs` で `Theme.kt` を読み、`object ClassicIcons`・`object GlassIcons` の中の `val (\w+) = (icon|line)\("([^"]+)"(?:, ([\d.]+)f)?\)` を拾う。`icon` は `<path fill="white" d=…/>`、`line` は `fill="none" stroke="white" stroke-width=<w、無ければ 1.8> stroke-linecap="round" stroke-linejoin="round"`。`viewBox="0 0 24 24"`。`cargo:rerun-if-changed` を付ける。1 つも拾えなければ `panic!`（`Theme.kt` の書き方が変わったのに気づくため）
- [ ] **Step 4: 通る**：`cargo test icons`
- [ ] **Step 5: ミニプレーヤーの ⏮▶⏸⏭ の文字を `icon("prev")` などに替え、実機で形を見る**
- [ ] **Step 6: コミット**：`mac: アイコンを Android の Theme.kt から作る`

### Task 2: 画像を読む口（`http`）

**Files:** Create `mac/src/http.rs`。Modify `mac/Cargo.toml`（`ureq = "3"`）、`mac/src/main.rs`（`application().with_http_client(...)`）

**Interfaces:**
- Produces: `http::ImageClient`（`gpui::http_client::HttpClient` を実装）。`http::allowed(url: &str) -> bool`
- 画面は `img(url)` で画像を出す（gpui が `ImageClient` で読む）。読めなければ `Card2` の四角

- [ ] **Step 1: テストを書く**：`image_host_allowlist`（`https://i.scdn.co/image/ab67…`・`https://mosaic.scdn.co/640/…`・`https://image-cdn-ak.spotifycdn.com/image/…` は true。`http://i.scdn.co/…`・`https://evil.com/i.scdn.co`・`https://i.scdn.co.evil.com/`・`https://user:pw@i.scdn.co/`・`file:///etc/passwd`・空文字は false）、`image_too_large`（8 MB を超える本文は `Err`。読む関数を `read_limited(r: impl Read, max: usize) -> io::Result<Vec<u8>>` に分けて試す）
- [ ] **Step 2: 失敗を見る**
- [ ] **Step 3: 作る**：`send` は `allowed` でなければすぐ `Err`。`ureq` の取得を `std::thread::spawn` で走らせ、`futures::channel::oneshot` で返す。リダイレクトは追わない（追った先が置き場の外になりうる）。`user_agent`・`proxy` は `None`
- [ ] **Step 4: 通る**
- [ ] **Step 5: コミット**：`mac: 画像は Spotify の画像の置き場からだけ読む`

### Task 3: データの形と呼び出し（`model`・`api`）

**Files:** Create `mac/src/model.rs`、`mac/src/api.rs`

**Interfaces:**
- Consumes: `Bridge::call(&self, method: &str, args: Value) -> impl Future<Output = Result<Value, BridgeError>>`
- Produces（`model.rs`。欄の名前は `bridge.js` の返事と同じ。欠けた欄・null・型違いは空の値）:
  - `Card { uri, title, subtitle, image: String, round: bool, kind: String, pinned: bool, color: String }`
  - `Shelf { title: String, items: Vec<Card>, feed: bool }`、`Track { uri, title, artist, image: String, dur: u64 }`
  - `Chip { id, label: String, sub: Vec<Chip> }`
  - `HomeFeed { greeting: String, shortcuts: Vec<Card>, shelves: Vec<Shelf>, chips: Vec<Chip>, shows: Vec<Card>, empty_podcasts: bool }`（JSON は `sections` を `shelves` に、`emptyPodcasts` を `empty_podcasts` に）
  - `Page { kind, uri, title, subtitle, image: String, round: bool, header: bool, description, artist, artist_uri: String, saved: bool, tracks: Vec<Track>, shelves: Vec<Shelf>, date: String }`
  - `Card::parse_list(v: &Value) -> Vec<Card>`、`HomeFeed::parse(&Value)`、`Page::parse(&Value)`、`Track::parse_list(&Value)`
  - `enum Route { Profile(String), Page(String), Play(String) }`、`route(uri: &str) -> Route`
- Produces（`api.rs`。どれも `async fn ...(b: &Bridge, ...) -> Result<_, BridgeError>`）: `home(facet: &str) -> HomeFeed`、`page(uri) -> Page`、`search(q) -> Vec<Card>`、`library() -> Vec<Card>`、`browse() -> Vec<Card>`、`recent() -> Vec<Card>`、`save_recent(uri)`、`remove_recent(uri)`、`play(uri, track: Option<&str>)`、`like(uri, on)`、`follow(uri, on)`、`seek(ms: u64)`、`shuffle(on)`、`repeat(mode: u8)`、`toggle(playing_now: bool)`（`resume` か `pause` を送る。Android の `toggle` と同じく、押したときの表示で決める）

- [ ] **Step 1: テストを書く**：`card_tolerates_nulls`（`{"uri":"spotify:album:a","title":null,"round":"x"}` → title 空・round false）、`home_maps_sections`（`sections[0].items[0].uri` が `shelves[0].items[0].uri` に、`emptyPodcasts:true` が反映）、`page_tolerates_missing`（`{}` → 既定値）、`route_cases`（`spotify:user:abc` → Profile、`spotify:user:abc:playlist:x` → Page、`spotify:album:1`・`spotify:playlist:1`・`spotify:artist:1`・`spotify:page:1`・`spotify:genre:1`・`spotify:user:u:collection` → Page、`spotify:track:1`・`spotify:show:1`・`spotify:episode:1` → Play）、`route_folder_is_not_profile`（`spotify:user:u:folder:f` → Page。段階 2 ではフォルダを開いてもページの読み込みで失敗表示になるだけでよい）、`page_method_by_uri`（`page_method(uri) -> (&str, Value)`：`:collection` を含めば `("liked", {})`、album → `album`、artist → `artist`、page/genre → `genre`、ほかは `playlist`、引数は `{"uri":…}`）、`liked_page_shape`（`liked` の配列から、タイトル「お気に入りの曲」、subtitle `songs(n)`、`saved: true`、kind `playlist` の Page を作る）
- [ ] **Step 2: 失敗を見る**
- [ ] **Step 3: 作る**：`Value` を欄ごとに読む小さな関数（`s(&v, "title")`・`b(&v, "round")`）を使う（`bridge::lenient_state` と同じ考え方）
- [ ] **Step 4: 通る**
- [ ] **Step 5: コミット**：`mac: 画面で使うデータの形と、橋の呼び出し`

### Task 4: 覚えておく結果と言葉（`cache`・`i18n`）

**Files:** Create `mac/src/i18n.rs`。Modify `mac/src/store.rs`、`mac/src/model.rs`

**Interfaces:**
- Produces: `i18n::tr(ja: &'static str, en: &'static str) -> &'static str`、`i18n::songs(n: usize) -> String`（「n曲」/`1 song`・`n songs`）、`i18n::is_ja() -> bool`（起動時に `NSLocale.preferredLanguages` の先頭が `ja` で始まるかを 1 回読む。テストでは `set_lang_for_test`）
- `Store` の `cache_get(key) -> Option<Value>`・`cache_set(key, Value)` を使う（段階 1 にある）。キーは Android と同じ `home`・`library`・`browse`・`player`
- `PageCache`：`model.rs` に、40 件までの LRU（`get(uri) -> Option<Page>`・`put(Page)`）

- [ ] **Step 1: テストを書く**：`cache_roundtrip`（`HomeFeed` を `to_json` で書いて `parse` で読み戻すと同じ）、`page_cache_evicts_oldest`（41 件入れると最初のものが消え、`get` したものは消えにくい）、`songs_ja_en`、`player_cache_is_paused`（`player` に覚えるときは `playing: false` で書く）
- [ ] **Step 2: 失敗を見る**
- [ ] **Step 3: 作る**：`Card`・`Shelf`・`HomeFeed` に `to_json(&self) -> Value` を足す
- [ ] **Step 4: 通る**
- [ ] **Step 5: コミット**：`mac: 前回の結果を覚えて先に出す・日本語と英語`

### Task 5: 移動の状態（`nav`）と左の一覧

**Files:** Create `mac/src/nav.rs`、`mac/src/ui/sidebar.rs`。Modify `mac/src/main.rs`

**Interfaces:**
- Produces: `enum Tab { Home, Search, Library }`、`struct Nav { tab: Tab, stacks: [Vec<String>; 3], player_open: bool, typing: bool }`、`Nav::open(&mut self, uri)`（ページを積む）、`Nav::select(&mut self, tab)`（同じタブなら積み重ねを空に）、`Nav::back(&mut self) -> bool`（戻れたら true）、`Nav::top(&self) -> Option<&str>`
- 戻る順（Android と同じ）：全画面プレーヤー → 検索の入力 → ページを 1 つ戻す → ホーム以外のタブならホームへ
- 左の一覧：上に ホーム・検索・ライブラリ（アイコン 24、文字 14、選択中は `Fg`、ほかは `Sub`）、区切り線、その下にライブラリの中身（画像 40・タイトル 14・subtitle 12。押すと `open`）。幅 240、背景 `Bg`

- [ ] **Step 1: テストを書く**：`select_same_tab_clears_stack`、`back_order`（プレーヤーを開いて検索の入力中でページが 2 枚：back で プレーヤー → 入力 → ページ → ページ → ホームへ → false）、`tabs_keep_own_stacks`
- [ ] **Step 2: 失敗を見る**
- [ ] **Step 3: 作る**：`Root` に `nav: Nav` を持たせ、⌘[・Esc・マウスの戻るボタンで `back`。⌘F で検索タブの入力を開く。`route` の結果で `Profile` は `ui.todo profile`、`Play` は `api::play`
- [ ] **Step 4: 通る**。実機で左の一覧が出て、押すとタブが替わる
- [ ] **Step 6: コミット**：`mac: 左の一覧と、タブ・ページの積み重ね・戻る`

### Task 6: 共通の部品

**Files:** Create `mac/src/ui/parts.rs`

**Interfaces:**
- Produces: `cover(url: &str, size: f32, round: bool) -> impl IntoElement`（角 4、round なら円、無ければ `Card2`）、`shelf_row(shelf: &Shelf, c: Colors, on_open: Rc<dyn Fn(&str, &mut App)>) -> impl IntoElement`（見出し 22 太字、カード幅 150・画像 150・タイトル 14・subtitle 13 の `Sub` 2 行・間 12、横に流す）、`track_row(t: &Track, index: Option<usize>, current: bool, c, on_click) -> impl IntoElement`（画像 48・16/13、`current` ならタイトル `Accent`）、`loading_dots(c) -> impl IntoElement`（10 の点 3 つ、1200 ms 周期、160 ms ずらし）、`placeholder(text, c)`（中央 `Sub` 15）、`chip(label, selected, c, on_click)`（14、左右 14・上下 7、角丸、選択中は `Accent` に `OnAccent`、ほかは `Card2`）、`fmt_time(ms: u64) -> String`（`m:ss`）

- [ ] **Step 1: テストを書く**：`fmt_time_cases`（0 → `0:00`、61000 → `1:01`、3_600_000 → `60:00`）
- [ ] **Step 2〜4: 失敗 → 作る → 通る**
- [ ] **Step 5: コミット**：`mac: 画面の共通の部品`

### Task 7: ホーム

**Files:** Create `mac/src/ui/home.rs`

**Interfaces:**
- Consumes: `api::home`、`HomeFeed`、`parts::*`、`store` の `home`
- 中身（上から。下の余白 170）：
  1. 上の帯：チップ「すべて/All」と `chips`。選んだチップの右に `sub` がつながる。もう一度押すと親に戻る。facet を替えたら先頭に戻し、覚えていなければ高さ 300 の `loading_dots`
  2. ショートカット：2 列、高さ 48、画像 48・角 4、`Card2`、タイトル 13 太字 2 行
  3. 見出し 22 太字：podcast のチップのときは「最新エピソード/New episodes」、先頭の棚がタイトルの無い feed なら「最新リリース/New releases」
  4. フォロー中の番組が無いとき（`empty_podcasts`）：`Surface` の角 10 の箱に「フォローしているポッドキャストはありません」「お気に入りをフォローして、最新情報を逃さずチェックしましょう。」とボタン「ポッドキャストをブラウズ」（検索タブへ）
  5. `shows`：100 のタイル（角 6）を横に、最後に「＋」（検索タブへ）
  6. 棚（`shelf_row`）。feed の棚は段階 2 では `shelf_row` と同じ形で出す（Android の `FeedCard` は段階 3）
- 状態：中身が無く失敗 →「読み込めませんでした/Couldn't load」、読み込み中 → `loading_dots`。失敗しても前の中身があればそのまま。準備ができたら（`bready`）読み直す。facet ごとの結果はメモリに持つ

- [ ] **Step 1: 作る**（画面は単体テストを書かない。中身の決め方は Task 3・4 のテストで押さえてある）
- [ ] **Step 2: 実機で確かめる**：ホームが出て、チップで替わり、カードを押すとページが開く（Task 10 の前は `ui.todo page` のログ）
- [ ] **Step 3: コミット**：`mac: ホーム`

### Task 8: ライブラリ

**Files:** Create `mac/src/ui/library.rs`、`mac/src/library_view.rs`（絞り込みと並べ替え）

**Interfaces:**
- Produces: `enum Sort { Recent, Alpha, Creator }`（押すたびにこの順で巡る）、`fn view(items: &[Card], filter: Option<&str>, sort: Sort, query: &str) -> Vec<Card>`（どの並びでも `pinned` が先。`filter` は `kind` が `playlist`・`show`・`album`・`artist`。`query` は title と subtitle の部分一致、大文字小文字を区別しない。Creator は subtitle の「•」より後で並べる）
- 先頭に必ず「お気に入りの曲」（`spotify:collection:tracks`、紫→ミントのグラデーションに ♥）
- 帯：「マイライブラリ/Your Library」24、虫眼鏡（ライブラリの中を検索。「マイライブラリを検索」と「キャンセル」）、＋（`ui.todo create`）。チップ（プレイリスト・ポッドキャスト・アルバム・アーティスト。選ぶとそれだけ残り左に ×）。区切り線。並べ替えと、リスト／グリッドの切り替え
- 行：リストは画像 56・16/13、ピン留めは `Accent` のピン。グリッドは 3 列の正方形・13/12

- [ ] **Step 1: テストを書く**：`pinned_first_any_sort`、`filter_by_kind`、`query_matches_subtitle`、`sort_cycles`
- [ ] **Step 2〜4: 失敗 → 作る → 通る**
- [ ] **Step 5: 画面を作り、実機で確かめる**。左の一覧も同じ `library()` の結果を使う
- [ ] **Step 6: コミット**：`mac: ライブラリ`

### Task 9: 検索

**Files:** Create `mac/src/ui/search.rs`、`mac/src/debounce.rs`

**Interfaces:**
- Produces: `struct Debounce { seq: u64 }`、`fn bump(&mut self) -> u64`、`fn is_current(&self, seq: u64) -> bool`（返事が来たとき、いまの番号でなければ捨てる）。待つ長さ 220 ms
- 入力前：「検索/Search」24 太字、白い欄（高さ 46・角 6・虫眼鏡 24・「何を聴きたいですか？/What do you want to listen to?」`#6A6A6A` 16 太字）、余白 16、ジャンルのタイル 2 列（高さ 46・角 4・背景は subtitle の色・タイトル白 13 太字・右下に 42 の画像を 25° 回して (8, 6) ずらす。gpui で回せなければ回さずに置き、Ruling に残す）。`browse` は覚えた中身を先に出す
- 入力中：開いたら `recent` を読み、入力欄にフォーカス。空なら「最近の検索/Recent searches」と各行の ×（`remove_recent`）。打ったら 220 ms 後に `search`。絞り込み「すべて・曲・アーティスト・プレイリスト・アルバム・ポッドキャスト」は `kind` で手元で絞る。無ければ「「q」に一致するものは見つかりませんでした/No results found for "q"」。行は画像 56・16/13。選ぶと `save_recent` してから `open`
- 入力欄：gpui 0.3 に入力欄の部品は無いので、`EntityInputHandler` で 1 行の入力を作る（日本語の変換も通す）

- [ ] **Step 1: テストを書く**：`debounce_keeps_last`（3 回 bump して、最後の番号だけ current）、`stale_result_dropped`
- [ ] **Step 2〜4: 失敗 → 作る → 通る**
- [ ] **Step 5: 画面を作り、実機で確かめる**：日本語で打てる（変換中の文字が出る）、結果が出る、押すと開く・鳴る
- [ ] **Step 6: コミット**：`mac: 検索`

### Task 10: ページ

**Files:** Create `mac/src/ui/page.rs`

**Interfaces:**
- Consumes: `api::page`、`PageCache`、`PlayerState`（`context_uri`・`uri`・`playing`）
- ヘッダー：genre は subtitle の色から `Bg` へのグラデーションに 32 のタイトル。header 画像のある artist は幅に対して 1.25:1 の画像と暗くするグラデーションに 44 のタイトル。ほかは `Surface` から `Bg` へのグラデーション、画像 240（round なら円）、タイトル 24 太字、description（`Sub` 13、2 行）、artist（13 太字、押すとアーティストのページ）
- 操作の帯：artist は「フォローする/Follow」「フォロー中/Following」、ほか（collection 以外）は ＋/✓（`follow`）、⋮（`ui.todo menu`）、右端に `Accent` の再生ボタン 54（このページを再生中なら `toggle`、collection なら `play(uri, 先頭の曲)`、ほかは `play(uri)`）
- 曲：artist は「人気曲/Popular」20 と番号。押すと artist なら `play(曲)`、ほかは `play(ページ, 曲)`。その下に棚
- 上の帯：高さ 52、戻る 40（`#66000000` の円）。400 より下へ流れたら帯を `Surface` にし、タイトル 16 を出す
- 状態：覚えていればすぐ出して裏で読み直す。無ければ `loading_dots`、失敗は「読み込めませんでした」

- [ ] **Step 1: 作る**
- [ ] **Step 2: 実機で確かめる**：アルバム・プレイリスト・アーティスト・ジャンル・お気に入りの曲が開き、曲を押すと鳴る。戻るで戻る
- [ ] **Step 3: コミット**：`mac: ページ（アルバム・プレイリスト・アーティスト・ジャンル・お気に入りの曲）`

### Task 11: ミニプレーヤーと全画面プレーヤー

**Files:** Modify `mac/src/ui/mini_player.rs`。Create `mac/src/ui/player.rs`、`mac/src/seek.rs`

**Interfaces:**
- Produces: `struct Seek { dragging: Option<f32> }`、`fn shown_ms(&self, s: &PlayerState) -> u64`（ドラッグ中はつまみの位置、ほかは `position_now`）、`fn release(&mut self, dur: u64) -> Option<u64>`（離したときに送る ms。0〜dur に収める）
- `PlayerState::context_label() -> &'static str`（`spotify:album:` → アルバムから再生中/Playing from album、`spotify:artist:` → アーティストから再生中、`:collection` を含む → お気に入りの曲から再生中、`spotify:show:` → ポッドキャストから再生中、ほかで空でない → プレイリストから再生中、空 → 再生中/Now playing）
- ミニプレーヤー（下、左右 8、角 6、`Surface`、高さ 56、押すと全画面）：画像 40、「曲名 • アーティスト」14 太字、2 行目は再生先の機器名（`Accent` 太字）か「この Mac/This Mac」、デバイス（`ui.todo devices`）、＋/✓（`like`）、再生／一時停止（`toggle`。表示を先に替え、失敗したら戻す）、下に 2 の進み具合（500 ms ごと）
- 全画面（窓いっぱい。`Surface` から `Bg` へのグラデーション、左右 24）：⌄ で閉じる、中央に `context_label`（11）と `context_name`（13 太字）、⋮（`ui.todo menu`）。ジャケットは正方形・角 8（窓に合わせて最大 480）。曲名 22 太字・アーティスト 16・＋/✓ 28。シーク（250 ms ごと、ドラッグ中は表示だけ、離して `seek`。線 4・つまみ 12、下に経過と長さ 11）。shuffle（オンで `Accent`）・前・再生（白い丸 66）・次・repeat（0→1→2、1 以上で `Accent`、2 は小さい「1」）。下にデバイス・共有（`open.spotify.com/track/ID` をクリップボードへ）・キュー（`ui.todo queue`）
- 起動したら `player` に覚えた曲を一時停止で出す

- [ ] **Step 1: テストを書く**：`seek_release_clamps`、`shown_while_dragging`、`context_labels`
- [ ] **Step 2〜4: 失敗 → 作る → 通る**
- [ ] **Step 5: 実機で確かめる**：シークのドラッグ・shuffle・repeat・like・共有が効く。キーボードのスペースで再生・一時停止
- [ ] **Step 6: コミット**：`mac: ミニプレーヤーと全画面プレーヤー`

### Task 12: 仕様書と、通しの確かめ

**Files:** Modify `docs/spec/13-mac-host.html`、`docs/superpowers/specs/2026-12-22-macos-app-design.md`（段階 2 の済み）

- [ ] **Step 1: 仕様書に書く**：Mac の画面の並び（左の一覧・下のミニプレーヤー）、戻る操作（⌘[・Esc・マウスの戻る）、⌘F、アイコンは `Theme.kt` から作ること、画像の取得の制限（置き場・8 MB・リダイレクトを追わない）
- [ ] **Step 2: 通しで確かめる**：起動 → ホーム → チップ → アルバム → 曲を鳴らす → 全画面 → シーク → 戻る → 検索で日本語 → アーティスト → ライブラリの絞り込み・並べ替え。窓を隠して 10 分鳴らし、メモリを `footprint` で測ってログに残す
- [ ] **Step 3: コミット**：`仕様書：Mac の主な画面`
