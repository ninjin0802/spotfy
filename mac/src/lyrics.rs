// 歌詞（Android の Player.kt の lyricsLine・lyricsColor）
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lyrics { pub synced: bool, pub lines: Vec<(u64, String)>, pub bg: u32 }

impl Lyrics {
    pub fn parse(v: &Value) -> Lyrics {
        let lines = v["lines"].as_array().map(|a| a.iter().filter(|l| l.is_object())
            .map(|l| (l["t"].as_u64().unwrap_or(0), l["w"].as_str().unwrap_or_default().to_string())).collect()).unwrap_or_default();
        Lyrics { synced: v["synced"].as_bool().unwrap_or(false), lines, bg: v["bg"].as_i64().unwrap_or(0) as u32 }
    }
}

/// いま歌っている行。同期していなければ None、最初の行より前も None
pub fn lyrics_line(l: &Lyrics, pos_ms: u64) -> Option<usize> {
    if !l.synced { return None; }
    l.lines.iter().take_while(|(t, _)| *t <= pos_ms).count().checked_sub(1)
}

/// 歌詞の地の色。橋の bg が 0 ならジャケットの色
pub fn lyrics_bg(l: Option<&Lyrics>, tint: u32) -> u32 {
    match l { Some(l) if l.bg != 0 => l.bg & 0xFFFFFF, _ => tint }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn l(synced: bool) -> Lyrics { Lyrics { synced, lines: vec![(1000, "a".into()), (2000, "b".into()), (3000, "c".into())], bg: 0 } }

    #[test]
    fn lyrics_line_cases() {
        assert_eq!(lyrics_line(&l(false), 1500), None);
        assert_eq!(lyrics_line(&l(true), 0), None);
        assert_eq!(lyrics_line(&l(true), 1500), Some(0));
        assert_eq!(lyrics_line(&l(true), 2000), Some(1));
        assert_eq!(lyrics_line(&l(true), 99_000), Some(2));
    }

    #[test]
    fn lyrics_bg_uses_tint_when_zero() {
        assert_eq!(lyrics_bg(None, 0x123456), 0x123456);
        assert_eq!(lyrics_bg(Some(&l(true)), 0x123456), 0x123456);
        // 橋は ARGB を符号つきの int で渡す（-16777216 + 0x804020）
        let v = Lyrics::parse(&json!({"synced": true, "lines": [], "bg": -8372192}));
        assert_eq!(lyrics_bg(Some(&v), 0x123456), 0x804020);
    }

    #[test]
    fn lyrics_tolerates_missing() {
        let v = Lyrics::parse(&json!({"lines": [{"t": 5, "w": "x"}, {"w": "y"}, 3]}));
        assert_eq!(v, Lyrics { synced: false, lines: vec![(5, "x".into()), (0, "y".into())], bg: 0 });
        assert_eq!(Lyrics::parse(&Value::Null), Lyrics::default());
    }
}
