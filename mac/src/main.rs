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
    /// 窓の後ろをぼかしているか（Glass の左の一覧と下の帯）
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
            return;
        }
        match self.bridge.on_message(msg) {
            Some(PageEvent::Ready) => {
                self.ready = true; note(&self.log, "bridge.ready", "");
                // 設定の画面で変えた値を、読み直したページにも入れ直す
                self.web.eval(&format!("window.__native && __native.applySettings && __native.applySettings({})", self.store.settings_json()));
                self.apply_playback(cx); self.refresh(cx); cx.notify();
            }
            Some(PageEvent::State(s)) => {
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

    /// 1 秒ごと：古い呼び出しの打ち切り、ページの移動の見張り、ログインの確かめ
    fn tick(&mut self, cx: &mut Context<Self>) -> futures::channel::oneshot::Receiver<bool> {
        self.bridge.expire(Instant::now());
        let host = self.web.url().and_then(|u| u.split('/').nth(2).map(str::to_string)).unwrap_or_default();
        if host != self.host {
            // open.spotify.com を離れたら、橋はもういない
            if self.host == "open.spotify.com" { self.bridge.reset(); self.ready = false; }
            self.host = host;
            cx.notify();
        }
        self.web.is_logged_in()
    }

    fn set_logged_in(&mut self, logged_in: bool, cx: &mut Context<Self>) {
        if Some(logged_in) == self.logged_in { return; }
        self.logged_in = Some(logged_in);
        note(&self.log, "login", &logged_in.to_string());
        if logged_in && self.host != "open.spotify.com" { self.web.load(web::HOME_URL); }
        if !logged_in && self.host == "open.spotify.com" { self.web.load(web::LOGIN_URL); }
        cx.notify();
    }
}

impl Root {
    pub(crate) fn reload_library(&mut self, cx: &mut Context<Self>) {
        self.run(api::library(&self.bridge), "library", cx, |this, l, _| {
            let _ = this.store.cache_set("library", &serde_json::Value::from(l.iter().map(Card::to_json).collect::<Vec<_>>()).to_string());
            this.library = l;
        });
    }

    /// 準備ができたら、ホーム・ライブラリ・検索のタイルを読み直す
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.run(api::user(&self.bridge), "user", cx, |this, u, _| {
            if let Some(u) = &u { let _ = this.store.cache_set("user", &u.to_json()); }
            this.user = u;
        });
        self.run(api::home(&self.bridge, ""), "home:", cx, |this, h, _| {
            let _ = this.store.cache_set("home", &h.to_json().to_string());
            this.home = Some(h);
        });
        ui::pic::forget_failed(cx);
        self.read_browse_news(cx);
        self.reload_library(cx);
        self.run(api::browse(&self.bridge), "browse", cx, |this, b, _| {
            let _ = this.store.cache_set("browse", &serde_json::Value::from(b.iter().map(Card::to_json).collect::<Vec<_>>()).to_string());
            this.browse = b;
        });
    }

    /// 橋の呼び出しを待ち、済んだら Root を書き換える。失敗は key を failed に入れ、ログに残す
    pub(crate) fn run<T: 'static>(&mut self, f: impl std::future::Future<Output = Result<T, BridgeError>> + 'static, key: &str, cx: &mut Context<Self>, done: impl FnOnce(&mut Root, T, &mut Context<Root>) + 'static) {
        let key = key.to_string();
        self.failed.remove(&key);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = f.await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(v) => done(this, v, cx),
                    Err(e) => { note(&this.log, "bridge.error", &format!("{key} {e:?}")); this.failed.insert(key); }
                }
                cx.notify();
            });
        }).detach();
    }

    /// カードを押したとき（Android の open と同じ）
    pub(crate) fn open(&mut self, uri: &str, cx: &mut Context<Self>) {
        match model::route(uri) {
            Route::Profile(u) => self.open_profile(model::profile_id(&u), cx),
            Route::Folder(_) => note(&self.log, "ui.todo", "folder"),
            Route::Page(u) => { self.nav.open(&u); self.page_scroll.set_offset(gpui::Point::default()); self.load_page(&u, cx); }
            Route::Play(u) => self.run(api::play(&self.bridge, &u, None), "play", cx, |_, _, _| {}),
        }
        cx.notify();
    }

    /// ページを読む。覚えていれば先に出ていて、裏で差し替える
    pub(crate) fn load_page(&mut self, uri: &str, cx: &mut Context<Self>) {
        let u = uri.to_string();
        self.run(api::page(&self.bridge, uri), uri, cx, move |this, p, cx| { this.want_art(&p.image, cx); this.pages.put_as(&u, p); });
    }

    /// ホームのチップを替える。覚えていなければ読む
    pub(crate) fn set_facet(&mut self, facet: &str, cx: &mut Context<Self>) {
        self.facet = facet.to_string();
        if !facet.is_empty() {
            let f = facet.to_string();
            self.run(api::home(&self.bridge, facet), &format!("home:{facet}"), cx, move |this, h, _| { this.feeds.insert(f, h); });
        }
        cx.notify();
    }

    /// 「見つける」を出していれば、新着を読む
    fn read_browse_news(&mut self, cx: &mut Context<Self>) {
        if self.nav.tab == Tab::Browse && self.ready { self.run(api::whats_new(&self.bridge, "music"), "news:music", cx, |this, l, _| { this.news.insert("music", l); }); }
    }

    pub(crate) fn select(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.nav.select(tab);
        self.read_browse_news(cx);
        cx.notify();
    }

    /// ページを全部再生（Glass の「再生」「シャッフル」）。シャッフルの切り替えに失敗しても、再生はする
    pub(crate) fn play_all(&mut self, uri: &str, shuffle: bool, cx: &mut Context<Self>) {
        let Some((target, track)) = self.pages.peek(uri).and_then(model::play_target) else { return };
        let bridge = self.bridge.clone();
        self.run(async move {
            let _ = api::shuffle(&bridge, shuffle).await;
            api::play(&bridge, &target, track.as_deref()).await
        }, "play", cx, |_, _, _| {});
    }

    /// ページのライブラリへの出し入れ（アーティストはフォロー）
    pub(crate) fn follow_page(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        let u = uri.to_string();
        self.run(api::follow(&self.bridge, uri, on), "follow", cx, move |this, _, _| this.pages.update(&u, |p| p.saved = on));
    }

    /// 再生／一時停止。表示を先に替える（失敗しても、次に橋から来る状態で正しくなる）
    pub(crate) fn toggle_play(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        let was = s.playing;
        s.pos = s.position_now();
        s.received_at = Instant::now();
        s.playing = !was;
        self.run(api::toggle(&self.bridge, was), "toggle", cx, |_, _, _| {});
        cx.notify();
    }

    /// 引数の無い操作（next・prev）
    pub(crate) fn simple(&mut self, method: &'static str, cx: &mut Context<Self>) {
        self.run(api::act(&self.bridge, method, serde_json::json!({})), method, cx, |_, _, _| {});
    }

    pub(crate) fn toggle_like(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut().filter(|s| s.has) else { return };
        s.liked = !s.liked;
        let (uri, on) = (s.uri.clone(), s.liked);
        self.run(api::like(&self.bridge, &uri, on), "like", cx, |_, _, _| {});
        cx.notify();
    }

    pub(crate) fn toggle_shuffle(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        s.shuffle = !s.shuffle;
        let on = s.shuffle;
        self.run(api::shuffle(&self.bridge, on), "shuffle", cx, |_, _, _| {});
        cx.notify();
    }

    pub(crate) fn cycle_repeat(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        s.repeat = (s.repeat + 1) % 3;
        let m = s.repeat as u8;
        self.run(api::repeat(&self.bridge, m), "repeat", cx, |_, _, _| {});
        cx.notify();
    }

    /// シークのつまみを離した
    pub(crate) fn seek_release(&mut self, cx: &mut Context<Self>) {
        let dur = self.state.as_ref().map(|s| s.dur.max(0.0) as u64).unwrap_or(0);
        let Some(ms) = self.seek.release(dur) else { return };
        if let Some(s) = self.state.as_mut() { s.pos = ms as f64; s.received_at = Instant::now(); }
        self.run(api::seek(&self.bridge, ms), "seek", cx, |_, _, _| {});
        cx.notify();
    }

    /// 曲の URL をクリップボードへ
    pub(crate) fn share(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.state.as_ref().and_then(|s| s.uri.strip_prefix("spotify:track:")).map(str::to_string) else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("https://open.spotify.com/track/{id}")));
        self.toast(tr("リンクをコピーしました", "Link copied"), cx);
    }

    /// 検索欄を開く：最近の検索を読み、入力欄にフォーカス
    pub(crate) fn start_typing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.typing = true;
        self.search_input.update(cx, |i, cx| i.clear(window, cx));
        window.focus(&self.search_input.read(cx).focus_handle(cx), cx);
        self.run(api::recent(&self.bridge), "recent", cx, |this, r, _| this.search.recent = r);
        cx.notify();
    }

    /// 打つたびに呼ばれる。220 ms 打たなければ検索し、古い返事は捨てる
    fn on_query(&mut self, q: String, cx: &mut Context<Self>) {
        let seq = self.search.deb.bump();
        self.search.query = q.clone();
        if q.is_empty() { self.search.results.clear(); self.search.busy = false; cx.notify(); return; }
        self.search.busy = true;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(debounce::WAIT).await;
            let Ok(Some(fut)) = this.update(cx, |this, _| this.search.deb.is_current(seq).then(|| api::search(&this.bridge, &q))) else { return };
            let r = fut.await;
            let _ = this.update(cx, |this, cx| {
                if !this.search.deb.is_current(seq) { return; }
                this.search.busy = false;
                match r { Ok(v) => this.search.results = v, Err(e) => note(&this.log, "bridge.error", &format!("search {e:?}")) }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    /// 検索結果を選んだ：最近の検索に足してから開く
    pub(crate) fn pick(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.run(api::save_recent(&self.bridge, uri), "saveRecent", cx, |_, _, _| {});
        self.open(uri, cx);
    }

    pub(crate) fn remove_recent(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.search.recent.retain(|c| c.uri != uri);
        self.run(api::remove_recent(&self.bridge, uri), "removeRecent", cx, |_, _, _| {});
        cx.notify();
    }

    /// 戻る（⌘[・Esc・マウスの戻る）。シート → 全画面プレーヤー → …。ライブラリ内の検索を開いていれば、ページより後に閉じる
    pub(crate) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.take().is_some() { cx.notify(); return; }
        if std::mem::take(&mut self.drawer_open) { cx.notify(); return; }
        if self.nav.player_open && std::mem::take(&mut self.nav.lyrics) { cx.notify(); return; }
        let lib_query = !self.nav.player_open && self.nav.tab == Tab::Library && self.nav.top().is_none() && self.lib.query.take().is_some();
        let page = !self.nav.player_open && self.nav.top().is_some();
        // Glass のライブラリで開いた種類の一覧も、ホームへ戻る前に閉じる
        let kind = self.colors.glass && !self.nav.player_open && self.nav.tab == Tab::Library && self.nav.top().is_none() && self.lib.filter.take().is_some();
        if lib_query || kind || self.nav.back() {
            // shortcut: ページのスクロールはひとつを使い回すので、戻ったら一番上から。前の位置を戻すならページごとに覚える
            if page { self.page_scroll.set_offset(gpui::Point::default()); }
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub(crate) fn open_sheet(&mut self, sh: ui::sheet::Sheet, cx: &mut Context<Self>) {
        if sh == ui::sheet::Sheet::Queue { self.queue_edit = false; self.load_queue(cx); }
        if sh == ui::sheet::Sheet::Devices && self.sheet != Some(sh.clone()) { self.dev_failed = None; self.poll_devices(cx); }
        self.sheet = Some(sh);
        cx.notify();
    }

    /// 見えているフィードのカードのアルバムを読む（読んだもの・読み中のものは何もしない）
    // shortcut: 新着は一覧の全部を一度に読む。多くて重いなら、見えている所だけにする
    fn want_feed(&mut self, cx: &mut Context<Self>) {
        let feed = if self.facet.is_empty() { self.home.as_ref() } else { self.feeds.get(&self.facet) };
        let mut uris: Vec<String> = if self.nav.top().is_none() && self.nav.tab == Tab::Home {
            feed.map(|h| h.shelves.iter().filter(|s| s.feed).filter_map(|s| s.items.first()).map(|c| c.uri.clone()).collect()).unwrap_or_default()
        } else { vec![] };
        if self.nav.top() == Some("app:news") { uris.extend(self.news.get(self.news_type).into_iter().flatten().map(|c| c.uri.clone())); }
        for u in uris.into_iter().filter(|u| u.starts_with("spotify:album:")) {
            if self.feed_pages.contains_key(&u) { continue; }
            self.feed_pages.insert(u.clone(), None);
            let f = api::page(&self.bridge, &u);
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let r = f.await;
                let _ = this.update(cx, |this, cx| match r {
                    Ok(p) => { this.feed_pages.insert(u, Some(p)); cx.notify(); }
                    Err(e) => note(&this.log, "bridge.error", &format!("feed {e:?}")),
                });
            }).detach();
        }
    }

    /// フィードのカードの＋／✓。表示を先に替え、失敗したら戻す
    pub(crate) fn feed_follow(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        let set = |this: &mut Self, v: bool| if let Some(Some(p)) = this.feed_pages.get_mut(uri) { p.saved = v; };
        set(self, on);
        let (u, f) = (uri.to_string(), api::follow(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("follow {e:?}")); if let Some(Some(p)) = this.feed_pages.get_mut(&u) { p.saved = !on; } cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    /// 全画面プレーヤーの「⋮」
    pub(crate) fn player_menu(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_ref() else { return };
        let track = model::Track { uri: s.uri.clone(), title: s.title.clone(), artist: s.artist.clone(), image: s.image.clone(), dur: 0 };
        self.open_menu(ui::menu::MenuTarget::Track { track, liked: None }, cx);
    }

    /// 「⋮」のメニューを開く。曲ならアルバム・アーティスト・お気に入りか、ページならライブラリにあるかを裏で調べる
    pub(crate) fn open_menu(&mut self, t: ui::menu::MenuTarget, cx: &mut Context<Self>) {
        (self.menu_info, self.menu_go, self.menu_lib) = (None, None, None);
        let sh = ui::sheet::Sheet::Menu(t.clone());
        let want = sh.clone();
        match t {
            ui::menu::MenuTarget::Track { track, .. } => {
                let f = api::track_info(&self.bridge, &track.uri);
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let r = f.await.ok();
                    let _ = this.update(cx, |this, cx| {
                        if this.sheet.as_ref() != Some(&want) { return; }
                        this.menu_info = Some(r);
                        if let Some(album) = this.menu_go.take() { this.menu_go_to(album, cx); }
                        cx.notify();
                    });
                }).detach();
            }
            ui::menu::MenuTarget::Page { uri, .. } => {
                let f = api::in_library(&self.bridge, &uri);
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let r = f.await;
                    let _ = this.update(cx, |this, cx| { if let Err(e) = &r { note(&this.log, "bridge.error", &format!("inLibrary {e:?}")); }
                        let r = r.ok(); if this.sheet.as_ref() == Some(&want) { this.menu_lib = r; cx.notify(); } });
                }).detach();
            }
        }
        self.open_sheet(sh, cx);
    }

    /// 曲メニューの「アルバムに移動」「アーティストに移動」。調べ中なら、済んでから動く
    pub(crate) fn menu_go_to(&mut self, album: bool, cx: &mut Context<Self>) {
        let Some(info) = &self.menu_info else { self.menu_go = Some(album); return };
        let uri = info.as_ref().map(|i| if album { i.album.clone() } else { i.artist.clone() }).unwrap_or_default();
        if uri.is_empty() {
            self.toast(if album { tr("アルバムが見つかりませんでした", "Couldn't find the album") } else { tr("アーティストが見つかりませんでした", "Couldn't find the artist") }, cx);
            return;
        }
        self.go_to(&uri, cx);
    }

    /// メニューを閉じ、プレーヤーも閉じてページを開く
    pub(crate) fn go_to(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.sheet = None;
        self.nav.player_open = false;
        self.open(uri, cx);
    }

    /// メニューの操作：先に閉じ、済んだらお知らせ
    pub(crate) fn menu_act(&mut self, f: impl std::future::Future<Output = Result<serde_json::Value, BridgeError>> + 'static, key: &str, done: &'static str, cx: &mut Context<Self>) {
        self.sheet = None;
        self.run(f, key, cx, move |this, _, cx| this.toast(done, cx));
    }

    /// リンクをクリップボードへ
    pub(crate) fn copy_link(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.sheet = None;
        let Some(url) = model::share_url(uri) else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
        self.toast(tr("リンクをコピーしました", "Link copied"), cx);
    }

    /// ライブラリの「＋」：作成のシート
    pub(crate) fn open_create(&mut self, cx: &mut Context<Self>) {
        self.create_kind = None;
        self.open_sheet(ui::sheet::Sheet::Create, cx);
    }

    /// 作るものを選んだ：名前の欄に決まりの名前を入れてフォーカス
    pub(crate) fn name_new(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.create_kind = Some(kind);
        let name = if kind == "playlist" { tr("マイプレイリスト", "My playlist") } else { tr("新しいフォルダ", "New folder") };
        self.create_input.update(cx, |i, cx| i.set_text(name, window, cx));
        window.focus(&self.create_input.focus_handle(cx), cx);
        cx.notify();
    }

    /// 名前を付けて作る（空なら作らない）。プレイリストは作ったらそのページを開く
    pub(crate) fn create_now(&mut self, cx: &mut Context<Self>) {
        let name = self.create_input.read(cx).text().trim().to_string();
        let Some(kind) = self.create_kind.filter(|_| !name.is_empty()) else { return };
        self.sheet = None;
        let done = if i18n::is_ja() { format!("「{name}」を作成しました") } else { format!("Created \"{name}\"") };
        let bridge = self.bridge.clone();
        let f = async move {
            if kind == "playlist" { api::create_playlist(&bridge, &name).await } else { api::create_folder(&bridge, &name).await.map(|_| String::new()) }
        };
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = f.await;
            let _ = this.update(cx, |this, cx| match r {
                Ok(uri) => { this.toast(&done, cx); this.reload_library(cx); if !uri.is_empty() { this.open(&uri, cx); } }
                Err(e) => { note(&this.log, "bridge.error", &format!("create {e:?}")); this.toast(tr("作成できませんでした", "Couldn't create it"), cx); }
            });
        }).detach();
        cx.notify();
    }

    /// デバイスのシートを開いているあいだ、2 秒ごとに読み直す（閉じたら止まる）
    fn poll_devices(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
            let Ok(f) = this.update(cx, |this, _| (this.sheet == Some(ui::sheet::Sheet::Devices)).then(|| api::devices(&this.bridge))) else { break };
            let Some(f) = f else { break };
            if let Ok(d) = f.await { if this.update(cx, |this, cx| { this.devices = Some(d); cx.notify(); }).is_err() { break; } }
            cx.background_executor().timer(Duration::from_secs(2)).await;
        }).detach();
    }

    /// 再生をそのデバイスへ移す。いま鳴っている所なら閉じるだけ。移せたら閉じる
    pub(crate) fn transfer_to(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.devices.as_ref().is_some_and(|d| d.active == id) { self.sheet = None; cx.notify(); return; }
        self.dev_busy = Some(id.to_string());
        self.dev_failed = None;
        let (u, f) = (id.to_string(), api::transfer(&self.bridge, id));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ok = f.await.unwrap_or(false);
            let _ = this.update(cx, |this, cx| {
                this.dev_busy = None;
                if ok { this.sheet = None; } else { this.dev_failed = Some(u); }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    /// Glass のプレーヤーの面を替える。出ている面をもう一度選んだらジャケットに戻る
    pub(crate) fn set_pane(&mut self, pane: u8, cx: &mut Context<Self>) {
        self.nav.pane = if self.nav.pane == pane { 0 } else { pane };
        self.player_scroll.set_offset(gpui::Point::default());
        self.lyrics_shown.set(None);
        if self.nav.pane == 2 { self.load_queue(cx); }
        cx.notify();
    }

    /// ミニプレーヤーの歌詞・キューのボタン（Glass）：その面でプレーヤーを開く
    pub(crate) fn open_pane(&mut self, pane: u8, cx: &mut Context<Self>) { self.open_player(cx); self.set_pane(pane, cx); }

    /// 全画面プレーヤーを、いちばん上から開く
    pub(crate) fn open_player(&mut self, cx: &mut Context<Self>) {
        if !self.state.as_ref().is_some_and(|s| s.has) { return; }
        self.nav.open_player();
        self.player_scroll.set_offset(gpui::Point::default());
        // つまみをつかんだまま閉じていたら、忘れる
        self.seek.dragging = None;
        cx.notify();
    }

    /// サイドバーの「ライブラリ」の行（Glass）。kind が None なら最近追加した項目
    pub(crate) fn open_kind(&mut self, kind: Option<&'static str>, cx: &mut Context<Self>) {
        self.nav.select_root(Tab::Library);
        self.lib.filter = kind;
        cx.notify();
    }

    fn load_queue(&mut self, cx: &mut Context<Self>) {
        self.queue_for = self.state.as_ref().map(|s| s.uri.clone()).unwrap_or_default();
        self.run(api::queue_list(&self.bridge), "queueList", cx, |this, q, _| this.queue = Some(q));
    }

    /// 操作の 300 ms 後に読み直す（Web Player に反映されるのを待つ）
    fn reload_queue_soon(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let _ = this.update(cx, |this, cx| this.load_queue(cx));
        }).detach();
    }

    pub(crate) fn queue_skip(&mut self, i: &queue::QItem, cx: &mut Context<Self>) {
        self.run(api::skip_to(&self.bridge, i), "skipTo", cx, |_, _, _| {});
        self.reload_queue_soon(cx);
    }

    pub(crate) fn queue_remove(&mut self, i: &queue::QItem, cx: &mut Context<Self>) {
        if let Some(q) = self.queue.as_mut() { q.queued.retain(|x| x != i); q.next.retain(|x| x != i); }
        self.run(api::unqueue(&self.bridge, i), "unqueue", cx, |_, _, _| {});
        self.reload_queue_soon(cx);
        cx.notify();
    }

    /// つかんだ行を放す。動いていれば並びを先に替え、橋に送る
    pub(crate) fn queue_drop(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.qdrag.take() else { return };
        cx.notify();
        let Some(q) = self.queue.as_mut() else { return };
        let list = if d.section == 0 { &mut q.queued } else { &mut q.next };
        if d.from >= list.len() { return; }
        let to = queue::drop_index(d.from, d.dy, ui::queue::ROW_H, list.len());
        let x = list.remove(d.from);
        list.insert(to, x);
        if let Some((item, target, after)) = queue::reorder_args(list, to, d.from) {
            self.run(api::reorder(&self.bridge, &item, &target, after), "reorder", cx, |_, _, _| {});
            self.reload_queue_soon(cx);
        }
    }

    /// タイマーの残りの分（掛けていなければ None）
    pub(crate) fn timer_minutes_left(&self) -> Option<u64> { self.timer.ends_at.map(|_| self.timer.minutes_left(Instant::now())) }

    /// おやすみタイマーを掛ける（前のは落とす）。0 なら切る。時間が来たら一時停止して切る
    pub(crate) fn set_timer(&mut self, min: u64, cx: &mut Context<Self>) {
        self.timer_task = None;
        self.sheet = None;
        if min == 0 {
            self.timer.ends_at = None;
            self.toast(tr("タイマーをオフにしました", "Sleep timer turned off"), cx);
            return;
        }
        let d = Duration::from_secs(min * 60);
        self.timer.ends_at = Some(Instant::now() + d);
        self.timer_task = Some(cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(d).await;
            let _ = this.update(cx, |this, cx| {
                note(&this.log, "sleep.fire", "");
                this.timer.ends_at = None;
                this.timer_task = None;
                this.simple("pause", cx);
                cx.notify();
            });
        }));
        let label = sleep::duration_label(min);
        self.toast(&if i18n::is_ja() { format!("{label}後に停止します") } else { format!("Stopping in {label}") }, cx);
    }

    /// 下に少しのあいだお知らせを出す
    pub(crate) fn toast(&mut self, text: &str, cx: &mut Context<Self>) {
        self.toast = Some(toast::Toast::new(text, Instant::now()));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(toast::SHOW).await;
            let _ = this.update(cx, |this, cx| { if this.toast.as_ref().is_some_and(|t| !t.visible(Instant::now())) { this.toast = None; cx.notify(); } });
        }).detach();
        cx.notify();
    }

    pub(crate) fn setting(&self, name: &str, fallback: &str) -> String { self.store.get(name, fallback) }

    pub(crate) fn volume(&self) -> f32 { self.volume_drag.map_or_else(|| settings::volume_value(&self.setting("volume", "1")), |(_, v)| v) }

    /// 音量バーを動かした。すぐ鳴る音に効かせ、覚えるのは離したとき
    pub(crate) fn volume_move(&mut self, drag: ui::volume::Drag, cx: &mut Context<Self>) {
        self.volume_drag = Some(drag);
        self.tell_setting("volume", &format!("{:.3}", drag.1));
        cx.notify();
    }

    pub(crate) fn volume_release(&mut self, cx: &mut Context<Self>) {
        if let Some((_, v)) = self.volume_drag.take() { self.set_setting("volume", &format!("{v:.3}"), cx); }
    }

    /// ページ（shim.js）に設定の値を知らせる
    fn tell_setting(&self, name: &str, value: &str) {
        let js = serde_json::json!([name, value]);
        self.web.eval(&format!("window.__native && __native.applySetting && __native.applySetting.apply(null, {js})"));
    }

    /// 設定を変える。ページ（shim.js）にも知らせ、すぐ効くものは当てる
    pub(crate) fn set_setting(&mut self, name: &str, value: &str, cx: &mut Context<Self>) {
        if let Err(e) = self.store.set(name, value) { note(&self.log, "settings.save", &e.to_string()); }
        self.tell_setting(name, value);
        match name {
            "gapless" | "crossfade" | "quality" => self.apply_playback(cx),
            "accent" | "amoled" | "theme" => {
                self.colors = pick_colors(&self.store, self.light);
                icons::set_glass(self.colors.glass);
                // Glass のホームには絞り込みが無く、Classic には「見つける」が無い
                if self.colors.glass { self.facet.clear(); } else { self.nav.leave_browse(); }
            }
            "lang" => i18n::set_lang(value),
            "background" => self.background.set(value != "false"),
            _ => {}
        }
        if name == "quality" { self.read_bitrate(cx); }
        cx.notify();
    }

    /// 再生の設定を橋に当てる（準備ができたときと、設定を変えたとき。Android の MainActivity と同じ）
    fn apply_playback(&mut self, cx: &mut Context<Self>) {
        if !self.ready { return; }
        let on = self.setting("gapless", "true") == "true";
        let sec = settings::crossfade_value(&self.setting("crossfade", "0"));
        let level = self.setting("quality", "auto");
        self.run(api::act(&self.bridge, "gapless", serde_json::json!({"on": on})), "gapless", cx, |_, _, _| {});
        self.run(api::act(&self.bridge, "crossfade", serde_json::json!({"sec": sec})), "crossfade", cx, |_, _, _| {});
        self.run(api::act(&self.bridge, "quality", serde_json::json!({"level": level})), "quality", cx, |_, _, _| {});
    }

    fn read_bitrate(&mut self, cx: &mut Context<Self>) {
        self.bitrate = None;
        self.run(api::act(&self.bridge, "bitrate", serde_json::json!({})), "bitrate", cx, |this, v, _| this.bitrate = Some(v.as_i64().unwrap_or(0)));
    }

    /// 設定を開く（page が "" なら一覧）。開いている設定の上に同じものは積まない
    pub(crate) fn open_settings(&mut self, page: &str, cx: &mut Context<Self>) {
        let uri = if page.is_empty() { "app:settings".to_string() } else { format!("app:settings:{page}") };
        if self.nav.top() != Some(uri.as_str()) { self.nav.open(&uri); }
        if page == "quality" { self.read_bitrate(cx); }
        cx.notify();
    }

    pub(crate) fn open_recents(&mut self, cx: &mut Context<Self>) {
        self.nav.open("app:recents");
        self.run(api::recents(&self.bridge), "recents", cx, |this, (l, raw), _| { let _ = this.store.cache_set("recents", &raw); this.recents = Some(l); });
        cx.notify();
    }

    pub(crate) fn load_news(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        self.news_type = kind;
        self.run(api::whats_new(&self.bridge, kind), &format!("news:{kind}"), cx, move |this, l, _| { this.news.insert(kind, l); });
        cx.notify();
    }

    /// 今日の日付と、Mac の時差（起動したときに読んだもの）
    pub(crate) fn today(&self) -> (time::Date, time::UtcOffset) {
        let o = self.log.offset();
        (time::OffsetDateTime::now_utc().to_offset(o).date(), o)
    }

    /// プロフィールを開く（id が "" なら自分）
    pub(crate) fn open_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.nav.open(&format!("app:profile:{id}"));
        let key = id.to_string();
        self.run(api::profile(&self.bridge, (!id.is_empty()).then_some(id)), &format!("profile:{id}"), cx, move |this, p, cx| { this.want_art(&p.image, cx); this.profiles.insert(key, p); });
        cx.notify();
    }

    pub(crate) fn open_follows(&mut self, id: &str, followers: bool, cx: &mut Context<Self>) {
        self.nav.open(&format!("app:follows:{id}:{followers}"));
        let key = format!("follows:{id}:{followers}");
        self.run(api::follow_list(&self.bridge, id, followers), &key.clone(), cx, move |this, l, _| { this.follows.insert(key, l); });
        cx.notify();
    }

    /// 表示を先に替える。失敗したら戻す
    pub(crate) fn follow_user(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        self.follow_on.insert(uri.to_string(), on);
        let (u, f) = (uri.to_string(), api::follow_user(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("followUser {e:?}")); this.follow_on.insert(u, !on); cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    pub(crate) fn edit_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.profiles.get("").map_or_else(|| self.user_name(), |p| p.name.clone());
        self.profile_input.update(cx, |i, cx| i.set_text(&name, window, cx));
        window.focus(&self.profile_input.focus_handle(cx), cx);
        self.open_sheet(ui::sheet::Sheet::EditProfile, cx);
    }

    /// 名前を保存する（30 文字まで）。済んだら自分のプロフィールと名前を読み直す
    pub(crate) fn save_profile(&mut self, cx: &mut Context<Self>) {
        let name: String = self.profile_input.read(cx).text().trim().chars().take(30).collect();
        if name.is_empty() { return; }
        self.saving = true;
        let f = api::edit_profile(&self.bridge, Some(&name));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ok = matches!(f.await, Ok(serde_json::Value::Bool(true)));
            let _ = this.update(cx, |this, cx| {
                this.saving = false;
                this.toast(if ok { tr("プロフィールを更新しました", "Profile updated") } else { tr("保存できませんでした", "Couldn't save") }, cx);
                if ok {
                    this.sheet = None;
                    this.run(api::profile(&this.bridge, None), "profile:", cx, |this, p, _| { this.profiles.insert(String::new(), p); });
                    this.run(api::user(&this.bridge), "user", cx, |this, u, _| { if let Some(u) = &u { let _ = this.store.cache_set("user", &u.to_json()); } this.user = u; });
                }
            });
        }).detach();
        cx.notify();
    }

    /// ジャケットの色。まだなら灰色
    pub(crate) fn art_of(&self, url: &str) -> u32 { self.arts_of(url).main }
    pub(crate) fn arts_of(&self, url: &str) -> art_color::Art { self.art.get(url).copied().unwrap_or(art_color::GRAY) }

    /// ジャケットの色を裏で読む（読み終えたら描き直す）
    pub(crate) fn want_art(&mut self, url: &str, cx: &mut Context<Self>) {
        if url.is_empty() || self.art.contains_key(url) || !self.art_pending.insert(url.to_string()) { return; }
        let (u, (tx, rx)) = (url.to_string(), futures::channel::oneshot::channel());
        let u2 = u.clone();
        std::thread::spawn(move || { let _ = tx.send(art_color::of_url(&u2)); });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = rx.await;
            let _ = this.update(cx, |this, cx| {
                this.art_pending.remove(&u);
                let Ok(r) = r else { return };
                if let Err(e) = &r { note(&this.log, "art.error", &e.to_string()); }
                this.art.insert(u, art_color::or_gray(r));
                cx.notify();
            });
        }).detach();
    }

    /// いまの曲の歌詞（読めていれば）
    pub(crate) fn lyrics_for(&self, uri: &str) -> Option<&lyrics::Lyrics> {
        self.lyrics.as_ref().filter(|(u, _)| u == uri).and_then(|(_, l)| l.as_ref())
    }

    /// 曲が変わったら歌詞を読み直す（曲のときだけ）
    fn want_lyrics(&mut self, uri: &str, image: &str, cx: &mut Context<Self>) {
        // 準備ができるまでは読まない（できたあとの描き直しで読む）
        if !self.ready || self.lyrics.as_ref().is_some_and(|(u, _)| u == uri) { return; }
        self.lyrics = Some((uri.to_string(), None));
        self.lyrics_shown.set(None);
        if !uri.starts_with("spotify:track:") { return; }
        let u = uri.to_string();
        self.run(api::lyrics(&self.bridge, uri, image), "lyrics", cx, move |this, l, _| {
            if let Some((cur, slot)) = this.lyrics.as_mut() { if *cur == u { *slot = Some(l); } }
        });
    }

    /// アーティストが変わったら「アーティストについて」を、曲が変わったら「次に再生」を読み直す
    fn want_extras(&mut self, cx: &mut Context<Self>) {
        let Some((uri, artist)) = self.state.as_ref().map(|s| (s.uri.clone(), s.artist_uri.clone())) else { return };
        if !self.ready { return; }
        if !artist.is_empty() && self.about.as_ref().is_none_or(|(a, _)| *a != artist) {
            self.about = Some((artist.clone(), None));
            self.run(api::about(&self.bridge, &artist), "about", cx, move |this, a, _| {
                if let Some((cur, slot)) = this.about.as_mut() { if *cur == artist { *slot = Some(a); } }
            });
        }
        if self.next_up.as_ref().is_none_or(|(u, _)| *u != uri) {
            self.next_up = Some((uri.clone(), None));
            self.run(api::next_up(&self.bridge), "nextUp", cx, move |this, t, _| {
                if let Some((cur, slot)) = this.next_up.as_mut() { if *cur == uri { *slot = t; } }
            });
        }
    }

    /// アーティストのフォローを切り替える。表示を先に替え、失敗したら戻す
    pub(crate) fn follow_artist(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        self.follow_on.insert(uri.to_string(), on);
        let (u, f) = (uri.to_string(), api::follow(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("follow {e:?}")); this.follow_on.insert(u, !on); cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    pub(crate) fn user_name(&self) -> String { self.user.as_ref().map_or(String::new(), |u| u.name.clone()) }

    /// WebKit のデータ（Cookie など）を消して、ログインの画面を出す
    pub(crate) fn logout(&mut self, cx: &mut Context<Self>) {
        // Android と同じく、前のアカウントの覚えと記録も消す（設定は残す）
        self.web.logout();
        if let Err(e) = self.store.clear_cache() { note(&self.log, "cache.clear", &e.to_string()); }
        self.log.clear();
        note(&self.log, "account.logout", "");
        self.logged_in = Some(false);
        self.nav = Nav::default();
        (self.state, self.home, self.user, self.recents, self.queue, self.about, self.next_up, self.lyrics) = (None, None, None, None, None, None, None, None);
        (self.library, self.browse) = (vec![], vec![]);
        self.feeds.clear(); self.profiles.clear(); self.follows.clear(); self.follow_on.clear(); self.news.clear(); self.feed_pages.clear();
        self.pages = PageCache::default();
        cx.notify();
    }

    pub(crate) fn reveal_log(&self) {
        let _ = std::process::Command::new("open").arg("-R").arg(self.log.path()).spawn();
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
