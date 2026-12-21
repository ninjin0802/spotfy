// spotfy の Mac 版。見えない WKWebView で Spotify Web Player を動かし、画面は gpui で描く
mod api;
mod bridge;
mod http;
mod i18n;
mod icons;
mod model;
mod log;
mod page;
mod store;
mod theme;
mod ui;
mod web;

use bridge::{Bridge, PageEvent, PlayerState};
use log::Log;
use futures::{StreamExt as _, channel::mpsc};
use gpui::{
    App, AsyncApp, Bounds, Context, FocusHandle, KeyBinding, Menu, MenuItem, OsAction, Task, TaskExt as _, TitlebarOptions,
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

actions!(spotfy, [Quit, HideApp, TogglePlay, Undo, Redo, Cut, Copy, Paste, SelectAll]);

struct Root {
    log: Arc<Log>,
    colors: theme::Colors,
    focus: FocusHandle,
    web: Web,
    bridge: Arc<Bridge>,
    /// まだ確かめていなければ None
    logged_in: Option<bool>,
    ready: bool,
    host: String,
    state: Option<PlayerState>,
    store: Store,
    _tasks: Vec<Task<()>>,
}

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
        let colors = theme::classic(&store.get("accent", "green"), store.get("amoled", "false") == "true");
        // 窓を閉じても終わらず、アプリを隠すだけ（Dock のアイコンで戻る）。background がオフなら一時停止する
        let background = store.get("background", "true") != "false";
        let (b, l) = (bridge.clone(), log.clone());
        window.on_window_should_close(cx, move |_, cx| {
            if !background { call(&b, &l, "pause", cx); }
            cx.hide();
            false
        });
        // 前回の曲を一時停止のまま先に出す
        let state = store.cache_get("player").and_then(|j| serde_json::from_str(&j).ok()).map(|v| bridge::lenient_state(&v)).filter(|s| s.has);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Root { log, colors, focus, web, bridge, logged_in: None, ready: false, host: String::new(), state, store, _tasks: vec![ipc, evals, tick] }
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
            Some(PageEvent::Ready) => { self.ready = true; note(&self.log, "bridge.ready", ""); cx.notify(); }
            Some(PageEvent::State(s)) => {
                // 次の起動ですぐ出せるよう、曲が変わったときだけ覚える（一時停止として）
                if s.has && self.state.as_ref().is_none_or(|o| o.uri != s.uri) { let _ = self.store.cache_set("player", &s.cache_json()); }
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

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // ログインしていないあいだは WebView を窓いっぱいに出し、ログインできたら 1×1 にして隠す
        let web = if web_hidden(self.logged_in, &self.host) {
            div().absolute().top_0().left_0().size(px(1.)).child(self.web.view.clone())
        } else {
            div().absolute().top_0().left_0().size_full().child(self.web.view.clone())
        };
        let (b, l) = (self.bridge.clone(), self.log.clone());
        let on: Rc<dyn Fn(&'static str, &mut App)> = Rc::new(move |m, cx| call(&b, &l, m, cx));
        let c = self.colors;
        // 左の一覧と真ん中の中身は段階 2 で作る
        div().size_full().relative().flex().flex_col().bg(rgb(c.bg)).text_color(rgb(c.fg))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &TogglePlay, _, cx| call(&this.bridge, &this.log, "toggle", cx)))
            .child(div().flex_1())
            .child(ui::mini_player::mini_player(self.state.as_ref(), self.ready, c, on))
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
    let app = gpui_platform::application().with_assets(icons::Assets).with_http_client(Arc::new(http::ImageClient));
    // 隠したあと Dock のアイコンを押したら戻す
    app.on_reopen(|cx| cx.activate(true));
    app.run(move |cx: &mut App| {
        let store = Store::open(&data_dir());
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &HideApp, cx| cx.hide());
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", HideApp, None),
            KeyBinding::new("space", TogglePlay, None),
            KeyBinding::new("cmd-z", Undo, None),
            KeyBinding::new("cmd-shift-z", Redo, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-a", SelectAll, None),
        ]);
        cx.set_menus([Menu::new("spotfy").items([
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
        let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("spotfy".into()), ..Default::default() }),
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
