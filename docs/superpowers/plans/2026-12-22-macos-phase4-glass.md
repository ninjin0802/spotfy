# Mac 版 段階 4（Glass のテーマ） Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Android の Glass テーマ（Apple Music の見た目）を Mac 版に入れ、設定で Classic と切り替えられるようにする。

**Architecture:** 色は `theme::choose` が設定と Mac のライト／ダークから決め、`Colors` に `glass`・`light` を持たせる。画面は、形が大きく違うもの（ホーム・見つける・ライブラリ・ページ・プレーヤー）だけ `ui/glass.rs`・`ui/glass_player.rs` に分け、ほかは今の関数の中で `c.glass` を見て分ける。すりガラスは窓ごとのぼかし（gpui の `Blurred`）で、左の一覧と下のプレーヤーの帯だけ透かす。

**Tech Stack:** Rust、gpui 0.3

**Spec:** `docs/superpowers/specs/2026-12-22-macos-app-design.md`（段階 4）、`docs/spec/13-mac-host.html`。見た目と言葉は Android の `Theme.kt`・`Glass.kt`・`GlassPages.kt`・`GlassLibrary.kt` と、`HomeScreen.kt`・`Screens.kt`・`Sheets.kt`・`SettingsScreen.kt` の Glass の枝が正。

## Global Constraints

- 色・大きさ・余白は Android の Glass と同じ数（dp をそのまま px）。言葉は `tr(ja, en)` をそのまま使う
- Classic の見た目は変えない。設定 `theme` は `"glass"`／`"classic"`（初めは classic）
- Glass ではアクセント（9 色）と AMOLED を使わず、設定にも出さない
- アイコンは Android のパス（`glass/<名前>`）。Glass に無いものは Classic と同じ
- 作らないもの：タブの帯の縮み・ゼリーの動き、ジャケットをつなぐ動き、音量の棒（Mac は音量キー）、一覧の端のぼかし、見出しが隠れたときのタブの小さい帯（どれも電話の作りか、gpui に無い）

## Review Focus

- **Glass のまま Mac のライト／ダークが変わる** → 起動し直さず色が替わる（Task 1 の `choose_colors`、実機）
- **「見つける」を開いたまま Classic に戻す** → ホームに移り、消えたタブに残らない（Task 2 の `leaving_glass_leaves_browse`）
- **白黒・1 色のジャケット、読めないジャケット** → 流れる背景がいつも 4 色で、落ちない（Task 4 の `flow_colors_cases`）
- **プレーヤーで歌詞やキューを開いたまま戻る・閉じる** → まずジャケットに戻り、閉じて開き直したらジャケットから（Task 2 の `back_closes_pane_first`）
- **曲の無いアーティスト・空のプレイリストで「再生」** → 落ちずに何もしない（Task 3 の `play_target_cases`）

---

### Task 1: 色・アイコン・窓のぼかし・設定の切り替え

**Files:** Modify `mac/src/theme.rs`・`icons.rs`・`main.rs`・`ui/settings.rs`・`ui/input.rs`・`ui/sidebar.rs`・`ui/mini_player.rs`・`ui/drawer.rs`・`ui/timer.rs`

**Interfaces (Produces):** `Colors { …, glass: bool, light: bool }`、`theme::glass(light: bool) -> Colors`、`theme::choose(theme: &str, accent: &str, amoled: bool, light: bool) -> Colors`、`Colors::{hover(), hairline(), panel(), card()}`（`hover`・`hairline`・`panel` は `Rgba`、`card` は設定のカードの `u32`）、`icons::set_glass(bool)`、`Root::recolor()`

- [ ] テスト `choose_colors`：dark = Bg 000000・Fg FFFFFF・Sub 98989F・Surface 1C1C1E・Surface2/Card2 2C2C2E、light = FFFFFF・000000・8A8A8E・F2F2F7・E5E5EA、Accent FA2D48・OnAccent FFFFFF、accent と amoled は効かない。知らない theme は classic。classic では `light` は false
- [ ] テスト `glass_icon_names`：`name_for("home", true) == "glass/home"`、`"shuffle"`・`"gear"`・`"glass/star"` はそのまま、`false` なら全部そのまま
- [ ] 実装。`Root` が `light` を持ち、`observe_window_appearance` で更新。窓は Glass なら `Blurred`、Classic なら `Opaque`（描いている途中を避けて `window.defer` で切り替える）。左の一覧と下の帯は `panel()`、真ん中は `bg`
- [ ] 設定「コンテンツと表示」にテーマのチップ。Glass の設定は GroupedBg（F2F2F7／000000）に角 12 のカード（FFFFFF／1C1C1E）、見出しは Sub 13、「＞」、スイッチは 34C759
- [ ] 実機でライト・ダーク・Classic を見て、commit

### Task 2: 見つけるのタブとプレーヤーの中の面

**Files:** Modify `mac/src/nav.rs`・`main.rs`・`ui/sidebar.rs`

**Interfaces (Produces):** `Tab::Browse`、`Tab::all(glass: bool) -> &'static [Tab]`（Glass はホーム・見つける・ライブラリ・検索）、`Nav::leave_browse()`、`Nav.pane: u8`（0 ジャケット・1 歌詞・2 キュー）、`Nav::open_player()`

- [ ] テスト `leaving_glass_leaves_browse`・`back_closes_pane_first`（pane 2 → 0 → プレーヤーを閉じる。`open`・`select`・`open_player` で 0 に戻る）
- [ ] 実装して commit（Task 3 と一緒でよい）

### Task 3: ホーム・見つける・検索・ライブラリ・ページ

**Files:** Create `mac/src/ui/glass.rs`。Modify `ui/mod.rs`・`ui/search.rs`・`main.rs`・`library_view.rs`

**Interfaces (Produces):** `glass::{title, section_title, shelf, picks, genre_tiles, home, browse, library, page}`、`model::play_target(p: &Page) -> Option<(String, Option<String>)>`（context と track）、`model::songs_footer(p: &Page) -> String`、`library_view::short_sub(&Card) -> String`、`Root::play_all(&mut self, uri: &str, shuffle: bool, cx)`

- [ ] テスト `play_target_cases`：アーティスト = (最初の曲, None)、曲が無ければ None。コレクション = (uri, 最初の曲)、曲が無ければ None。ほか = (uri, None)
- [ ] テスト `songs_footer_cases`：「2曲、7分」、1 分に満たなければ「2曲」、英語は "2 songs, 7 minutes"
- [ ] テスト `short_sub_cases`：「プレイリスト • Zed」→「Zed」、区切りが無ければそのまま
- [ ] 実装。`play_all` はシャッフルの切り替えを待ってから再生（切り替えに失敗しても再生する）。ジャンルのページは Classic の形のまま
- [ ] 実機でライト・ダークを見て、commit

### Task 4: プレーヤー（流れる背景・歌詞・キュー）

**Files:** Create `mac/src/ui/glass_player.rs`。Modify `art_color.rs`・`main.rs`・`ui/player.rs`・`ui/lyrics.rs`

**Interfaces (Produces):** `art_color::Art { main: u32, flow: [u32; 4] }`、`art_color::flow_colors(px: &[[u8;3]]) -> [u32; 4]`、`glass_player::flow_pos(i: usize, t: f32) -> (f32, f32)`、`glass_player::main(root, s, h, w, cx)`、`Root.flow: f32`

- [ ] テスト `flow_colors_cases`：赤と青の絵は赤寄りと青寄りの両方を含む。明るさは 0.82 まで。1 色・灰色・空でも 4 色返す
- [ ] テスト `flow_loops`：`flow_pos(i, 0.)` と `flow_pos(i, 1.)` が同じ、どの t でも x は 0.1〜0.9、y は 0.15〜0.85
- [ ] 実装。丸はぼかした影で描く。再生中に Glass のプレーヤーを出しているあいだだけ 50 ms ごとに描き直し、ほかは今のまま 250 ms
- [ ] 実機で 3 つの面を見て、CPU を測り、commit

### Task 5: メニューとシート、仕様書

**Files:** Modify `mac/src/ui/menu.rs`・`ui/sheet.rs`・`ui/mod.rs`、`docs/spec/13-mac-host.html`

- [ ] Glass のメニューは真ん中に浮かべる（幅 320 まで、画像 200、角 14 のカード、左に名前・右にアイコン、ハートは `glass/heart`）
- [ ] 仕様書の 13.4 に Glass の節を足す
- [ ] 実機で見て、全部のテストを通し、commit
