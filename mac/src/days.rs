// 「最近」の日ごとの見出し
use crate::i18n::{is_ja, tr};
use time::{Date, OffsetDateTime, UtcOffset};

/// 「今日」「昨日」、それより前は日付（ja は YYYY/MM/DD、en は Mon D, YYYY）
pub fn day_label(at_ms: i64, today: Date, offset: UtcOffset) -> String {
    let Ok(t) = OffsetDateTime::from_unix_timestamp_nanos(at_ms as i128 * 1_000_000) else { return String::new() };
    let day = t.to_offset(offset).date();
    if day == today { return tr("今日", "Today").into(); }
    if today.previous_day() == Some(day) { return tr("昨日", "Yesterday").into(); }
    if is_ja() { format!("{}/{:02}/{:02}", day.year(), day.month() as u8, day.day()) }
    else { format!("{} {}, {}", &day.month().to_string()[..3], day.day(), day.year()) }
}

/// 出た日から今日まで（今日・N 日前・N週間前・Nか月前・N年前）。読めない日付は ""
pub fn ago(iso: &str, today: Date) -> String {
    let mut p = iso.get(..10).unwrap_or("").split('-').map(|x| x.parse::<i32>().ok());
    let (Some(Some(y)), Some(Some(m)), Some(Some(d))) = (p.next(), p.next(), p.next()) else { return String::new() };
    let Ok(day) = time::Month::try_from(m as u8).and_then(|m| Date::from_calendar_date(y, m, d as u8)) else { return String::new() };
    let n = (today - day).whole_days();
    let ja = is_ja();
    match n {
        ..=0 => tr("今日", "Today").into(),
        1..7 => if ja { format!("{n} 日前") } else { format!("{n}d ago") },
        7..30 => if ja { format!("{}週間前", n / 7) } else { format!("{}w ago", n / 7) },
        30..365 => if ja { format!("{}か月前", n / 30) } else { format!("{}mo ago", n / 30) },
        _ => if ja { format!("{}年前", n / 365) } else { format!("{}y ago", n / 365) },
    }
}

/// 「最近」の行の種類
pub fn kind_label(uri: &str) -> &'static str {
    if uri.contains(":collection") || uri.starts_with("spotify:playlist:") { tr("プレイリスト", "Playlist") }
    else if uri.starts_with("spotify:album:") { tr("アルバム", "Album") }
    else if uri.starts_with("spotify:artist:") { tr("アーティスト", "Artist") }
    else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, offset};

    #[test]
    fn day_label_today_yesterday_date() {
        crate::i18n::set_lang_for_test(true);
        let jst = offset!(+9);
        // 2026-12-22 10:00 JST
        let now = 1_797_901_200_000;
        let today = date!(2026 - 12 - 22);
        assert_eq!(day_label(now, today, jst), "今日");
        assert_eq!(day_label(now - 86_400_000, today, jst), "昨日");
        assert_eq!(day_label(now - 3 * 86_400_000, today, jst), "2026/12/19");
        // UTC ではまだ前の日でも、日本時間で今日なら今日
        assert_eq!(day_label(1_797_865_200_000, today, jst), "今日");
        crate::i18n::set_lang_for_test(false);
        assert_eq!(day_label(now - 3 * 86_400_000, today, jst), "Dec 19, 2026");
    }

    #[test]
    fn kind_label_cases() {
        crate::i18n::set_lang_for_test(true);
        assert_eq!(kind_label("spotify:playlist:x"), "プレイリスト");
        assert_eq!(kind_label("spotify:user:a:collection"), "プレイリスト");
        assert_eq!(kind_label("spotify:album:x"), "アルバム");
        assert_eq!(kind_label("spotify:artist:x"), "アーティスト");
        assert_eq!(kind_label("spotify:show:x"), "");
    }

    #[test]
    fn ago_cases() {
        crate::i18n::set_lang_for_test(true);
        let today = date!(2026 - 12 - 22);
        assert_eq!(ago("2026-12-22", today), "今日");
        assert_eq!(ago("2026-12-19T00:00:00Z", today), "3 日前");
        assert_eq!(ago("2026-12-12", today), "1週間前");
        assert_eq!(ago("2026-11-07", today), "1か月前");
        assert_eq!(ago("2025-11-17", today), "1年前");
        assert_eq!(ago("2026-12-30", today), "今日");
        assert_eq!(ago("nope", today), "");
        assert_eq!(ago("", today), "");
        crate::i18n::set_lang_for_test(false);
        assert_eq!(ago("2026-12-19", today), "3d ago");
    }
}
