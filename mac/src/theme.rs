// 色。名前と値は Android の Theme.kt と同じ
use gpui::{Rgba, rgb, rgba};

pub const ACCENTS: [(&str, u32); 9] = [
    ("green", 0x1ED760), ("blue", 0x509BF5), ("purple", 0xAF7AF6), ("pink", 0xF573A0), ("orange", 0xFF9E3D),
    ("red", 0xF15E6C), ("yellow", 0xFFC864), ("cyan", 0x4CC9E0), ("mint", 0x7FE7C4),
];

#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: u32,
    /// 文字とアイコン
    pub fg: u32,
    pub sub: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub surface: u32,
    pub surface2: u32,
    pub card2: u32,
    /// Glass（Apple Music の見た目）か。light は Glass で Mac がライトのとき
    pub glass: bool,
    pub light: bool,
}

impl Colors {
    /// マウスを乗せた行
    pub fn hover(&self) -> Rgba { rgba(self.fg << 8 | 0x0D) }
    /// 行のあいだの細い線
    pub fn hairline(&self) -> Rgba { rgba(self.fg << 8 | 0x1F) }
    /// 左の一覧とミニプレーヤーの地。Glass は中身の上に浮く板（gpui は窓の中をぼかせないので、下の文字が読めない濃さにする）
    pub fn panel(&self) -> Rgba {
        if !self.glass { rgb(self.bg) } else if self.light { rgba(0xFAFAFAF2) } else { rgba(0x242426F2) }
    }
    /// 流れる画面の下の余白。Glass は浮いたミニプレーヤーの分を空ける
    pub fn foot(&self) -> gpui::Pixels { gpui::px(if self.glass { 100. } else { 40. }) }
    /// 設定の画面の地と、その上のカード
    pub fn grouped(&self) -> (u32, u32) { if self.light { (0xF2F2F7, 0xFFFFFF) } else { (self.bg, self.surface) } }
}

/// 設定の theme と、Mac がライトかどうかから色を決める。知らない theme は Classic（いつも暗い）
pub fn choose(theme: &str, accent: &str, amoled: bool, light: bool) -> Colors {
    if theme == "glass" { glass(light) } else { classic(accent, amoled) }
}

pub fn glass(light: bool) -> Colors {
    let base = Colors { accent: 0xFA2D48, on_accent: 0xFFFFFF, glass: true, light, ..classic("", true) };
    if light { Colors { bg: 0xFFFFFF, fg: 0x000000, sub: 0x8A8A8E, surface: 0xF2F2F7, surface2: 0xE5E5EA, card2: 0xE5E5EA, ..base } }
    else { Colors { sub: 0x98989F, surface: 0x1C1C1E, surface2: 0x2C2C2E, card2: 0x2C2C2E, ..base } }
}

/// 知らないアクセントの名前は緑にする
pub fn classic(accent: &str, amoled: bool) -> Colors {
    let accent = ACCENTS.iter().find(|(n, _)| *n == accent).unwrap_or(&ACCENTS[0]).1;
    Colors { bg: if amoled { 0x000000 } else { 0x121212 }, fg: 0xFFFFFF, sub: 0xB3B3B3, accent, on_accent: 0x000000, surface: 0x242424, surface2: 0x3A3A3A, card2: 0x2A2A2A, glass: false, light: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_colors() {
        let d = choose("glass", "blue", true, false);
        assert_eq!((d.bg, d.fg, d.sub, d.surface, d.surface2, d.card2), (0x000000, 0xFFFFFF, 0x98989F, 0x1C1C1E, 0x2C2C2E, 0x2C2C2E));
        assert_eq!((d.accent, d.on_accent, d.glass, d.light), (0xFA2D48, 0xFFFFFF, true, false));
        let l = choose("glass", "blue", true, true);
        assert_eq!((l.bg, l.fg, l.sub, l.surface, l.surface2, l.card2), (0xFFFFFF, 0x000000, 0x8A8A8E, 0xF2F2F7, 0xE5E5EA, 0xE5E5EA));
        assert_eq!((l.accent, l.light), (0xFA2D48, true));
        // Classic と知らない名前は、Mac がライトでも暗いまま
        for t in ["classic", "nope"] {
            let c = choose(t, "blue", true, true);
            assert_eq!((c.bg, c.accent, c.glass, c.light), (0x000000, 0x509BF5, false, false), "{t}");
        }
    }

    #[test]
    fn classic_colors() {
        let c = classic("blue", false);
        assert_eq!((c.bg, c.fg, c.sub, c.accent), (0x121212, 0xFFFFFF, 0xB3B3B3, 0x509BF5));
        assert_eq!((c.on_accent, c.surface, c.surface2, c.card2), (0x000000, 0x242424, 0x3A3A3A, 0x2A2A2A));
        let d = classic("nope", true);
        assert_eq!((d.bg, d.accent), (0x000000, 0x1ED760));
        assert_eq!(classic("mint", false).accent, 0x7FE7C4);
    }
}
