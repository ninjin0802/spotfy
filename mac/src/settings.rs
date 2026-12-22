// 設定の値の読み方（Android の SettingsScreen と同じ決まり）

/// クロスフェードの秒。数でなければ 0（切）、12 より大きければ 12
pub fn crossfade_value(s: &str) -> u8 { s.trim().parse::<u8>().map(|n| n.min(12)).unwrap_or(0) }

/// 音量（0〜1）。数でなければ 1
pub fn volume_value(s: &str) -> f32 { s.trim().parse::<f32>().ok().filter(|v| !v.is_nan()).map_or(1.0, |v| v.clamp(0.0, 1.0)) }

/// キーで上げ下げした音量（1 回で 1 割）
pub fn volume_step(v: f32, up: bool) -> f32 { ((v + if up { 0.1 } else { -0.1 }) * 100.0).round().clamp(0.0, 100.0) / 100.0 }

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

    #[test]
    fn volume_step_cases() {
        assert_eq!(volume_step(0.5, true), 0.6);
        assert_eq!(volume_step(0.5, false), 0.4);
        assert_eq!(volume_step(0.95, true), 1.0);
        assert_eq!(volume_step(0.04, false), 0.0);
    }

    #[test]
    fn volume_value_cases() {
        assert_eq!(volume_value("0.35"), 0.35);
        assert_eq!(volume_value("0"), 0.0);
        for bad in ["", "x", "NaN"] { assert_eq!(volume_value(bad), 1.0, "{bad}"); }
        assert_eq!(volume_value("7"), 1.0);
        assert_eq!(volume_value("-1"), 0.0);
    }
}
