// ライブラリの絞り込みと並べ替え（Android の LibraryScreen と同じ決まり）
use crate::i18n::tr;
use crate::model::Card;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort { #[default] Recent, Alpha, Creator }

impl Sort {
    pub fn next(self) -> Sort { match self { Sort::Recent => Sort::Alpha, Sort::Alpha => Sort::Creator, Sort::Creator => Sort::Recent } }
}

/// ライブラリ画面の状態
#[derive(Debug, Default)]
pub struct LibraryUi { pub filter: Option<&'static str>, pub sort: Sort, pub grid: bool, pub query: Option<String> }

/// 先頭に「お気に入りの曲」を置き、橋が返す collection は除く
pub fn with_liked(items: &[Card]) -> Vec<Card> {
    let liked = Card { uri: "spotify:collection:tracks".into(), title: tr("お気に入りの曲", "Liked Songs").into(), subtitle: tr("プレイリスト", "Playlist").into(), kind: "liked".into(), pinned: true, ..Default::default() };
    std::iter::once(liked).chain(items.iter().filter(|c| !c.uri.contains(":collection") && c.kind != "liked-songs").cloned()).collect()
}

/// どの並びでもピン留めが先。filter は kind（お気に入りの曲は playlist、保存したエピソードは playlist と show にも入る）
pub fn view(items: &[Card], filter: Option<&str>, sort: Sort, query: &str) -> Vec<Card> {
    let q = query.trim().to_lowercase();
    let mut v: Vec<Card> = items.iter().filter(|c| match filter {
        None => true,
        Some(f) => c.kind == f || (f == "playlist" && matches!(c.kind.as_str(), "liked" | "your-episodes")) || (f == "show" && c.kind == "your-episodes"),
    }).filter(|c| q.is_empty() || c.title.to_lowercase().contains(&q) || c.subtitle.to_lowercase().contains(&q)).cloned().collect();
    let creator = |c: &Card| c.subtitle.split_once(" • ").map(|(_, b)| b.to_string()).unwrap_or_default();
    match sort {
        Sort::Recent => {}
        Sort::Alpha => v.sort_by_key(|c| c.title.to_lowercase()),
        Sort::Creator => v.sort_by_key(creator),
    }
    v.sort_by_key(|c| !c.pinned); // 安定な並べ替えなので、上の順は崩れない
    v
}

/// 「プレイリスト • 名前」の後ろだけ（区切りが無ければそのまま）
pub fn short_sub(c: &Card) -> String { c.subtitle.split_once(" • ").map_or(c.subtitle.as_str(), |(_, b)| b).to_string() }

#[cfg(test)]
mod tests {
    use super::*;

    fn card(uri: &str, title: &str, subtitle: &str, kind: &str, pinned: bool) -> Card {
        Card { uri: uri.into(), title: title.into(), subtitle: subtitle.into(), kind: kind.into(), pinned, ..Default::default() }
    }

    fn uris(v: &[Card]) -> Vec<&str> { v.iter().map(|c| c.uri.as_str()).collect() }

    fn sample() -> Vec<Card> {
        vec![
            card("b", "beta", "プレイリスト • Zed", "playlist", false),
            card("p", "pinned", "プレイリスト • Me", "playlist", true),
            card("a", "Alpha", "アルバム • Amy", "album", false),
            card("s", "show", "ポッドキャスト • Bob", "show", false),
        ]
    }

    #[test]
    fn short_sub_cases() {
        let s = |sub| short_sub(&card("x", "x", sub, "playlist", false));
        assert_eq!(s("プレイリスト • Zed"), "Zed");
        assert_eq!(s("Zed"), "Zed");
        assert_eq!(s(""), "");
    }

    #[test]
    fn pinned_first_any_sort() {
        for s in [Sort::Recent, Sort::Alpha, Sort::Creator] {
            assert_eq!(view(&sample(), None, s, "")[0].uri, "p", "{s:?}");
        }
        assert_eq!(uris(&view(&sample(), None, Sort::Recent, "")), ["p", "b", "a", "s"]);
        assert_eq!(uris(&view(&sample(), None, Sort::Alpha, "")), ["p", "a", "b", "s"]);
        assert_eq!(uris(&view(&sample(), None, Sort::Creator, "")), ["p", "a", "s", "b"]);
    }

    #[test]
    fn filter_by_kind() {
        assert_eq!(uris(&view(&sample(), Some("album"), Sort::Recent, "")), ["a"]);
        assert_eq!(uris(&view(&sample(), Some("playlist"), Sort::Recent, "")), ["p", "b"]);
        assert_eq!(uris(&view(&sample(), Some("show"), Sort::Recent, "")), ["s"]);
    }

    #[test]
    fn query_matches_subtitle() {
        assert_eq!(uris(&view(&sample(), None, Sort::Recent, "amy")), ["a"]);
        assert_eq!(uris(&view(&sample(), None, Sort::Recent, "BETA")), ["b"]);
        assert_eq!(uris(&view(&sample(), None, Sort::Recent, "  ")).len(), 4);
    }

    #[test]
    fn liked_on_top() {
        let mut items = sample();
        items.push(card("spotify:user:x:collection", "dup", "", "playlist", false));
        let v = with_liked(&items);
        assert_eq!(v[0].uri, "spotify:collection:tracks");
        assert!(v[0].pinned);
        assert_eq!(v.len(), 5);
    }

    #[test]
    fn sort_cycles() {
        assert_eq!(Sort::default(), Sort::Recent);
        assert_eq!(Sort::Recent.next().next().next(), Sort::Recent);
        assert_eq!(Sort::Recent.next(), Sort::Alpha);
        assert_eq!(Sort::Alpha.next(), Sort::Creator);
    }
}
