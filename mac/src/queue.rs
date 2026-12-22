// キュー（Android の Extras.kt の QueueSheet・DragList）
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct QItem { pub uri: String, pub uid: String, pub title: String, pub artist: String, pub image: String }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Queue { pub current: Option<QItem>, pub queued: Vec<QItem>, pub next: Vec<QItem>, pub context: String }

impl QItem {
    fn parse(v: &Value) -> Option<QItem> {
        let t = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let uri = t("uri");
        (!uri.is_empty()).then(|| QItem { uri, uid: t("uid"), title: t("title"), artist: t("artist"), image: t("image") })
    }
}

impl Queue {
    pub fn parse(v: &Value) -> Queue {
        let list = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(QItem::parse).collect()).unwrap_or_default();
        Queue { current: QItem::parse(&v["current"]), queued: list("queued"), next: list("next"), context: v["context"].as_str().unwrap_or_default().to_string() }
    }
}

/// つかんだ行を dy_px 動かしたときの行き先。半分の行を越えるごとに 1 つ動き、0〜len-1 に収める
pub fn drop_index(from: usize, dy_px: f32, row_h: f32, len: usize) -> usize {
    if len == 0 || row_h <= 0. { return 0; }
    (from as f32 + (dy_px / row_h).round()).clamp(0., (len - 1) as f32) as usize
}

/// 動かしたあとの並びから、橋の reorder の引数（動かした曲・目印の曲・目印の後ろか）。
/// 下へ動かしたら前の行の後ろ、上へなら次の行の前。動かなければ None
pub fn reorder_args(list_after_move: &[QItem], to: usize, from: usize) -> Option<(QItem, QItem, bool)> {
    let l = list_after_move;
    let moved = l.get(to)?.clone();
    if to > from { Some((moved, l.get(to - 1)?.clone(), true)) }
    else if to < from { Some((moved, l.get(to + 1)?.clone(), false)) }
    else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn q(n: &str) -> QItem { QItem { uri: format!("spotify:track:{n}"), uid: n.into(), ..Default::default() } }

    #[test]
    fn drop_index_clamps() {
        assert_eq!(drop_index(2, 20., 60., 5), 2, "半分未満は動かない");
        assert_eq!(drop_index(2, 31., 60., 5), 3);
        assert_eq!(drop_index(2, -31., 60., 5), 1);
        assert_eq!(drop_index(2, 91., 60., 5), 4);
        assert_eq!(drop_index(2, -500., 60., 5), 0, "上の端");
        assert_eq!(drop_index(2, 500., 60., 5), 4, "下の端");
    }

    #[test]
    fn reorder_args_cases() {
        // a b c d の b を d の位置へ → a c d b：b を d の後ろへ
        let down = [q("a"), q("c"), q("d"), q("b")];
        assert_eq!(reorder_args(&down, 3, 1), Some((q("b"), q("d"), true)));
        // a b c d の d を b の位置へ → a d b c：d を b の前へ
        let up = [q("a"), q("d"), q("b"), q("c")];
        assert_eq!(reorder_args(&up, 1, 3), Some((q("d"), q("b"), false)));
        assert_eq!(reorder_args(&up, 2, 2), None);
    }

    #[test]
    fn queue_tolerates_missing() {
        let v = Queue::parse(&json!({"current": {"uri": "spotify:track:a", "title": "t"}, "queued": [{"uri": "spotify:track:b"}, 3, {"title": "no uri"}]}));
        assert_eq!(v.current.map(|c| c.title), Some("t".into()));
        assert_eq!(v.queued.len(), 1);
        assert!(v.next.is_empty());
        assert_eq!(Queue::parse(&Value::Null), Queue::default());
    }
}
