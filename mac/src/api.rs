// bridge.js のメソッドを、型の付いた形で呼ぶ（Android の Bridge.kt と同じ名前と引数）
use crate::bridge::{Bridge, BridgeError};
use crate::lyrics::Lyrics;
use crate::queue::{QItem, Queue};
use crate::model::{TrackInfo, Devices, About, Track, Profile, Recent, User, Card, HomeFeed, Page, page_method};
use serde_json::{Value, json};
use std::future::Future;

type R<T> = Result<T, BridgeError>;

pub fn home(b: &Bridge, facet: &str) -> impl Future<Output = R<HomeFeed>> + use<> {
    let f = b.call("home", json!({"facet": facet}));
    async move { Ok(HomeFeed::parse(&f.await?)) }
}

pub fn page(b: &Bridge, uri: &str) -> impl Future<Output = R<Page>> + use<> {
    let (method, args) = page_method(uri);
    let (f, uri) = (b.call(method, args), uri.to_string());
    async move {
        let v = f.await?;
        Ok(if method == "liked" { Page::liked(&uri, &v) } else { Page::parse(&v) })
    }
}

fn cards(f: impl Future<Output = R<Value>>) -> impl Future<Output = R<Vec<Card>>> {
    async move { Ok(Card::parse_list(&f.await?)) }
}

pub fn search(b: &Bridge, q: &str) -> impl Future<Output = R<Vec<Card>>> + use<> { cards(b.call("search", json!({"q": q}))) }
pub fn library(b: &Bridge) -> impl Future<Output = R<Vec<Card>>> + use<> { cards(b.call("library", json!({}))) }
pub fn browse(b: &Bridge) -> impl Future<Output = R<Vec<Card>>> + use<> { cards(b.call("browse", json!({}))) }
pub fn recent(b: &Bridge) -> impl Future<Output = R<Vec<Card>>> + use<> { cards(b.call("recent", json!({}))) }

/// 結果を使わない操作
pub fn act(b: &Bridge, method: &str, args: Value) -> impl Future<Output = R<Value>> + use<> { b.call(method, args) }

pub fn save_recent(b: &Bridge, uri: &str) -> impl Future<Output = R<Value>> + use<> { act(b, "saveRecent", json!({"uri": uri})) }
pub fn remove_recent(b: &Bridge, uri: &str) -> impl Future<Output = R<Value>> + use<> { act(b, "removeRecent", json!({"uri": uri})) }
pub fn play(b: &Bridge, uri: &str, track: Option<&str>) -> impl Future<Output = R<Value>> + use<> {
    let mut a = json!({"uri": uri});
    if let Some(t) = track { a["track"] = t.into(); }
    act(b, "play", a)
}
pub fn like(b: &Bridge, uri: &str, on: bool) -> impl Future<Output = R<Value>> + use<> { act(b, "like", json!({"uri": uri, "on": on})) }
pub fn follow(b: &Bridge, uri: &str, on: bool) -> impl Future<Output = R<Value>> + use<> { act(b, "follow", json!({"uri": uri, "on": on})) }
pub fn seek(b: &Bridge, ms: u64) -> impl Future<Output = R<Value>> + use<> { act(b, "seek", json!({"ms": ms})) }
pub fn shuffle(b: &Bridge, on: bool) -> impl Future<Output = R<Value>> + use<> { act(b, "shuffle", json!({"on": on})) }
pub fn repeat(b: &Bridge, mode: u8) -> impl Future<Output = R<Value>> + use<> { act(b, "repeat", json!({"mode": mode})) }
/// 押したときの表示で、再生か一時停止かを決める（Android の toggle と同じ）
pub fn toggle(b: &Bridge, playing_now: bool) -> impl Future<Output = R<Value>> + use<> { act(b, if playing_now { "pause" } else { "resume" }, json!({})) }

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use std::sync::{Arc, Mutex};

    fn bridge() -> (Arc<Bridge>, Arc<Mutex<Vec<String>>>) {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let s = sent.clone();
        let b = Arc::new(Bridge::new(Arc::new(move |js| s.lock().unwrap().push(js))));
        b.on_message(r#"{"type":"bready"}"#);
        (b, sent)
    }

    // 送った呼び出しと同じ id で返事を返す
    fn answer(b: &Bridge, sent: &Mutex<Vec<String>>, value: &str) {
        let js = sent.lock().unwrap().last().unwrap().clone();
        let id: u64 = js.split("__mb.call(").nth(1).unwrap().split(',').next().unwrap().trim().parse().unwrap();
        b.on_message(&format!(r#"{{"type":"bres","id":{id},"ok":true,"value":{value}}}"#));
    }

    #[test]
    fn liked_page_via_api() {
        crate::i18n::set_lang_for_test(false);
        let (b, sent) = bridge();
        let f = page(&b, "spotify:collection:tracks");
        assert!(sent.lock().unwrap()[0].contains(r#""liked""#));
        answer(&b, &sent, r#"[{"uri":"spotify:track:1"}]"#);
        let p = block_on(f).unwrap();
        assert_eq!(p.title, "Liked Songs");
        assert_eq!(p.subtitle, "1 song");
    }

    #[test]
    fn play_with_track() {
        let (b, sent) = bridge();
        let _ = play(&b, "spotify:album:1", Some("spotify:track:2"));
        let js = sent.lock().unwrap()[0].clone();
        assert!(js.contains(r#""play""#) && js.contains(r#""track":"spotify:track:2""#));
        let _ = toggle(&b, true);
        assert!(sent.lock().unwrap()[1].contains(r#""pause""#));
    }
}

pub fn user(b: &Bridge) -> impl Future<Output = R<Option<User>>> + use<> {
    let f = b.call("user", json!({}));
    async move { Ok(User::parse(&f.await?)) }
}

/// 「最近」と、覚えておくための元の JSON
pub fn recents(b: &Bridge) -> impl Future<Output = R<(Vec<Recent>, String)>> + use<> {
    let f = b.call("recents", json!({}));
    async move { let v = f.await?; Ok((Recent::parse_list(&v), v.to_string())) }
}
pub fn whats_new(b: &Bridge, kind: &str) -> impl Future<Output = R<Vec<Card>>> + use<> { cards(b.call("whatsNew", json!({"type": kind}))) }

/// id が None なら自分
pub fn profile(b: &Bridge, id: Option<&str>) -> impl Future<Output = R<Profile>> + use<> {
    let f = b.call("profile", id.map_or(json!({}), |id| json!({"id": id})));
    async move { Ok(Profile::parse(&f.await?)) }
}
pub fn follow_list(b: &Bridge, id: &str, followers: bool) -> impl Future<Output = R<Vec<Card>>> + use<> {
    cards(b.call("followList", json!({"id": id, "which": if followers { "followers" } else { "following" }})))
}
pub fn follow_user(b: &Bridge, uri: &str, on: bool) -> impl Future<Output = R<Value>> + use<> { act(b, "followUser", json!({"uri": uri, "on": on})) }
pub fn edit_profile(b: &Bridge, name: Option<&str>) -> impl Future<Output = R<Value>> + use<> { act(b, "editProfile", name.map_or(json!({}), |n| json!({"name": n}))) }

pub fn lyrics(b: &Bridge, uri: &str, image: &str) -> impl Future<Output = R<Lyrics>> + use<> {
    let f = b.call("lyrics", json!({"uri": uri, "image": image}));
    async move { Ok(Lyrics::parse(&f.await?)) }
}

pub fn about(b: &Bridge, uri: &str) -> impl Future<Output = R<About>> + use<> {
    let f = b.call("about", json!({"uri": uri}));
    async move { Ok(About::parse(&f.await?)) }
}
/// 次に再生する曲（無ければ None）
pub fn next_up(b: &Bridge) -> impl Future<Output = R<Option<Track>>> + use<> {
    let f = b.call("nextUp", json!({}));
    async move { let v = f.await?; Ok(Track::parse_list(&Value::Array(vec![v])).into_iter().next()) }
}

pub fn queue_list(b: &Bridge) -> impl Future<Output = R<Queue>> + use<> {
    let f = b.call("queueList", json!({}));
    async move { Ok(Queue::parse(&f.await?)) }
}
fn item(i: &QItem) -> Value { json!({"uri": i.uri, "uid": i.uid}) }
pub fn skip_to(b: &Bridge, i: &QItem) -> impl Future<Output = R<Value>> + use<> { act(b, "skipTo", item(i)) }
pub fn unqueue(b: &Bridge, i: &QItem) -> impl Future<Output = R<Value>> + use<> { act(b, "unqueue", item(i)) }
/// item を target の後ろ（after）か前へ
pub fn reorder(b: &Bridge, i: &QItem, target: &QItem, after: bool) -> impl Future<Output = R<Value>> + use<> {
    act(b, "reorder", json!({"item": item(i), "target": item(target), "after": after}))
}

pub fn track_info(b: &Bridge, uri: &str) -> impl Future<Output = R<TrackInfo>> + use<> {
    let f = b.call("trackInfo", json!({"uri": uri}));
    async move { Ok(TrackInfo::parse(&f.await?)) }
}
pub fn in_library(b: &Bridge, uri: &str) -> impl Future<Output = R<bool>> + use<> {
    let f = b.call("inLibrary", json!({"uri": uri}));
    async move { Ok(f.await? == Value::Bool(true)) }
}
pub fn add_to_queue(b: &Bridge, uri: &str) -> impl Future<Output = R<Value>> + use<> { act(b, "queue", json!({"uri": uri})) }
/// 作ったプレイリストの uri（返らなければ空）
pub fn create_playlist(b: &Bridge, name: &str) -> impl Future<Output = R<String>> + use<> {
    let f = b.call("createPlaylist", json!({"name": name}));
    async move { Ok(f.await?.as_str().unwrap_or_default().to_string()) }
}
pub fn create_folder(b: &Bridge, name: &str) -> impl Future<Output = R<Value>> + use<> { act(b, "createFolder", json!({"name": name})) }

pub fn devices(b: &Bridge) -> impl Future<Output = R<Devices>> + use<> {
    let f = b.call("devices", json!({}));
    async move { Ok(Devices::parse(&f.await?)) }
}
/// 再生をそのデバイスへ移す。移せたら true
pub fn transfer(b: &Bridge, id: &str) -> impl Future<Output = R<bool>> + use<> {
    let f = b.call("transfer", json!({"id": id}));
    async move { Ok(f.await? == Value::Bool(true)) }
}
