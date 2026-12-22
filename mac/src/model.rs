// 画面で使うデータの形。欄の名前は bridge.js の返事と同じ。欠けた欄・null・型違いは空の値にする（Android の optString と同じ）
use crate::i18n::{songs, tr};
use serde_json::{Value, json};

fn s(v: &Value, k: &str) -> String { v[k].as_str().unwrap_or_default().to_string() }
fn b(v: &Value, k: &str) -> bool { v[k].as_bool().unwrap_or(false) }
fn list<T>(v: &Value, f: impl Fn(&Value) -> Option<T>) -> Vec<T> {
    v.as_array().map(|a| a.iter().filter_map(f).collect()).unwrap_or_default()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card { pub uri: String, pub title: String, pub subtitle: String, pub image: String, pub round: bool, pub kind: String, pub pinned: bool, pub color: String }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shelf { pub title: String, pub items: Vec<Card>, pub feed: bool }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track { pub uri: String, pub title: String, pub artist: String, pub image: String, pub dur: u64 }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chip { pub id: String, pub label: String, pub sub: Vec<Chip> }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HomeFeed { pub greeting: String, pub shortcuts: Vec<Card>, pub shelves: Vec<Shelf>, pub chips: Vec<Chip>, pub shows: Vec<Card>, pub empty_podcasts: bool }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub kind: String, pub uri: String, pub title: String, pub subtitle: String, pub image: String,
    pub round: bool, pub header: bool, pub description: String, pub artist: String, pub artist_uri: String,
    pub saved: bool, pub tracks: Vec<Track>, pub shelves: Vec<Shelf>, pub date: String,
}

/// 最近再生したもの（at は再生した時刻 ms）
#[derive(Debug, Clone, PartialEq)]
pub struct Recent { pub uri: String, pub at: i64, pub title: String, pub artist: String, pub image: String, pub round: bool }

impl Recent {
    pub fn parse_list(v: &Value) -> Vec<Recent> {
        list(v, |r| {
            let uri = s(r, "uri");
            (!uri.is_empty()).then(|| Recent { uri, at: r["at"].as_i64().unwrap_or(0), title: s(r, "title"), artist: s(r, "artist"), image: s(r, "image"), round: r["round"].as_bool().unwrap_or(false) })
        })
    }
}

/// プロフィール（自分かほかの人）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Profile { pub id: String, pub mine: bool, pub following: bool, pub name: String, pub image: String, pub followers: u32, pub following_count: u32, pub playlists: Vec<Card>, pub artists: Vec<Card> }

impl Profile {
    pub fn parse(v: &Value) -> Profile {
        let n = |k: &str| v[k].as_u64().unwrap_or(0) as u32;
        Profile { id: s(v, "id"), mine: v["mine"].as_bool().unwrap_or(false), following: v["following"].as_bool().unwrap_or(false), name: s(v, "name"), image: s(v, "image"),
            followers: n("followers"), following_count: n("followingCount"), playlists: Card::parse_list(&v["playlists"]), artists: Card::parse_list(&v["artists"]) }
    }
}

/// spotify:user:<id> の id
pub fn profile_id(uri: &str) -> &str { uri.strip_prefix("spotify:user:").unwrap_or(uri) }

/// 全画面プレーヤーの「アーティストについて」
#[derive(Debug, Clone, PartialEq, Default)]
pub struct About { pub uri: String, pub name: String, pub image: String, pub listeners: u64, pub saved: bool, pub bio: String }

impl About {
    pub fn parse(v: &Value) -> About {
        About { uri: s(v, "uri"), name: s(v, "name"), image: s(v, "image"), listeners: v["listeners"].as_u64().unwrap_or(0), saved: v["saved"].as_bool().unwrap_or(false), bio: s(v, "bio") }
    }
}

/// 「9,999人の月間リスナー」「1.2万人の月間リスナー」「12,345 monthly listeners」
pub fn listeners_label(n: u64) -> String {
    let comma = |n: u64| { let d = n.to_string(); d.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap_or_default()).collect::<Vec<_>>().join(",") };
    if !crate::i18n::is_ja() { return format!("{} monthly listeners", comma(n)); }
    if n >= 10_000 { format!("{:.1}万人の月間リスナー", n as f64 / 10_000.) } else { format!("{}人の月間リスナー", comma(n)) }
}

/// Spotify Connect のデバイス
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Device { pub id: String, pub name: String, pub kind: String }

/// 「⋮」の曲メニューで裏で調べる、曲のアルバム・アーティスト・お気に入りかどうか
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrackInfo { pub album: String, pub album_name: String, pub artist: String, pub artist_name: String, pub liked: bool }

impl TrackInfo {
    pub fn parse(v: &Value) -> TrackInfo {
        TrackInfo { album: s(v, "album"), album_name: s(v, "albumName"), artist: s(v, "artist"), artist_name: s(v, "artistName"), liked: b(v, "liked") }
    }
}

/// spotify:<種類>:<id> を open.spotify.com の URL に。共有できない形（ユーザーなど）は None
pub fn share_url(uri: &str) -> Option<String> {
    let mut p = uri.split(':');
    let (Some("spotify"), Some(kind), Some(id), None) = (p.next(), p.next(), p.next(), p.next()) else { return None };
    (matches!(kind, "track" | "album" | "artist" | "playlist" | "show" | "episode") && !id.is_empty()).then(|| format!("https://open.spotify.com/{kind}/{id}"))
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Devices { pub self_id: String, pub active: String, pub list: Vec<Device> }

impl Devices {
    pub fn parse(v: &Value) -> Devices {
        let list = list(&v["list"], |d| { let id = s(d, "id"); (!id.is_empty()).then(|| Device { id, name: s(d, "name"), kind: s(d, "type") }) });
        Devices { self_id: s(v, "self"), active: s(v, "active"), list }
    }
}

/// デバイスの種類のアイコン（Android の DevIcons.of と同じ振り分け）
pub fn device_icon(kind: &str) -> &'static str {
    let has = |w: &[&str]| w.iter().any(|x| kind.contains(x));
    if has(&["smartphone", "tablet"]) { "dev/phone" }
    else if has(&["speaker", "avr", "audio", "stb"]) { "dev/speaker" }
    else if has(&["tv", "cast", "game"]) { "dev/tv" }
    else { "dev/computer" }
}

/// ログイン中のユーザー
#[derive(Debug, Clone, PartialEq, Default)]
pub struct User { pub name: String, pub image: String }

impl User {
    /// 橋の user の結果（null なら None）
    pub fn parse(v: &Value) -> Option<User> { v.is_object().then(|| User { name: s(v, "name"), image: s(v, "image") }) }
    pub fn to_json(&self) -> String { serde_json::json!({"name": self.name, "image": self.image}).to_string() }
}

/// 画像が無いときにアバターに出す 1 文字
pub fn avatar_initial(name: &str) -> String { name.chars().next().map(String::from).unwrap_or_default() }

impl Card {
    pub fn parse(v: &Value) -> Option<Card> {
        v.is_object().then(|| Card { uri: s(v, "uri"), title: s(v, "title"), subtitle: s(v, "subtitle"), image: s(v, "image"), round: b(v, "round"), kind: s(v, "kind"), pinned: b(v, "pinned"), color: s(v, "color") })
    }
    pub fn parse_list(v: &Value) -> Vec<Card> { list(v, Card::parse) }
    pub fn to_json(&self) -> Value {
        json!({"uri": self.uri, "title": self.title, "subtitle": self.subtitle, "image": self.image, "round": self.round, "kind": self.kind, "pinned": self.pinned, "color": self.color})
    }
}

impl Shelf {
    fn parse(v: &Value) -> Option<Shelf> {
        v.is_object().then(|| Shelf { title: s(v, "title"), items: Card::parse_list(&v["items"]), feed: b(v, "feed") })
    }
    fn to_json(&self) -> Value { json!({"title": self.title, "items": self.items.iter().map(Card::to_json).collect::<Vec<_>>(), "feed": self.feed}) }
}

impl Track {
    pub fn parse_list(v: &Value) -> Vec<Track> {
        list(v, |t| t.is_object().then(|| Track { uri: s(t, "uri"), title: s(t, "title"), artist: s(t, "artist"), image: s(t, "image"), dur: t["dur"].as_f64().unwrap_or(0.0).max(0.0) as u64 }))
    }
}

impl Chip {
    fn parse(v: &Value) -> Option<Chip> {
        v.is_object().then(|| Chip { id: s(v, "id"), label: s(v, "label"), sub: list(&v["sub"], Chip::parse) })
    }
    fn to_json(&self) -> Value { json!({"id": self.id, "label": self.label, "sub": self.sub.iter().map(Chip::to_json).collect::<Vec<_>>()}) }
}

impl HomeFeed {
    pub fn parse(v: &Value) -> HomeFeed {
        HomeFeed {
            greeting: s(v, "greeting"), shortcuts: Card::parse_list(&v["shortcuts"]), shelves: list(&v["sections"], Shelf::parse),
            chips: list(&v["chips"], Chip::parse), shows: Card::parse_list(&v["shows"]), empty_podcasts: b(v, "emptyPodcasts"),
        }
    }
    pub fn to_json(&self) -> Value {
        json!({
            "greeting": self.greeting, "shortcuts": self.shortcuts.iter().map(Card::to_json).collect::<Vec<_>>(),
            "sections": self.shelves.iter().map(Shelf::to_json).collect::<Vec<_>>(), "chips": self.chips.iter().map(Chip::to_json).collect::<Vec<_>>(),
            "shows": self.shows.iter().map(Card::to_json).collect::<Vec<_>>(), "emptyPodcasts": self.empty_podcasts,
        })
    }
}

impl Page {
    pub fn parse(v: &Value) -> Page {
        Page {
            kind: s(v, "kind"), uri: s(v, "uri"), title: s(v, "title"), subtitle: s(v, "subtitle"), image: s(v, "image"),
            round: b(v, "round"), header: b(v, "header"), description: s(v, "description"), artist: s(v, "artist"), artist_uri: s(v, "artistUri"),
            saved: b(v, "saved"), tracks: Track::parse_list(&v["tracks"]), shelves: list(&v["shelves"], Shelf::parse), date: s(v, "date"),
        }
    }

    /// お気に入りの曲（liked の配列）を、ページの形にする
    pub fn liked(uri: &str, v: &Value) -> Page {
        let tracks = Track::parse_list(v);
        Page { kind: "playlist".into(), uri: uri.into(), title: tr("お気に入りの曲", "Liked Songs").into(), subtitle: songs(tracks.len()), saved: true, tracks, ..Page::default() }
    }
}

/// 開いたページを 40 件まで覚えておき、もう一度開いたときにすぐ出す（使ったものほど残る）
#[derive(Default)]
pub struct PageCache { pages: Vec<Page> }

impl PageCache {
    pub const MAX: usize = 40;
    pub fn get(&mut self, uri: &str) -> Option<Page> {
        let i = self.pages.iter().position(|p| p.uri == uri)?;
        let p = self.pages.remove(i);
        self.pages.push(p.clone());
        Some(p)
    }
    /// 順番を変えずに見る（描くたびに呼ぶので）
    pub fn peek(&self, uri: &str) -> Option<&Page> { self.pages.iter().find(|p| p.uri == uri) }
    pub fn update(&mut self, uri: &str, f: impl FnOnce(&mut Page)) { if let Some(p) = self.pages.iter_mut().find(|p| p.uri == uri) { f(p); } }
    /// 開いた uri で覚える（返事の uri は欠けたり形が違ったりする）
    pub fn put_as(&mut self, uri: &str, mut p: Page) { p.uri = uri.to_string(); self.put(p); }
    pub fn put(&mut self, p: Page) {
        self.pages.retain(|x| x.uri != p.uri);
        self.pages.push(p);
        if self.pages.len() > Self::MAX { self.pages.remove(0); }
    }
}

/// カードを押したときに何をするか
#[derive(Debug, PartialEq)]
pub enum Route { Profile(String), Folder(String), Page(String), Play(String) }

pub fn route(uri: &str) -> Route {
    let kind = uri.split(':').nth(1).unwrap_or_default();
    // spotify:user:<id> だけがプロフィール。spotify:user:<id>:playlist:… や :folder: や :collection はページ
    if kind == "user" && uri.split(':').count() == 3 { return Route::Profile(uri.into()); }
    if uri.contains(":folder:") { return Route::Folder(uri.into()); }
    if matches!(kind, "album" | "playlist" | "artist" | "collection" | "user" | "page" | "genre") || uri.contains(":collection") {
        Route::Page(uri.into())
    } else {
        Route::Play(uri.into())
    }
}

/// ページを読む bridge.js のメソッドと引数
pub fn page_method(uri: &str) -> (&'static str, Value) {
    if uri.contains(":collection") { return ("liked", json!({})); }
    let method = match uri.split(':').nth(1) { Some("album") => "album", Some("artist") => "artist", Some("page" | "genre") => "genre", _ => "playlist" };
    (method, json!({"uri": uri}))
}

/// ページの「再生」で鳴らすもの（URI と、始める曲）。曲の無いアーティストとお気に入りは None
pub fn play_target(p: &Page) -> Option<(String, Option<String>)> {
    let first = p.tracks.first().map(|t| t.uri.clone());
    if p.kind == "artist" { first.map(|t| (t, None)) }
    else if p.uri.contains(":collection") { first.map(|t| (p.uri.clone(), Some(t))) }
    else { Some((p.uri.clone(), None)) }
}

/// 曲の並びの下の「N曲、M分」
pub fn songs_footer(p: &Page) -> String {
    let (n, mins) = (p.tracks.len(), p.tracks.iter().map(|t| t.dur).sum::<u64>() / 60_000);
    match (crate::i18n::is_ja(), mins > 0) {
        (true, true) => format!("{n}曲、{mins}分"),
        (false, true) => format!("{n} songs, {mins} minutes"),
        (true, false) => format!("{n}曲"),
        (false, false) => format!("{n} songs"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_target_cases() {
        let t = |u: &str| Track { uri: u.into(), dur: 210_000, ..Default::default() };
        let p = |kind: &str, uri: &str, tracks: Vec<Track>| Page { kind: kind.into(), uri: uri.into(), tracks, ..Default::default() };
        assert_eq!(play_target(&p("artist", "ar", vec![t("a"), t("b")])), Some(("a".into(), None)));
        assert_eq!(play_target(&p("artist", "ar", vec![])), None);
        assert_eq!(play_target(&p("playlist", "spotify:collection:tracks", vec![t("a")])), Some(("spotify:collection:tracks".into(), Some("a".into()))));
        assert_eq!(play_target(&p("playlist", "spotify:collection:tracks", vec![])), None);
        assert_eq!(play_target(&p("album", "al", vec![])), Some(("al".into(), None)));
    }

    #[test]
    fn songs_footer_cases() {
        let t = |dur| Track { dur, ..Default::default() };
        let long = Page { tracks: vec![t(210_000), t(230_000)], ..Default::default() };
        let short = Page { tracks: vec![t(20_000), t(20_000)], ..Default::default() };
        crate::i18n::set_lang_for_test(true);
        assert_eq!((songs_footer(&long), songs_footer(&short)), ("2曲、7分".to_string(), "2曲".to_string()));
        crate::i18n::set_lang_for_test(false);
        assert_eq!((songs_footer(&long), songs_footer(&short)), ("2 songs, 7 minutes".to_string(), "2 songs".to_string()));
    }

    #[test]
    fn recent_tolerates_missing() {
        let v = serde_json::json!([{"uri":"spotify:album:a","at":5,"title":"t"}, {"title":"no uri"}, 3]);
        assert_eq!(Recent::parse_list(&v), vec![Recent { uri: "spotify:album:a".into(), at: 5, title: "t".into(), artist: "".into(), image: "".into(), round: false }]);
        assert!(Recent::parse_list(&Value::Null).is_empty());
    }

    #[test]
    fn profile_tolerates_missing() {
        let p = Profile::parse(&serde_json::json!({"id":"abc","mine":true,"name":"n","followers":3,"playlists":[{"uri":"spotify:playlist:x","title":"t"}]}));
        assert_eq!((p.id.as_str(), p.mine, p.following, p.name.as_str(), p.followers, p.following_count), ("abc", true, false, "n", 3, 0));
        assert_eq!(p.playlists.len(), 1);
        assert!(p.artists.is_empty());
        assert_eq!(Profile::parse(&Value::Null), Profile::default());
    }

    #[test]
    fn profile_id_from_route() {
        assert_eq!(profile_id("spotify:user:abc"), "abc");
        assert_eq!(profile_id("abc"), "abc");
    }

    #[test]
    fn listeners_label_cases() {
        crate::i18n::set_lang_for_test(true);
        assert_eq!(listeners_label(9999), "9,999人の月間リスナー");
        assert_eq!(listeners_label(12345), "1.2万人の月間リスナー");
        crate::i18n::set_lang_for_test(false);
        assert_eq!(listeners_label(12345), "12,345 monthly listeners");
        assert_eq!(listeners_label(1_234_567), "1,234,567 monthly listeners");
    }

    #[test]
    fn device_icon_cases() {
        assert_eq!(device_icon("smartphone"), "dev/phone");
        assert_eq!(device_icon("tablet"), "dev/phone");
        assert_eq!(device_icon("speaker"), "dev/speaker");
        assert_eq!(device_icon("tv"), "dev/tv");
        assert_eq!(device_icon("game_console"), "dev/tv");
        assert_eq!(device_icon(""), "dev/computer");
    }

    #[test]
    fn devices_tolerates_missing() {
        let d = Devices::parse(&serde_json::json!({"self": "me", "list": [{"id": "a", "name": "Pixel", "type": "smartphone"}, {"name": "no id"}, 1]}));
        assert_eq!(d, Devices { self_id: "me".into(), active: "".into(), list: vec![Device { id: "a".into(), name: "Pixel".into(), kind: "smartphone".into() }] });
        assert_eq!(Devices::parse(&Value::Null), Devices::default());
    }

    #[test]
    fn user_parses() {
        assert_eq!(User::parse(&serde_json::json!({"name":"a","image":""})), Some(User { name: "a".into(), image: "".into() }));
        assert_eq!(User::parse(&Value::Null), None);
    }

    #[test]
    fn avatar_initial_takes_one_char() {
        assert_eq!(avatar_initial(""), "");
        assert_eq!(avatar_initial("にんじん"), "に");
        assert_eq!(avatar_initial("ninjin"), "n");
    }
    use serde_json::json;

    #[test]
    fn card_tolerates_nulls() {
        let c = Card::parse(&json!({"uri": "spotify:album:a", "title": null, "round": "x"})).unwrap();
        assert_eq!(c.uri, "spotify:album:a");
        assert_eq!(c.title, "");
        assert!(!c.round);
        assert_eq!(Card::parse_list(&json!([1, {"uri": "u"}, null])).len(), 1);
        assert!(Card::parse_list(&json!("x")).is_empty());
    }

    #[test]
    fn home_maps_sections() {
        let h = HomeFeed::parse(&json!({"sections": [{"title": "t", "items": [{"uri": "spotify:album:1"}], "feed": true}], "emptyPodcasts": true, "chips": [{"id": "music", "label": "音楽", "sub": [{"id": "s", "label": "x"}]}]}));
        assert_eq!(h.shelves[0].items[0].uri, "spotify:album:1");
        assert!(h.shelves[0].feed);
        assert!(h.empty_podcasts);
        assert_eq!(h.chips[0].sub[0].id, "s");
    }

    #[test]
    fn page_tolerates_missing() {
        assert_eq!(Page::parse(&json!({})), Page::default());
        let p = Page::parse(&json!({"tracks": [{"uri": "spotify:track:1", "dur": 1234.0}, {"dur": -5}], "artistUri": "spotify:artist:a"}));
        assert_eq!(p.tracks[0].dur, 1234);
        assert_eq!(p.tracks[1].dur, 0);
        assert_eq!(p.artist_uri, "spotify:artist:a");
    }

    #[test]
    fn route_cases() {
        assert_eq!(route("spotify:user:abc"), Route::Profile("spotify:user:abc".into()));
        for u in ["spotify:user:abc:playlist:x", "spotify:album:1", "spotify:playlist:1", "spotify:artist:1", "spotify:page:1", "spotify:genre:1", "spotify:user:u:collection"] {
            assert_eq!(route(u), Route::Page(u.into()), "{u}");
        }
        for u in ["spotify:track:1", "spotify:show:1", "spotify:episode:1"] {
            assert_eq!(route(u), Route::Play(u.into()), "{u}");
        }
    }

    #[test]
    fn route_folder_is_not_profile() {
        assert_eq!(route("spotify:user:u:folder:f"), Route::Folder("spotify:user:u:folder:f".into()));
    }

    #[test]
    fn page_stored_under_requested_uri() {
        let mut c = PageCache::default();
        c.put_as("spotify:user:x:playlist:p", Page { uri: "spotify:playlist:p".into(), title: "t".into(), ..Default::default() });
        assert_eq!(c.peek("spotify:user:x:playlist:p").map(|p| p.title.as_str()), Some("t"));
        c.put_as("spotify:album:a", Page::default());
        assert!(c.peek("spotify:album:a").is_some(), "返事に uri が無くても、開いた uri で引ける");
    }

    #[test]
    fn page_method_by_uri() {
        assert_eq!(page_method("spotify:user:u:collection"), ("liked", json!({})));
        assert_eq!(page_method("spotify:collection:tracks"), ("liked", json!({})));
        assert_eq!(page_method("spotify:album:1"), ("album", json!({"uri": "spotify:album:1"})));
        assert_eq!(page_method("spotify:artist:1").0, "artist");
        assert_eq!(page_method("spotify:page:1").0, "genre");
        assert_eq!(page_method("spotify:genre:1").0, "genre");
        assert_eq!(page_method("spotify:playlist:1").0, "playlist");
        assert_eq!(page_method("spotify:user:u:playlist:1").0, "playlist");
    }

    #[test]
    fn cache_roundtrip() {
        let h = HomeFeed::parse(&json!({"greeting": "g", "shortcuts": [{"uri": "a", "round": true}], "sections": [{"title": "t", "items": [{"uri": "b", "color": "#fff"}], "feed": true}], "chips": [{"id": "c", "label": "l", "sub": [{"id": "d", "label": "m"}]}], "shows": [{"uri": "e"}], "emptyPodcasts": true}));
        assert_eq!(HomeFeed::parse(&h.to_json()), h);
    }

    #[test]
    fn page_cache_evicts_oldest() {
        let mut c = PageCache::default();
        let page = |i: usize| Page { uri: format!("u{i}"), ..Page::default() };
        for i in 0..40 { c.put(page(i)); }
        assert!(c.get("u0").is_some());
        c.put(page(40));
        assert!(c.get("u0").is_some(), "使ったものは残る");
        assert!(c.get("u1").is_none(), "いちばん古いものが消える");
        c.put(Page { title: "new".into(), ..page(5) });
        assert_eq!(c.get("u5").unwrap().title, "new");
    }

    #[test]
    fn liked_page_shape() {
        crate::i18n::set_lang_for_test(true);
        let p = Page::liked("spotify:collection:tracks", &json!([{"uri": "spotify:track:1"}, {"uri": "spotify:track:2"}]));
        assert_eq!(p.title, "お気に入りの曲");
        assert_eq!(p.subtitle, "2曲");
        assert!(p.saved);
        assert_eq!(p.kind, "playlist");
        assert_eq!(p.tracks.len(), 2);
    }

    #[test]
    fn share_url_cases() {
        assert_eq!(share_url("spotify:track:abc").as_deref(), Some("https://open.spotify.com/track/abc"));
        assert_eq!(share_url("spotify:album:A1").as_deref(), Some("https://open.spotify.com/album/A1"));
        assert_eq!(share_url("spotify:artist:x9").as_deref(), Some("https://open.spotify.com/artist/x9"));
        assert_eq!(share_url("spotify:playlist:p").as_deref(), Some("https://open.spotify.com/playlist/p"));
        assert_eq!(share_url("spotify:user:x"), None);
        assert_eq!(share_url(""), None);
    }

    #[test]
    fn track_info_tolerates_missing() {
        assert_eq!(TrackInfo::parse(&json!({})), TrackInfo::default());
        let t = TrackInfo::parse(&json!({"album": "spotify:album:1", "albumName": "A", "artist": "", "liked": true}));
        assert_eq!((t.album.as_str(), t.album_name.as_str(), t.artist.as_str(), t.liked), ("spotify:album:1", "A", "", true));
        assert_eq!(TrackInfo::parse(&json!(null)), TrackInfo::default());
    }
}
