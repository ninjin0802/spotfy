// 裏で動く Web Player（bridge.js）とのやりとり。Android の Bridge.kt と同じ受け持ち
use futures::channel::oneshot;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 返事を待つ長さ（Android と同じ）
pub const CALL_TIMEOUT: Duration = Duration::from_secs(40);

#[derive(Debug, Clone, PartialEq)]
pub enum BridgeError {
    Timeout,
    /// ページを移った・読み直した
    Reset,
    Js(String),
}

#[derive(Debug)]
pub enum PageEvent {
    Ready,
    Health(Vec<String>),
    State(PlayerState),
    Playing(bool),
    Debug { event: String, detail: String },
    Other(Value),
}

/// bridge.js の snapshot()。Spotify の更新で欄が欠けても、初めの値で埋める
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerState {
    pub has: bool,
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub image: String,
    pub artist_uri: String,
    pub device: String,
    pub device_type: String,
    pub context_name: String,
    pub context_uri: String,
    pub playing: bool,
    pub buffering: bool,
    pub liked: bool,
    pub pos: f64,
    pub dur: f64,
    pub shuffle: bool,
    pub repeat: i64,
    #[serde(skip)]
    pub received_at: Instant,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState {
            has: false, uri: String::new(), title: String::new(), artist: String::new(), album: String::new(),
            image: String::new(), artist_uri: String::new(), device: String::new(), device_type: String::new(),
            context_name: String::new(), context_uri: String::new(), playing: false, buffering: false,
            liked: false, pos: 0.0, dur: 0.0, shuffle: false, repeat: 0, received_at: Instant::now(),
        }
    }
}

impl PlayerState {
    /// 「プレイリストから再生中」などの見出し（Android の contextLabel と同じ）
    pub fn context_label(&self) -> &'static str {
        use crate::i18n::tr;
        let u = &self.context_uri;
        if u.starts_with("spotify:album:") { tr("アルバムから再生中", "Playing from album") }
        else if u.starts_with("spotify:artist:") { tr("アーティストから再生中", "Playing from artist") }
        else if u.contains(":collection") { tr("お気に入りの曲から再生中", "Playing from Liked Songs") }
        else if u.starts_with("spotify:show:") { tr("ポッドキャストから再生中", "Playing from podcast") }
        else if !u.is_empty() { tr("プレイリストから再生中", "Playing from playlist") }
        else { tr("再生中", "Now playing") }
    }

    /// 次の起動ですぐ出すために覚える形。一時停止として書く（Android と同じ）
    pub fn cache_json(&self) -> String {
        serde_json::to_string(&PlayerState { playing: false, ..self.clone() }).unwrap_or_default()
    }

    /// いまの位置（ms）。再生中なら受け取ってから経った分を足す
    pub fn position_now(&self) -> f64 {
        if !self.playing {
            return self.pos;
        }
        (self.pos + self.received_at.elapsed().as_secs_f64() * 1000.0).min(self.dur.max(self.pos))
    }
}

/// 欄ごとに読み、null や型の合わない欄は捨てて初めの値にする（1 つの欄のせいで知らせ全体を捨てない）
pub fn lenient_state(v: &Value) -> PlayerState {
    let ok: serde_json::Map<String, Value> = v.as_object().into_iter().flatten()
        .filter(|(k, v)| serde_json::from_value::<PlayerState>(serde_json::json!({ k.as_str(): v })).is_ok())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    serde_json::from_value(Value::Object(ok)).unwrap_or_default()
}

/// ページで動かす呼び出し。名前と引数は JSON にし、< も逃がしてページのコードとして読まれないようにする
pub fn call_script(id: u64, method: &str, args: &Value) -> String {
    let q = |v: &Value| v.to_string().replace('<', "\\u003c");
    format!("window.__mb && __mb.call({id}, {}, {})", q(&Value::from(method)), q(args))
}

struct Pending {
    tx: oneshot::Sender<Result<Value, BridgeError>>,
    at: Instant,
}

#[derive(Default)]
struct Inner {
    ready: bool,
    /// 準備ができる前に頼まれた呼び出し
    queued: Vec<(u64, String)>,
    pending: HashMap<u64, Pending>,
}

pub struct Bridge {
    eval: Arc<dyn Fn(String) + Send + Sync>,
    next_id: AtomicU64,
    inner: Mutex<Inner>,
}

impl Bridge {
    pub fn new(eval: Arc<dyn Fn(String) + Send + Sync>) -> Bridge {
        Bridge { eval, next_id: AtomicU64::new(1), inner: Mutex::default() }
    }

    pub fn call(&self, method: &str, args: Value) -> impl Future<Output = Result<Value, BridgeError>> + use<> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        let script = call_script(id, method, &args);
        let send_now = {
            let mut g = self.inner.lock().unwrap();
            g.pending.insert(id, Pending { tx, at: Instant::now() });
            if !g.ready { g.queued.push((id, script.clone())); }
            g.ready
        };
        if send_now { (self.eval)(script); }
        async move { rx.await.unwrap_or(Err(BridgeError::Reset)) }
    }

    /// ページからの知らせ。bres はここで済ませて None
    pub fn on_message(&self, raw: &str) -> Option<PageEvent> {
        let m: Value = serde_json::from_str(raw).ok()?;
        let text = |k: &str| m[k].as_str().unwrap_or_default().to_string();
        Some(match m["type"].as_str().unwrap_or_default() {
            "bready" => {
                let queued = {
                    let mut g = self.inner.lock().unwrap();
                    g.ready = true;
                    // 打ち切った（pending に無い）ものは送らない
                    let q = std::mem::take(&mut g.queued);
                    q.into_iter().filter(|(id, _)| g.pending.contains_key(id)).map(|(_, s)| s).collect::<Vec<_>>()
                };
                queued.into_iter().for_each(|s| (self.eval)(s));
                PageEvent::Ready
            }
            "bres" => {
                let p = self.inner.lock().unwrap().pending.remove(&m["id"].as_u64()?)?;
                let r = if m["ok"].as_bool() == Some(true) { Ok(m["value"].clone()) } else { Err(BridgeError::Js(text("error"))) };
                let _ = p.tx.send(r);
                return None;
            }
            "bstate" => {
                let mut s = lenient_state(&m["value"]);
                s.received_at = Instant::now();
                PageEvent::State(s)
            }
            "playing" => PageEvent::Playing(m["value"].as_bool().unwrap_or(false)),
            "bhealth" => PageEvent::Health(serde_json::from_value(m["missing"].clone()).unwrap_or_default()),
            "debug" => PageEvent::Debug { event: text("event"), detail: text("detail") },
            _ => PageEvent::Other(m),
        })
    }

    /// ページを移ったら呼ぶ。待っている呼び出しはすべて失敗で返す
    pub fn reset(&self) {
        let mut g = self.inner.lock().unwrap();
        g.ready = false;
        g.queued.clear();
        for (_, p) in g.pending.drain() { let _ = p.tx.send(Err(BridgeError::Reset)); }
    }

    /// 1 秒ごとくらいに呼ぶ。CALL_TIMEOUT より古い呼び出しを打ち切る
    pub fn expire(&self, now: Instant) {
        let mut g = self.inner.lock().unwrap();
        let old: Vec<u64> = g.pending.iter().filter(|(_, p)| now.duration_since(p.at) > CALL_TIMEOUT).map(|(id, _)| *id).collect();
        for id in old {
            if let Some(p) = g.pending.remove(&id) { let _ = p.tx.send(Err(BridgeError::Timeout)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use serde_json::json;
    use std::sync::Mutex as StdMutex;
    use std::time::{Duration, Instant};

    fn bridge() -> (Bridge, Arc<StdMutex<Vec<String>>>) {
        let sent = Arc::new(StdMutex::new(Vec::new()));
        let s = sent.clone();
        (Bridge::new(Arc::new(move |js| s.lock().unwrap().push(js))), sent)
    }

    fn args_of(script: &str) -> (serde_json::Value, serde_json::Value) {
        // window.__mb && __mb.call(<id>, <method>, <args>)
        let inner = script.split_once("__mb.call(").unwrap().1.strip_suffix(')').unwrap();
        let v: serde_json::Value = serde_json::from_str(&format!("[{inner}]")).unwrap();
        (v[1].clone(), v[2].clone())
    }

    #[test]
    fn call_script_escapes() {
        let s = call_script(7, "a\"b</script>", &json!({"x": "\""}));
        assert!(s.starts_with("window.__mb && __mb.call(7, "));
        let (m, a) = args_of(&s);
        assert_eq!(m, "a\"b</script>");
        assert_eq!(a, json!({"x": "\""}));
        assert!(!s.contains("</script>"), "ページの中で script を閉じられないよう < を逃がす");
    }

    #[test]
    fn waits_for_ready() {
        let (b, sent) = bridge();
        let f = b.call("home", json!({}));
        assert!(sent.lock().unwrap().is_empty());
        assert!(b.on_message(r#"{"type":"bready"}"#).is_some());
        assert_eq!(sent.lock().unwrap().len(), 1);
        drop(f);
    }

    #[test]
    fn bres_ok_resolves() {
        let (b, _) = bridge();
        b.on_message(r#"{"type":"bready"}"#);
        let f = b.call("home", json!({}));
        assert!(b.on_message(r#"{"type":"bres","id":1,"ok":true,"value":[1]}"#).is_none());
        assert_eq!(block_on(f).unwrap(), json!([1]));
    }

    #[test]
    fn bres_error() {
        let (b, _) = bridge();
        b.on_message(r#"{"type":"bready"}"#);
        let f = b.call("home", json!({}));
        b.on_message(r#"{"type":"bres","id":1,"ok":false,"error":"x"}"#);
        assert_eq!(block_on(f), Err(BridgeError::Js("x".into())));
    }

    #[test]
    fn unknown_id_and_garbage_ignored() {
        let (b, _) = bridge();
        assert!(b.on_message(r#"{"type":"bres","id":99,"ok":true,"value":1}"#).is_none());
        assert!(b.on_message("not json").is_none());
        assert!(matches!(b.on_message("{}"), Some(PageEvent::Other(_))));
    }

    #[test]
    fn reset_rejects_pending() {
        let (b, sent) = bridge();
        b.on_message(r#"{"type":"bready"}"#);
        let f = b.call("home", json!({}));
        b.reset();
        assert_eq!(block_on(f), Err(BridgeError::Reset));
        // 準備も「まだ」に戻る
        let _g = b.call("home", json!({}));
        assert_eq!(sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn expire_times_out_old_calls() {
        let (b, _) = bridge();
        let f = b.call("home", json!({}));
        b.expire(Instant::now() + Duration::from_secs(39));
        let g = b.call("library", json!({}));
        b.expire(Instant::now() + Duration::from_secs(41));
        assert_eq!(block_on(f), Err(BridgeError::Timeout));
        assert_eq!(block_on(g), Err(BridgeError::Timeout));
    }

    // 打ち切った呼び出しは、あとで準備ができても動かさない（⏭ を何度も押した分が、まとめて動かない）
    #[test]
    fn expired_queued_call_is_not_sent_later() {
        let (b, sent) = bridge();
        let f = b.call("next", json!({}));
        b.expire(Instant::now() + Duration::from_secs(41));
        assert_eq!(block_on(f), Err(BridgeError::Timeout));
        let _g = b.call("prev", json!({}));
        b.on_message(r#"{"type":"bready"}"#);
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(args_of(&sent[0]).0, json!("prev"));
    }

    #[test]
    fn context_labels() {
        crate::i18n::set_lang_for_test(true);
        let l = |u: &str| PlayerState { context_uri: u.into(), ..PlayerState::default() }.context_label();
        assert_eq!(l("spotify:album:1"), "アルバムから再生中");
        assert_eq!(l("spotify:artist:1"), "アーティストから再生中");
        assert_eq!(l("spotify:user:u:collection"), "お気に入りの曲から再生中");
        assert_eq!(l("spotify:show:1"), "ポッドキャストから再生中");
        assert_eq!(l("spotify:playlist:1"), "プレイリストから再生中");
        assert_eq!(l(""), "再生中");
    }

    #[test]
    fn player_cache_is_paused() {
        let (b, _) = bridge();
        let Some(PageEvent::State(s)) = b.on_message(r#"{"type":"bstate","value":{"has":true,"title":"t","playing":true,"contextUri":"c"}}"#) else { panic!() };
        let back = lenient_state(&serde_json::from_str(&s.cache_json()).unwrap());
        assert!(!back.playing);
        assert_eq!(back.title, "t");
        assert_eq!(back.context_uri, "c");
    }

    #[test]
    fn state_tolerates_missing_fields() {
        let (b, _) = bridge();
        let Some(PageEvent::State(s)) = b.on_message(r#"{"type":"bstate","value":{"title":"t","contextUri":"c","extra":1}}"#) else { panic!() };
        assert_eq!(s.title, "t");
        assert_eq!(s.context_uri, "c");
        assert!(!s.playing);
        assert_eq!(s.dur, 0.0);
    }

    #[test]
    fn state_tolerates_nulls_and_wrong_types() {
        let (b, _) = bridge();
        let Some(PageEvent::State(s)) = b.on_message(r#"{"type":"bstate","value":{"title":"t","image":null,"playing":true,"repeat":"x","pos":null}}"#) else { panic!() };
        assert_eq!(s.title, "t");
        assert!(s.playing);
        assert_eq!(s.image, "");
        assert_eq!(s.repeat, 0);
    }

    #[test]
    fn other_events() {
        let (b, _) = bridge();
        assert!(matches!(b.on_message(r#"{"type":"playing","value":true}"#), Some(PageEvent::Playing(true))));
        let Some(PageEvent::Health(m)) = b.on_message(r#"{"type":"bhealth","missing":["a"]}"#) else { panic!() };
        assert_eq!(m, vec!["a".to_string()]);
        let Some(PageEvent::Debug { event, detail }) = b.on_message(r#"{"type":"debug","event":"e","detail":"d"}"#) else { panic!() };
        assert_eq!((event.as_str(), detail.as_str()), ("e", "d"));
    }

    #[test]
    fn position_now_caps_at_dur() {
        let s = PlayerState { playing: true, pos: 1000.0, dur: 1500.0, received_at: Instant::now() - Duration::from_secs(1), ..Default::default() };
        assert_eq!(s.position_now(), 1500.0);
        let p = PlayerState { playing: false, pos: 1000.0, dur: 1500.0, received_at: Instant::now() - Duration::from_secs(1), ..Default::default() };
        assert_eq!(p.position_now(), 1000.0);
    }
}
