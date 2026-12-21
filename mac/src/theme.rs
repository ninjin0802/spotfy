// 色。名前と値は Android の Theme.kt と同じ（段階 1 は Classic だけ）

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
}

/// 知らないアクセントの名前は緑にする
pub fn classic(accent: &str, amoled: bool) -> Colors {
    let accent = ACCENTS.iter().find(|(n, _)| *n == accent).unwrap_or(&ACCENTS[0]).1;
    Colors { bg: if amoled { 0x000000 } else { 0x121212 }, fg: 0xFFFFFF, sub: 0xB3B3B3, accent, on_accent: 0x000000, surface: 0x242424, surface2: 0x3A3A3A, card2: 0x2A2A2A }
}

#[cfg(test)]
mod tests {
    use super::*;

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
