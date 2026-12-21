// 設定の値の読み方（Android の SettingsScreen と同じ決まり）

/// クロスフェードの秒。数でなければ 0（切）、12 より大きければ 12
pub fn crossfade_value(s: &str) -> u8 { s.trim().parse::<u8>().map(|n| n.min(12)).unwrap_or(0) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossfade_value_cases() {
        assert_eq!(crossfade_value("5"), 5);
        assert_eq!(crossfade_value("x"), 0);
        assert_eq!(crossfade_value("99"), 12);
        assert_eq!(crossfade_value(""), 0);
        assert_eq!(crossfade_value("-3"), 0);
    }
}
