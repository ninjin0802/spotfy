// アイコン。Android の Theme.kt（ClassicIcons・GlassIcons）のパスを、ビルドのときに SVG にしたもの（build.rs）
use gpui::{AssetSource, Result, SharedString, Svg, svg};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// gpui の svg() が読む口。"icons/<名前>.svg"（Glass は "icons/glass/<名前>.svg"）
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let name = path.strip_prefix("icons/").and_then(|p| p.strip_suffix(".svg"));
        Ok(name.and_then(|n| ICONS.iter().find(|(k, _)| *k == n)).map(|(_, v)| Cow::Borrowed(v.as_bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS.iter().map(|(k, _)| format!("icons/{k}.svg")).filter(|p| p.starts_with(path)).map(Into::into).collect())
    }
}

/// 名前のアイコン。色は呼ぶ側が text_color で付ける
pub fn icon(name: &'static str) -> Svg {
    svg().path(format!("icons/{name}.svg"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(name: &str) -> String {
        String::from_utf8(Assets.load(&format!("icons/{name}.svg")).unwrap().expect(name).into_owned()).unwrap()
    }

    #[test]
    fn classic_icons_all_present() {
        for n in ["home", "search", "browse", "library", "play", "pause", "next", "prev", "down", "more", "shuffle", "repeat", "add", "check", "device", "share", "queue", "back", "close", "gear"] {
            assert!(get(n).contains("viewBox=\"0 0 24 24\""), "{n}");
        }
    }

    #[test]
    fn line_icon_is_stroked() {
        let s = get("shuffle");
        assert!(s.contains("stroke-width=\"1.8\""));
        assert!(s.contains("stroke-linecap=\"round\""));
        assert!(s.contains("fill=\"none\""));
        assert!(get("down").contains("stroke-width=\"2\""));
    }

    #[test]
    fn fill_icon_is_filled() {
        assert!(get("play").contains("fill=\"white\""));
    }

    #[test]
    fn screen_icon_sets_present() {
        for n in ["lib/sort", "menu/share", "dev/speaker", "q/timer", "drawer/history", "feed/mute"] {
            assert!(get(n).contains("<path"), "{n}");
        }
    }

    #[test]
    fn glass_icons_present() {
        assert!(get("glass/lyrics").contains("<path"));
        assert!(Assets.load("icons/nothing.svg").unwrap().is_none());
    }
}
