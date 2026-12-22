// spotfy の Mac 版。見えない WKWebView で Spotify Web Player を動かし、画面は gpui で描く
mod api;
mod art_color;
mod bridge;
mod days;
mod debounce;
mod http;
mod i18n;
mod icons;
mod model;
mod nav;
mod queue;
mod library_view;
mod log;
mod lyrics;
mod page;
mod root;
mod seek;
mod settings;
mod sleep;
mod store;
mod theme;
mod toast;
mod ui;
mod web;

use bridge::{Bridge, BridgeError, PageEvent, PlayerState};
use model::{Card, HomeFeed, PageCache, Route};
use i18n::tr;
use nav::{Nav, Tab};
use log::Log;
use futures::{StreamExt as _, channel::mpsc};
use gpui::{
    App, AsyncApp, Bounds, Context, Entity, FocusHandle, Focusable as _, KeyBinding, Menu, MenuItem, OsAction, Task, TaskExt as _, TitlebarOptions,
    WeakEntity, Window, WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::Store;
use web::Web;

/// SPOTFY_PROBE=1 のときだけ入れる計測（50 ms のタイマーが実際に何 ms ごとに動くか）
const PROBE: &str = r#"if (location.host === 'open.spotify.com' && window.top === window) {
  let last = performance.now(), n = 0, sum = 0, max = 0;
  setInterval(() => { const now = performance.now(), d = now - last; last = now; n++; sum += d; if (d > max) max = d; }, 50);
  setInterval(() => {
    window.webkit.messageHandlers.spotfy.postMessage(JSON.stringify({ type: 'debug', event: 'probe.tick50', detail: 'avg=' + Math.round(sum / Math.max(n, 1)) + ' max=' + Math.round(max) + ' hidden=' + document.hidden }));
    n = 0; sum = 0; max = 0;
  }, 5000);
}"#;

actions!(spotfy, [Quit, HideApp, TogglePlay, Back, Find, OpenSettings, Undo, Redo, Cut, Copy, Paste, SelectAll]);

pub(crate) struct Root {
    log: Arc<Log>,
    pub(crate) colors: theme::Colors,
    /// Mac がライトの見た目か（Glass だけが合わせる）
    light: bool,
    focus: FocusHandle,
    web: Web,
    pub(crate) bridge: Arc<Bridge>,
    /// まだ確かめていなければ None
    logged_in: Option<bool>,
    ready: bool,
    host: String,
    pub(crate) state: Option<PlayerState>,
    store: Store,
    pub(crate) nav: Nav,
    /// 画面の中身（前回の結果を先に出し、準備ができたら読み直す）
    pub(crate) home: Option<HomeFeed>,
    /// ホームのチップ（"" はすべて）と、チップごとの結果
    pub(crate) facet: String,
    pub(crate) feeds: std::collections::HashMap<String, HomeFeed>,
    pub(crate) library: Vec<Card>,
    pub(crate) browse: Vec<Card>,
    pub(crate) lib: library_view::LibraryUi,
    pub(crate) sheet: Option<ui::sheet::Sheet>,
    toast: Option<toast::Toast>,
    /// 検索の入力中の画面
    pub(crate) search: SearchUi,
    pub(crate) search_input: Entity<ui::input::TextInput>,
    pub(crate) lib_input: Entity<ui::input::TextInput>,
    pub(crate) pages: PageCache,
    pub(crate) page_scroll: gpui::ScrollHandle,
    pub(crate) seek: seek::Seek,
    /// 音量バーをつかんでいるあいだだけ
    pub(crate) volume_drag: Option<ui::volume::Drag>,
    pub(crate) seek_bounds: Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
    /// 読み込みに失敗したもの（"home"・ページの URI など）
    pub(crate) failed: std::collections::HashSet<String>,
    /// 設定の音質の画面で出す、いま再生中のビットレート（読むまで None）
    pub(crate) bitrate: Option<i64>,
    pub(crate) user: Option<model::User>,
    pub(crate) drawer_open: bool,
    /// 「最近」（前回の結果を先に出す）と「新着」（種類ごと）
    pub(crate) recents: Option<Vec<model::Recent>>,
    pub(crate) news: std::collections::HashMap<&'static str, Vec<Card>>,
    pub(crate) news_type: &'static str,
    /// プロフィール（自分は ""）、フォローの一覧（"follows:<id>:<true|false>"）、押したフォローの切り替え（uri → オン）
    pub(crate) profiles: std::collections::HashMap<String, model::Profile>,
    pub(crate) follows: std::collections::HashMap<String, Vec<Card>>,
    pub(crate) follow_on: std::collections::HashMap<String, bool>,
    pub(crate) profile_input: Entity<ui::input::TextInput>,
    pub(crate) saving: bool,
    /// ジャケットの色（画像の URL → 色）。読んでいる途中は入れない
    art: std::collections::HashMap<String, art_color::Art>,
    /// Glass のプレーヤーの背景がどこまで流れたか（0〜1 で 1 周、40 秒）
    pub(crate) flow: f32,
    art_pending: std::collections::HashSet<String>,
    /// 歌詞（曲の URI と、読めたもの）。歌詞の全画面を出しているか、全画面で最後に送った行
    lyrics: Option<(String, Option<lyrics::Lyrics>)>,
    /// キュー（読んだときの曲の URI と中身）、編集中か、つかんでいる行
    queue_for: String,
    pub(crate) queue: Option<queue::Queue>,
    pub(crate) queue_edit: bool,
    pub(crate) qdrag: Option<ui::queue::QDrag>,
    /// おやすみタイマー（落とすと止まる）
    timer: sleep::SleepTimer,
    /// デバイスのシートの中身と、移している途中・移せなかったデバイス
    pub(crate) devices: Option<model::Devices>,
    pub(crate) dev_busy: Option<String>,
    pub(crate) dev_failed: Option<String>,
    timer_task: Option<Task<()>>,
    /// 全画面プレーヤーの下の「アーティストについて」（アーティストの URI ごと）と「次に再生」（曲の URI ごと）
    pub(crate) about: Option<(String, Option<model::About>)>,
    pub(crate) next_up: Option<(String, Option<model::Track>)>,
    pub(crate) lyrics_shown: std::cell::Cell<Option<usize>>,
    pub(crate) lyrics_scroll: gpui::ScrollHandle,
    pub(crate) player_scroll: gpui::ScrollHandle,
    /// 「⋮」の曲メニューで調べた曲の情報（None は調べ中、Some(None) は調べられなかった）
    pub(crate) menu_info: Option<Option<model::TrackInfo>>,
    /// 調べ終わる前に押された「アルバムに移動」(true)・「アーティストに移動」(false)
    menu_go: Option<bool>,
    /// 「⋮」のページメニュー：ライブラリにあるか（分かるまで None で、項目を出さない）
    pub(crate) menu_lib: Option<bool>,
    /// 作成のシートで名前を付けているもの（"playlist"・"folder"）
    pub(crate) create_kind: Option<&'static str>,
    pub(crate) create_input: Entity<ui::input::TextInput>,
    /// フィードのカードのアルバム（曲数・曲名・出た日・ライブラリにあるか）。None は読み中
    pub(crate) feed_pages: std::collections::HashMap<String, Option<model::Page>>,
    /// クロスフェードをオンに戻したときの秒
    pub(crate) xf_last: u8,
    /// 窓を閉じても再生を続けるか（設定で変えたらすぐ効く）
    background: Rc<std::cell::Cell<bool>>,
    _tasks: Vec<Task<()>>,
}

/// 検索の入力中の画面の中身
#[derive(Default)]
pub(crate) struct SearchUi { pub query: String, pub results: Vec<Card>, pub recent: Vec<Card>, pub filter: &'static str, pub busy: bool, deb: debounce::Debounce }

impl Root {
    fn new(store: Store, log: Arc<Log>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (ipc_tx, mut ipc_rx) = mpsc::unbounded::<String>();
        let mut scripts = vec![page::init_script(&store.settings_json(), &computer_name())];
        if std::env::var("SPOTFY_PROBE").as_deref() == Ok("1") {
            scripts.push(PROBE.into());
        }
        // ログインしているかは Cookie を読むまで分からないので、まず Web Player を開く（ログインしていなければ 1 秒以内にログインへ移る）
        let (web, missing) = Web::new(&scripts, ipc_tx, web::HOME_URL, window, cx).expect("WKWebView を作れない");
        for name in missing {
            note(&log, "web.private", &format!("{name} missing"));
        }
        // 橋がページで動かすコードは、メインスレッドで WebView に渡す
        let (eval_tx, mut eval_rx) = mpsc::unbounded::<String>();
        let bridge = Arc::new(Bridge::new(Arc::new(move |js| { eval_tx.unbounded_send(js).ok(); })));

        let ipc = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            while let Some(msg) = ipc_rx.next().await {
                if this.update(cx, |this, cx| this.on_ipc(&msg, cx)).is_err() { break; }
            }
        });
        let evals = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            while let Some(js) = eval_rx.next().await {
                if this.update(cx, |this, _| this.web.eval(&js)).is_err() { break; }
            }
        });
        let tick = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let Ok(cookie) = this.update(cx, |this, cx| this.tick(cx)) else { break };
            let logged_in = cookie.await.unwrap_or(false);
            if this.update(cx, |this, cx| this.set_logged_in(logged_in, cx)).is_err() { break; }
        });
        // 再生中は進み具合を描き直す
        let ticker = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut wait = 250u64;
            loop {
                cx.background_executor().timer(Duration::from_millis(wait)).await;
                let Ok(next) = this.update(cx, |this, cx| {
                    let playing = this.state.as_ref().is_some_and(|s| s.playing);
                    if playing { cx.notify(); }
                    // Glass のプレーヤーの背景を流しているあいだだけ、細かく描き直す
                    let flowing = playing && this.colors.glass && this.nav.player_open;
                    if flowing { this.flow = (this.flow + wait as f32 / 40_000.).fract(); }
                    // ミニプレーヤーの線は 1 秒に 2 画素ほどしか伸びない
                    if flowing { 50 } else if this.nav.player_open { 250 } else { 500 }
                }) else { break };
                wait = next;
            }
        });
        let light = is_light(window.appearance());
        let colors = pick_colors(&store, light);
        icons::set_glass(colors.glass);
        cx.observe_window_appearance(window, |this, window, cx| { this.light = is_light(window.appearance()); this.colors = pick_colors(&this.store, this.light); cx.notify(); }).detach();
        // 窓を閉じても終わらず、アプリを隠すだけ（Dock のアイコンで戻る）。background がオフなら一時停止する
        let background = Rc::new(std::cell::Cell::new(store.get("background", "true") != "false"));
        let (b, l, bg) = (bridge.clone(), log.clone(), background.clone());
        window.on_window_should_close(cx, move |_, cx| {
            if !bg.get() { call(&b, &l, "pause", cx); }
            cx.hide();
            false
        });
        // 前回の曲を一時停止のまま先に出す
        let state = store.cache_get("player").and_then(|j| serde_json::from_str(&j).ok()).map(|v| bridge::lenient_state(&v)).filter(|s| s.has);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let search_input = cx.new(|cx| ui::input::TextInput::new(tr("何を聴きたいですか？", "What do you want to listen to?"), cx));
        cx.subscribe(&search_input, |this, input, _: &ui::input::Changed, cx| { let q = input.read(cx).text().trim().to_string(); this.on_query(q, cx); }).detach();
        let profile_input = cx.new(|cx| ui::input::TextInput::new(tr("名前", "Name"), cx));
        cx.observe(&profile_input, |_, _, cx| cx.notify()).detach();
        let create_input = cx.new(|cx| { let mut i = ui::input::TextInput::new("", cx); i.center = true; i });
        cx.observe(&create_input, |_, _, cx| cx.notify()).detach();
        let lib_input = cx.new(|cx| ui::input::TextInput::new(tr("マイライブラリを検索", "Search Your Library"), cx));
        cx.subscribe(&lib_input, |this, input, _: &ui::input::Changed, cx| { this.lib.query = Some(input.read(cx).text().to_string()); cx.notify(); }).detach();
        Root { log, colors, light, focus, web, bridge, logged_in: None, ready: false, host: String::new(), state, nav: Nav::default(),
            home: cached(&store, "home").map(|v| HomeFeed::parse(&v)),
            library: cached(&store, "library").map(|v| Card::parse_list(&v)).unwrap_or_default(),
            browse: cached(&store, "browse").map(|v| Card::parse_list(&v)).unwrap_or_default(),
            facet: String::new(), feeds: Default::default(),
            pages: PageCache::default(), page_scroll: Default::default(), seek: Default::default(), volume_drag: None, seek_bounds: Default::default(), lib: Default::default(), sheet: None, toast: None, search: Default::default(), search_input, lib_input, failed: Default::default(), bitrate: None, user: cached(&store, "user").and_then(|v| model::User::parse(&v)), drawer_open: false, recents: cached(&store, "recents").map(|v| model::Recent::parse_list(&v)), news: Default::default(), news_type: "", profiles: Default::default(), follows: Default::default(), follow_on: Default::default(), profile_input, saving: false, art: Default::default(), flow: 0., art_pending: Default::default(), lyrics: None, queue_for: String::new(), queue: None, queue_edit: false, qdrag: None, timer: Default::default(), timer_task: None, devices: None, dev_busy: None, dev_failed: None, about: None, next_up: None, lyrics_shown: Default::default(), lyrics_scroll: Default::default(), player_scroll: Default::default(), menu_info: None, menu_go: None, menu_lib: None, create_kind: None, create_input, feed_pages: Default::default(), xf_last: 5, background, store, _tasks: vec![ipc, evals, tick, ticker] }
    }

    fn on_ipc(&mut self, msg: &str, cx: &mut Context<Self>) {
        if msg == web::CRASHED {
            // ページのプロセスが落ちると白紙のまま何も届かない。読み直す（Android の onRenderProcessGone と同じ）
            note(&self.log, "web.crashed", "");
            self.bridge.reset();
            self.ready = false;
            self.web.load(if self.logged_in == Some(false) { web::LOGIN_URL } else { web::HOME_URL });
            return;
        }
        if msg == r#"{"type":"page"}"# {
            self.bridge.reset();
            self.ready = false;
            self.mark_hidden();
            return;
        }
        match self.bridge.on_message(msg) {
            Some(PageEvent::Ready) => {
                self.ready = true; note(&self.log, "bridge.ready", "");
                // 設定の画面で変えた値を、読み直したページにも入れ直す
                self.web.eval(&format!("window.__native && __native.applySettings && __native.applySettings({})", self.store.settings_json()));
                self.apply_playback(cx); self.refresh(cx); cx.notify();
            }
            // ログアウトした直後は、前のページがまだ知らせてくる
            Some(PageEvent::State(s)) if self.logged_in != Some(false) => {
                // 次の起動ですぐ出せるよう、曲が変わったときだけ覚える（一時停止として）
                if s.has && self.state.as_ref().is_none_or(|o| o.uri != s.uri) { let _ = self.store.cache_set("player", &s.cache_json()); }
                // ほかのデバイスへ移ると音量バーが消えるので、つかんでいた音量をここで覚える
                if !s.device.is_empty() { self.volume_release(cx); }
                self.state = Some(s);
                cx.notify();
            }
            Some(PageEvent::Health(m)) => note(&self.log, "bridge.health", &if m.is_empty() { "ok".into() } else { m.join(", ") }),
            Some(PageEvent::Debug { event, detail }) => note(&self.log, &event, &detail),
            _ => {}
        }
    }

    /// WebView を隠しているかをページに知らせる（隠しているあいだは描かせない。shim.js）
    fn mark_hidden(&self) {
        self.web.eval(&format!("document.documentElement.toggleAttribute('data-mb-hidden', {})", web_hidden(self.logged_in, &self.host)));
    }

    /// 1 秒ごと：古い呼び出しの打ち切り、ページの移動の見張り、ログインの確かめ
    fn tick(&mut self, cx: &mut Context<Self>) -> futures::channel::oneshot::Receiver<bool> {
        self.bridge.expire(Instant::now());
        let host = self.web.url().and_then(|u| u.split('/').nth(2).map(str::to_string)).unwrap_or_default();
        if host != self.host {
            // open.spotify.com を離れたら、橋はもういない
            if self.host == "open.spotify.com" { self.bridge.reset(); self.ready = false; }
            self.host = host;
            self.mark_hidden();
            cx.notify();
        }
        self.web.is_logged_in()
    }

    fn set_logged_in(&mut self, logged_in: bool, cx: &mut Context<Self>) {
        if Some(logged_in) == self.logged_in { return; }
        self.logged_in = Some(logged_in);
        self.mark_hidden();
        note(&self.log, "login", &logged_in.to_string());
        if logged_in && self.host != "open.spotify.com" { self.web.load(web::HOME_URL); }
        if !logged_in && self.host == "open.spotify.com" { self.web.load(web::LOGIN_URL); }
        cx.notify();
    }
}


fn is_light(a: gpui::WindowAppearance) -> bool { matches!(a, gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight) }

fn pick_colors(store: &Store, light: bool) -> theme::Colors {
    theme::choose(&store.get("theme", "classic"), &store.get("accent", "green"), store.get("amoled", "false") == "true", light)
}

fn cached(store: &Store, key: &str) -> Option<serde_json::Value> {
    store.cache_get(key).and_then(|j| serde_json::from_str(&j).ok())
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui::pic::next_frame(window, cx);
        // 前回の曲（起動したとき）も、変わった曲も、ここで色を読み始める（読み終えていれば何もしない）
        if let Some((uri, image)) = self.state.as_ref().map(|s| (s.uri.clone(), s.image.clone())) {
            self.want_art(&image, cx);
            if self.nav.player_open { self.want_lyrics(&uri, &image, cx); self.want_extras(cx); }
            // キューを開いているあいだに曲が変わったら読み直す
            let queue_shown = self.sheet == Some(ui::sheet::Sheet::Queue) || (self.nav.player_open && self.nav.pane == 2);
            if queue_shown && self.queue_for != uri { self.load_queue(cx); }
        }
        self.want_feed(cx);
        // Glass のホームの「あなたへのおすすめ」は、カードの地にジャケットの色を使う
        if self.colors.glass && self.nav.tab == Tab::Home && self.nav.top().is_none() {
            let urls: Vec<String> = self.home.iter().flat_map(|h| &h.shortcuts).map(|s| s.image.clone()).collect();
            for u in urls { self.want_art(&u, cx); }
        }
        // ログインしていないあいだは WebView を窓いっぱいに出し、ログインできたら 1×1 にして隠す
        let hidden = web_hidden(self.logged_in, &self.host);
        let web = if hidden {
            div().absolute().top_0().left_0().size(px(1.)).child(self.web.view.clone())
        } else {
            // 信号機のボタンと窓をつかむ所は空ける
            div().absolute().top(px(ui::BAR)).left_0().right_0().bottom_0().child(self.web.view.clone())
        };
        let c = self.colors;
        let mut area = window.viewport_size();
        if !c.glass { area.height -= px(ui::BAR); }
        div().size_full().relative().flex().flex_col().bg(rgb(c.bg)).text_color(rgb(c.fg))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &TogglePlay, _, cx| this.toggle_play(cx)))
            .on_action(cx.listener(|this, _: &Back, window, cx| this.go_back(window, cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.open_settings("", cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| { this.nav.select(Tab::Search); this.start_typing(window, cx); }))
            .on_mouse_down(gpui::MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(|this, _, window, cx| this.go_back(window, cx)))
            // Classic は上に帯を置く。Glass は窓いっぱいに描き、信号機のボタンはサイドバーの中に入る
            .when(!c.glass || !hidden, |d| d.child(ui::window_drag(div().id("titlebar")).h(px(ui::BAR)).flex_none()))
            .child(div().flex_1().min_h_0().w_full().relative().flex().flex_col()
                .child(div().flex_1().min_h_0().flex()
                    .child(ui::sidebar::sidebar(self, cx))
                    .child(div().flex_1().min_w_0().h_full().relative().when(!c.glass, |d| d.bg(rgb(c.bg))).child(ui::content(self, cx))
                        .when(c.glass, |d| d.child(ui::glass::mini(self, cx)))))
                .when(!c.glass, |d| d.child(ui::mini_player::mini_player(self, cx)))
                .when(self.nav.player_open, |d| d.child(div().absolute().inset_0().child(ui::player::player(self, area, cx))))
                .when(self.drawer_open, |d| d.child(ui::drawer::drawer(self, cx)))
                .when_some(self.sheet.clone(), |d, sh| d.child(ui::sheet_body(self, &sh, cx)))
                .when_some(self.toast.as_ref().map(|t| t.text.clone()), |d, t| d.child(ui::sheet::toast(&t))))
            .child(web)
    }
}

/// WebView を 1×1 に隠すか。ログインしていても Web Player の外へ移されたら、何が出ているか見えるように出す
fn web_hidden(logged_in: Option<bool>, host: &str) -> bool {
    logged_in == Some(true) && host == "open.spotify.com"
}

/// bridge.js のメソッドを呼ぶ。失敗はログに残す
fn call(bridge: &Arc<Bridge>, log: &Arc<Log>, method: &'static str, cx: &mut App) {
    let f = bridge.call(method, serde_json::json!({}));
    let log = log.clone();
    cx.spawn(async move |_| {
        match f.await {
            Err(bridge::BridgeError::Timeout) => note(&log, "bridge.timeout", method),
            Err(e) => note(&log, "bridge.error", &format!("{method} {e:?}")),
            Ok(_) => {}
        }
    }).detach();
}

/// ログに書き、開発中に見えるよう標準エラーにも出す
fn note(log: &Log, event: &str, detail: &str) {
    log.write(event, detail);
    eprintln!("{event} {}", log::redact(detail));
}

fn computer_name() -> String {
    std::process::Command::new("scutil").args(["--get", "ComputerName"]).output().ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()).map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty()).unwrap_or_else(|| "Mac".into())
}

fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Library/Application Support/spotfy")
}

fn main() {
    // 時差を読むため、スレッドが増える前に開く
    let log = Arc::new(Log::open(&PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Library/Logs/spotfy")));
    let app = gpui_platform::application().with_assets(icons::Assets);
    // 隠したあと Dock のアイコンを押したら戻す
    app.on_reopen(|cx| cx.activate(true));
    app.run(move |cx: &mut App| {
        let store = Store::open(&data_dir());
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &HideApp, cx| cx.hide());
        ui::input::bind_keys(cx);
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", HideApp, None),
            KeyBinding::new("space", TogglePlay, Some("!TextInput")),
            KeyBinding::new("cmd-[", Back, None),
            KeyBinding::new("escape", Back, None),
            KeyBinding::new("cmd-f", Find, None),
            KeyBinding::new("cmd-,", OpenSettings, None),
            KeyBinding::new("cmd-z", Undo, None),
            KeyBinding::new("cmd-shift-z", Redo, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-a", SelectAll, None),
        ]);
        cx.set_menus([Menu::new("spotfy").items([
            MenuItem::action("設定…", OpenSettings),
            MenuItem::separator(),
            MenuItem::action("spotfy を隠す", HideApp),
            MenuItem::separator(),
            MenuItem::action("spotfy を終了", Quit),
        ]),
        // macOS では ⌘V などが「編集」メニューを通って入力欄（ログインのページ）に届く。無いと貼り付けできない
        Menu::new("編集").items([
            MenuItem::os_action("取り消す", Undo, OsAction::Undo),
            MenuItem::os_action("やり直す", Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("カット", Cut, OsAction::Cut),
            MenuItem::os_action("コピー", Copy, OsAction::Copy),
            MenuItem::os_action("ペースト", Paste, OsAction::Paste),
            MenuItem::os_action("すべてを選択", SelectAll, OsAction::SelectAll),
        ])]);
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("spotfy".into()), appears_transparent: true, traffic_light_position: Some(gpui::point(px(20.), px(19.))) }),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| Root::new(store, log, window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // ログインしたまま別のページ（ログインのし直し・Premium の案内など）へ移されたら、隠したままにしない
    #[test]
    fn web_shown_when_logged_in_but_off_player() {
        assert!(web_hidden(Some(true), "open.spotify.com"));
        assert!(!web_hidden(Some(true), "accounts.spotify.com"));
        assert!(!web_hidden(Some(false), "open.spotify.com"));
        assert!(!web_hidden(None, ""));
    }
}
