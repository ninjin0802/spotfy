# Mac 版 段階 3（残りの画面） Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Android の Classic にある残りの画面（設定・ドロワー・最近・新着・プロフィール・歌詞・キュー・おやすみタイマー・デバイス・「⋮」のメニュー・作成・フィードのカード・ジャケットの色）を Mac 版にそろえる。

**Architecture:** 段階 2 と同じく `Root`（`mac/src/main.rs`）が状態を持ち、画面は `mac/src/ui/*.rs` の関数。Android の下から出るシートは、Mac では窓の上に重ねる「シート」（`ui/sheet.rs`）にする。ドロワーから開く画面は、ナビの積み重ねに `app:` で始まる名前で積む。画面にしない決まり（行の決め方・時刻・色の計算）は、画面の外の小さな関数にしてテストする。

**Tech Stack:** Rust、gpui 0.3、objc2 0.6、serde_json、image（gpui が既に使っている 0.25）。

**Spec:** `docs/superpowers/specs/2026-12-22-macos-app-design.md`（段階 3）、`docs/spec/13-mac-host.html`。見た目と言葉は Android の `Sheets.kt`・`Extras.kt`・`DrawerScreens.kt`・`Player.kt`・`SettingsScreen.kt`・`NativeApp.kt`（`Drawer`）・`HomeScreen.kt`（`FeedCard`）・`Components.kt`（`rememberArtColor`・`Avatar`）が正。

## Global Constraints

- 色・文字の大きさ・余白は Android の Classic と同じ数（dp をそのまま px）。言葉は Android の `tr(ja, en)` をそのまま使う
- アイコンは Android のパスを `build.rs` で読む（写しを持たない）。足すもの：`Sheets.kt` の `MenuIcons`（`menu/`）・`DevIcons`（`dev/`）、`Extras.kt` の `QIcons`（`q/`）、`NativeApp.kt` の `DrawerIcons`（`drawer/`）、`HomeScreen.kt` の `FeedIcons`（`feed/`）
- 橋の呼び出しは Android の `Bridge.kt` と同じ名前・引数（`mac/src/api.rs` に足す）
- Glass は段階 4。設定の「テーマ」の選択は段階 4 まで出さない
- 最適化（画像の取得の使い回し・メモリ）は最後の段階に回す（利用者の指示）
- トークン・Cookie をログに残さない。外へ出る通信は Spotify と画像の置き場だけ
- Android にしかない物は出さない：モバイルデータの音質・スピーカー／イヤホンの切り替え・アプリの更新・画面の向き

## Review Focus

- **歌詞が無い・同期していない・最初の行より前の位置**：落ちずに「この曲の歌詞はありません」や全部白の行を出す → Task 7 の `lyrics_line_cases`
- **設定を変えたとき**：再起動しなくても効く（広告の処理・ギャップレス・クロスフェード・音質）。壊れた値（`crossfade` が数でない）は 0 として扱う → Task 2 の `crossfade_value`、`mac/tests/shim-test.mjs` の `setting_updates_live`
- **ジャケットの色が取れない（白黒・小さい・読めない）**：`#3A3A3A` のまま → Task 6 の `art_color_gray_and_fallback`
- **キューの並べ替えを端まで動かしたとき**：範囲の外へ出ない。動かさずに離したら何も送らない → Task 9 の `drop_index_clamps`
- **おやすみタイマーを掛け直したとき**：前のタイマーは止まり、残りの分は切り上げ → Task 10 の `sleep_minutes_left`

---

### Task 1: シートとお知らせ（土台）

**Files:** Create `mac/src/ui/sheet.rs`、`mac/src/toast.rs`。Modify `mac/src/main.rs`、`mac/build.rs`

**Interfaces:**
- Produces: `enum Sheet { Menu(MenuTarget), Devices, Queue, Timer, Create, EditProfile }`（`Root.sheet: Option<Sheet>`）。`fn sheet(root, title: Option<&str>, body: AnyElement, cx) -> AnyElement`：窓いっぱいの `#00000099` の上に、下寄せの幅 480（窓が狭ければ全幅）・角 12・`Surface` の板、上に `Grip`（36×4・`#6A6A6A`）。外を押すか Esc で閉じる
- Produces: `struct Toast { text: String, until: Instant }`、`fn visible(&self, now: Instant) -> bool`。`Root::toast(text, cx)` は 2.5 秒出す（下中央、ミニプレーヤーの上、`#FFFFFF` に黒 14）
- `build.rs` に上の 5 つのアイコンの組を足す（名前の前に `menu/` など）

- [ ] **Step 1: テスト**：`toast_expires`（2.5 秒後に見えない）、`icons::tests` に `menu/share`・`dev/speaker`・`q/timer`・`drawer/history`・`feed/mute` があること
- [ ] **Step 2〜4: 失敗 → 作る → 通る**（`cd mac && cargo test`）
- [ ] **Step 5: Back の順に「シート」を足す**（シート → 全画面プレーヤー → …）。`nav` ではなく `Root::go_back` の最初で `sheet.take()`
- [ ] **Step 6: コミット** `mac: シートとお知らせの土台`

### Task 2: 設定

**Files:** Create `mac/src/ui/settings.rs`、`mac/src/settings.rs`。Modify `mac/src/shim.js`、`mac/tests/shim-test.mjs`、`mac/src/main.rs`、`mac/src/i18n.rs`

**Interfaces:**
- 開き方：ドロワーの「設定とプライバシー」、⌘,、アプリのメニュー「設定…」。ナビに `app:settings` を積み、中のページは `app:settings:<page>`（`account`・`look`・`playback`・`quality`・`language`・`about`）
- 見出し：高さ 56、戻る 24、題 17 太字（Android の `when (page)` と同じ言葉）
- 行：`SettingRow`（題 16・説明 13 `Sub`、余白 16/12）、`SwitchRow`（余白 16/10、スイッチは入で `Accent`）、`RadioRow`（22 の丸、選ぶと `Accent` に 9 の `Bg` の点、`very_high` は 40% の薄さで押せない）、`Section`（15 太字、上 20・下 4）
- 一覧（Android と同じ並び）：アカウント（名前・ログアウト）／コンテンツと表示（テーマカラー 9 色の 44 の丸・5 つで折り返す、AMOLED ブラック）／再生（バックグラウンド再生「窓を閉じても再生を続ける」、広告をブロック、起動時に再生の準備、ギャップレス、クロスフェード＋1〜12 秒のつまみ）／メディアの音質（Wi-Fi の段だけ。`QUALITIES` の 5 つ、「いま再生中の音質」は `bitrate`）／言語（`LANGUAGES`）／デバッグログ（「ログを Finder で表示」：`~/Library/Logs/spotfy` を開く）／このアプリについて（名前・版 `CARGO_PKG_VERSION`・非公式の断り）
- Produces: `fn crossfade_value(s: &str) -> u8`（数でなければ 0、13 以上は 12）、`Root::set_setting(name, value, cx)`：`store.set` → `__native.applySetting(name, value)` を eval → `gapless`・`crossfade`・`quality` は橋も呼ぶ（Android の `MainActivity.setSetting` と同じ）→ `accent`・`amoled` は `colors` を作り直す → `lang` は `i18n` を替えて全部を描き直す
- `shim.js`：`__native.applySetting(name, value)` を足す（ページ内の設定だけ替え、アプリへは送り返さない）
- ログアウト：WebKit の Cookie とデータを消し、ログインページを読む（利用者が押したときだけ）
- `i18n`：設定 `lang`（`""`・`ja`・`en`）が空でなければそれを使う

- [ ] **Step 1: テスト**：`crossfade_value`（`"5"→5`、`"x"→0`、`"99"→12`、`""→0`）、`lang_setting_overrides`、shim-test の `setting_updates_live`（`applySetting('adblock','false')` のあと `getSetting('adblock')` が `'false'`、`send` は呼ばれない）
- [ ] **Step 2〜4: 失敗 → 作る → 通る**（`cd mac && cargo test`、`node mac/tests/shim-test.mjs`）
- [ ] **Step 5: 実機で**：テーマカラーを替えると全体の色が変わる、ギャップレスを切るとログに `gapless` の呼び出し、再起動しても残る
- [ ] **Step 6: コミット** `mac: 設定`

### Task 3: アバターとドロワー

**Files:** Create `mac/src/ui/drawer.rs`。Modify `mac/src/ui/sidebar.rs`、`mac/src/api.rs`、`mac/src/main.rs`

**Interfaces:**
- `api::user(b) -> R<Option<User>>`（`User { name, image }`、`cache` の `user` に覚える）。準備ができたら読む
- `Avatar`：丸、地 `#E8A87C`、画像が無ければ名前の 1 文字（黒・太字・大きさ/2.2）
- 左の一覧の上（ホームの上）にアバター 32 と名前。押すとドロワー：左から幅 310・地 `#1F1F1F`。アカウントのカード（角 8・地 `#2A2A2A`、アバター 52・名前 20 太字・「プロフィールを表示」13 `Sub`）、項目（26 のアイコン・16、余白 20/14）「最近」「あなたへのおすすめ新着」「設定とプライバシー」。「アカウントを追加する」は出さない（Mac では使わない。Ruling に残す）
- 外を押すか Esc で閉じる

- [ ] **Step 1: テスト**：`user_parses`（`{"name":"a","image":""}` と `null`）、`avatar_initial`（`""`→`""`、`"にんじん"`→`"に"`。文字単位で切る）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: アバターとドロワー`

### Task 4: 最近と新着

**Files:** Create `mac/src/ui/recents.rs`、`mac/src/ui/whats_new.rs`、`mac/src/days.rs`。Modify `mac/src/model.rs`、`mac/src/api.rs`

**Interfaces:**
- `Recent { uri, at: i64, title, artist, image, round }`、`api::recents`（`cache` の `recents` に覚え、先に出す）、`api::whats_new(b, type: &str)`（`""`・`"music"`・`"podcast"`）
- 見出し（戻る 22・題 22 太字）。最近は日ごとの見出し 18 太字、行は画像 56（アーティストは丸、お気に入りの曲は `#5038A0` に ♥）・16/13、2 行目は種類（プレイリスト・アルバム・アーティスト）＋「 • アーティスト」
- Produces: `fn day_label(at_ms: i64, today: time::Date) -> String`（今日・昨日・それより前は `YYYY/MM/DD`（ja）/`Mon D, YYYY`（en））、`fn kind_label(uri) -> &str`
- 新着はチップ（すべて・音楽・ポッドキャスト）と Task 13 の `feed_card`。空なら「フォロー中のアーティストや番組の新着はまだありません」

- [ ] **Step 1: テスト**：`day_label_today_yesterday_date`、`kind_label_cases`、`recent_tolerates_missing`
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: 最近と新着`

### Task 5: プロフィール

**Files:** Create `mac/src/ui/profile.rs`。Modify `mac/src/model.rs`、`mac/src/api.rs`、`mac/src/main.rs`

**Interfaces:**
- `Profile { id, mine, following: bool, name, image, followers: u32, following_count: u32, playlists: Vec<Card>, artists: Vec<Card> }`、`api::profile(b, id: Option<&str>)`、`api::follow_list(b, id, followers: bool)`、`api::follow_user(b, uri, on)`、`api::edit_profile(b, name: Option<&str>)`
- 開き方：ドロワーのカード（自分）、`Route::Profile(uri)`（ほかの人）→ `app:profile:<id>`（自分は `app:profile:`）
- 上はジャケットの色（Task 6）から `Bg` への縦のグラデーション、アバター 112、名前 26 黒、「N人のフォロワー • N人をフォロー中」13 `Sub`（押すと一覧 `app:follows:<id>:<followers|following>`）、自分なら「編集」（`Fg` 20% の丸）、ほかの人なら「フォローする／フォロー中」。下に「プレイリスト」「最近聴いたアーティスト」（20 太字）、行は画像 56・16/13
- 編集のシート：名前だけ（30 文字まで、空なら保存できない）。写真の変更は出さない（Ruling：ファイルを選ぶ窓が要る。後で）

- [ ] **Step 1: テスト**：`profile_tolerates_missing`、`profile_id_from_route`（`spotify:user:abc`→`abc`）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: プロフィール`

### Task 6: ジャケットの色

**Files:** Create `mac/src/art_color.rs`。Modify `mac/Cargo.toml`（`image = { version = "0.25", default-features = false, features = ["jpeg", "png", "webp"] }`）、`mac/src/main.rs`、`mac/src/ui/player.rs`、`mac/src/ui/page.rs`

**Interfaces:**
- Produces: `fn art_color(rgb_pixels: &[[u8; 3]]) -> u32`：彩度で重みを付けた平均の色相・彩度・明るさを出し、明るさを 0.42 まで、彩度を 0.75 までに抑える（Android の `Palette` の暗く鮮やかな色の代わり）。彩度がほぼ無い（平均 < 0.08）なら灰色のまま明るさだけ抑える。画素が無ければ `0x3A3A3A`
- `Root.art: HashMap<String, u32>`。`fn art(&mut self, url, cx) -> u32`：無ければ `0x3A3A3A` を返し、裏で `http::fetch` → 64×64 に縮めて計算 → 覚えて描き直す
- 使う所：全画面プレーヤーの背景（色 → `Bg` の縦グラデーション）、プレイリスト・アルバムのページの上（段階 2 で `Surface` にした所）、プロフィールの上、歌詞の背景（橋の `bg` が 0 のとき）

- [ ] **Step 1: テスト**：`art_color_red`（赤ばかり → 色相は赤、明るさ ≤ 0.42）、`art_color_gray_and_fallback`（灰色 → 灰色、空 → `0x3A3A3A`）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: ジャケットの色`

### Task 7: 歌詞

**Files:** Create `mac/src/lyrics.rs`、`mac/src/ui/lyrics.rs`。Modify `mac/src/api.rs`、`mac/src/ui/player.rs`、`mac/src/main.rs`

**Interfaces:**
- `Lyrics { synced: bool, lines: Vec<(u64, String)>, bg: u32 }`、`api::lyrics(b, uri, image)`。曲が変わったら読み直す（`spotify:track:` のときだけ）
- Produces: `fn lyrics_line(l: &Lyrics, pos_ms: u64) -> Option<usize>`（同期していなければ None、最初の行より前も None）、`fn lyrics_bg(l: Option<&Lyrics>, tint: u32) -> u32`
- 全画面プレーヤーを縦に流せるようにし、下に「歌詞」のカード（角 10・余白 16、題 16 太字、いまの行の 1 つ前から 6 行・20 太字・行の高さ 26。いまの行は白、過ぎた行は `#B3FFFFFF`、先の行は黒 55%。同期していなければ全部白）。押すと歌詞の全画面（下向きの矢印 26、曲名 14 太字・アーティスト 12 `#CCFFFFFF`、行は 26 太字・行の高さ 34、いまの行が上から 3 行目に来るよう送る）。無ければ「この曲の歌詞はありません」

- [ ] **Step 1: テスト**：`lyrics_line_cases`（同期なし → None、0 ms で最初の行が 1000 ms → None、1500 ms → Some(0)、最後より後 → 最後）、`lyrics_bg_uses_tint_when_zero`、`lyrics_tolerates_missing`
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: 歌詞`

### Task 8: プレーヤーの下のカード

**Files:** Modify `mac/src/ui/player.rs`、`mac/src/api.rs`、`mac/src/model.rs`

**Interfaces:**
- `About { uri, name, image, listeners: u64, saved, bio }`、`api::about(b, uri)`、`api::next_up(b) -> R<Option<Track>>`
- 歌詞のカードの下に「アーティストについて」（角 10・地 `#242424`、画像の高さ 200、名前 17 太字、月間リスナー（ja は 1 万以上で「N.N万人の月間リスナー」）、フォローの丸ボタン `#33FFFFFF`、紹介 14 `Sub` 3 行）、「次に再生」（画像 48・15/13）
- Produces: `fn listeners_label(n: u64) -> String`

- [ ] **Step 1: テスト**：`listeners_label_cases`（ja：9999→「9,999人の月間リスナー」、12345→「1.2万人の月間リスナー」。en：12345→「12,345 monthly listeners」）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: プレーヤーの下のカード`

### Task 9: キュー

**Files:** Create `mac/src/ui/queue.rs`、`mac/src/queue.rs`。Modify `mac/src/api.rs`、`mac/src/main.rs`

**Interfaces:**
- `QItem { uri, uid, title, artist, image }`、`Queue { current: Option<QItem>, queued, next, context }`、`api::queue_list`（橋は `queueList`）、`skip_to`、`unqueue`、`reorder(item, target, after)`
- 開き方：全画面プレーヤーの「≡」。シートの高さは窓の 92%。上に「次に再生」18 太字と「◯◯ を再生中」、右に「編集／完了」。行は高さ 60・画像 48・15/13、いまの曲は `Accent`。編集中は左に `#E91429` の −（`unqueue`）、右に 22 の ≡ をつかんで上下に動かす。下にシャッフル・リピート・タイマー（24 のアイコンと 12 の言葉、入なら `Accent`）
- Produces: `fn drop_index(from: usize, dy_px: f32, row_h: f32, len: usize) -> usize`（半分の行を越えるごとに 1 つ動き、0〜len-1 に収める）、`fn reorder_args(list_after_move: &[QItem], to: usize, from: usize) -> Option<(QItem, QItem, bool)>`（Android の `onMove` と同じ：下へ動かしたら前の行の後ろ、上へなら次の行の前。動かなければ None）
- 曲が変わったら読み直す。操作の 300 ms 後にも読み直す

- [ ] **Step 1: テスト**：`drop_index_clamps`（上の端・下の端・半分未満は動かない）、`reorder_args_cases`（下へ・上へ・同じ所 → None）、`queue_tolerates_missing`
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: キュー`

### Task 10: おやすみタイマー

**Files:** Create `mac/src/sleep.rs`、`mac/src/ui/timer.rs`。Modify `mac/src/main.rs`

**Interfaces:**
- Produces: `struct SleepTimer { ends_at: Option<Instant> }`、`fn minutes_left(&self, now) -> u64`（残りの分を切り上げ、過ぎたら 0）。`Root::set_timer(min: u64, cx)`：前のタスクを落として新しく掛ける。0 なら切る。時間が来たら `pause` を呼んで切る
- シート：「おやすみタイマー」18 太字、掛かっていれば「あと N 分で停止」13 `Accent`、5分・10分・15分・30分・45分・1時間（16、余白 20/14）、掛かっていれば「タイマーをオフにする」。お知らせ「N分後に停止します」「タイマーをオフにしました」

- [ ] **Step 1: テスト**：`sleep_minutes_left`（ちょうど 5 分 → 5、4 分 1 秒 → 5、過ぎた → 0、掛けていない → 0）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**（5 分を掛けて残りの表示を見て、オフにする）
- [ ] **Step 6: コミット** `mac: おやすみタイマー`

### Task 11: デバイス

**Files:** Create `mac/src/ui/devices.rs`。Modify `mac/src/api.rs`、`mac/src/model.rs`、`mac/src/main.rs`

**Interfaces:**
- `Devices { self_id, active, list: Vec<Device { id, name, kind }> }`、`api::devices`、`api::transfer(b, id) -> R<bool>`
- 開き方：ミニプレーヤーと全画面プレーヤーのデバイスのボタン。開いているあいだ 2 秒ごとに読み直す（閉じたら止める）
- 「デバイスに接続」18 太字。1 行目は「この Mac」（パソコンのアイコン、状態は 接続中… / 再生中 / この Mac で再生）、区切り線、ほかのデバイス（アイコン 32・名前 16・状態 13、再生中は `Accent`、無ければ「ほかのデバイスは見つかりませんでした」）、下に説明 13 `Sub`
- Produces: `fn device_icon(kind: &str) -> &'static str`（Android の `DevIcons.of` と同じ振り分けで `dev/phone`・`dev/speaker`・`dev/tv`・`dev/computer`）

- [ ] **Step 1: テスト**：`device_icon_cases`（`smartphone`・`speaker`・`tv`・`""`）、`devices_tolerates_missing`
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**（ほかの端末へ移して戻す）
- [ ] **Step 6: コミット** `mac: デバイス`

### Task 12: 「⋮」のメニューと作成

**Files:** Create `mac/src/ui/menu.rs`、`mac/src/ui/create.rs`。Modify `mac/src/api.rs`、`mac/src/ui/page.rs`、`mac/src/ui/player.rs`、`mac/src/ui/parts.rs`（曲の行に ⋮）、`mac/src/ui/library.rs`

**Interfaces:**
- `enum MenuTarget { Track { track: Track, liked: Option<bool> }, Page { uri, title, subtitle, image, artist_uri, artist } }`
- `api::track_info(b, uri) -> TrackInfo { album, album_name, artist, artist_name, liked }`、`api::in_library`、`api::add_to_queue`（橋は `queue`）、`api::create_playlist(b, name) -> R<String>`、`api::create_folder`
- 曲：見出し（画像 52・16 太字/13）、シェア（リンクをクリップボードへ。お知らせ「リンクをコピーしました」）、お気に入りの曲に追加／削除（紫→ミントの 26 の四角に ♥）、[次に再生] に追加、アルバムに移動、アーティストに移動（`track_info` を待つ。無ければ「アルバムが見つかりませんでした」）
- ページ：シェア、マイライブラリに追加／削除（アーティストはフォローする／やめる。`in_library` が分かるまで出さない）、[次に再生] に追加、アーティストに移動（あれば）
- 行は 26 のアイコン（`Sub`）・16、余白 20/14
- 作成（ライブラリの＋）：プレイリスト・フォルダの 2 行（56 の丸 `Surface2`・16 太字/13）→ 名前の入力（28 太字・中央）と「作成」（`Accent` の丸）。プレイリストを作ったらそのページを開く。空の名前は作らない
- Produces: `fn share_url(uri: &str) -> Option<String>`（`spotify:<kind>:<id>` → `https://open.spotify.com/<kind>/<id>`、形が違えば None）

- [ ] **Step 1: テスト**：`share_url_cases`（track・album・artist・playlist・`spotify:user:x` → None・`""` → None）、`track_info_tolerates_missing`
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**（段階 2 の `todo("menu")`・`todo("create")` が無くなる）
- [ ] **Step 6: コミット** `mac: メニューと作成`

### Task 13: フィードのカード

**Files:** Modify `mac/src/ui/home.rs`、`mac/src/ui/parts.rs`

**Interfaces:**
- Produces: `fn feed_card(key, card: &Card, title: &str, root, cx) -> AnyElement`（Android の `FeedCard`）：地は `card.color` を 0.62 倍した色（無ければ `Card2`）、角 8・余白 16、画像 88、アルバムならページを読んで曲数と曲名・「N 日前」、プレビュー（`#22000000` の丸、ミュートのアイコン）、＋／✓（`follow`）、白い 42 の再生。⋮ は Task 12 のメニュー
- Produces: `fn ago(iso_date: &str, today: time::Date) -> String`（今日・N 日前・N週間前・Nか月前・N年前）
- ホームの `feed: true` の棚と、新着（Task 4）で使う

- [ ] **Step 1: テスト**：`ago_cases`（0・3・10・45・400 日、壊れた日付 → `""`）、`feed_bg_darkens`（`#808080` → 0.62 倍）
- [ ] **Step 2〜5: 失敗 → 作る → 通る → 実機で**
- [ ] **Step 6: コミット** `mac: フィードのカード`

### Task 14: 仕様書と、通しの確かめ

**Files:** Modify `docs/spec/13-mac-host.html`、`docs/superpowers/specs/2026-12-22-macos-app-design.md`（段階 3 を済みに）

- [ ] **Step 1: 仕様書**：シートの出し方と閉じ方、設定の効き方（`applySetting`）と Mac に無い項目、ドロワーと `app:` の画面、ジャケットの色の計算、出さない物（アカウントの追加・写真の変更）
- [ ] **Step 2: 通しで**：ドロワー → プロフィール → フォロワー → 戻る → 最近 → 新着 → 設定でテーマカラーとクロスフェードを替える → 全画面で歌詞 → キューで並べ替え → タイマー → デバイス → ⋮ でキューに追加 → 新しいプレイリスト
- [ ] **Step 3: コミット** `仕様書：Mac の残りの画面`
