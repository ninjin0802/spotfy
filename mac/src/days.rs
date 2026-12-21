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
}
