// アイコン。Lucide（lucide-static 1.88.0、ISC。mac/icons/LICENSE）の SVG を使う。両方のテーマで同じ
use gpui::{AssetSource, Result, SharedString, Svg, svg};
use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};

/// (アプリの中での名前, SVG, 塗りつぶすか)。Lucide は線だけなので、再生などの操作と「入っている」印は塗る
static ICONS: &[(&str, &str, bool)] = &[
    ("add", include_str!("../icons/plus.svg"), false),
    ("album", include_str!("../icons/disc-3.svg"), false),
    ("back", include_str!("../icons/chevron-left.svg"), false),
    ("browse", include_str!("../icons/layout-grid.svg"), false),
    ("check", include_str!("../icons/check.svg"), false),
    ("chevron", include_str!("../icons/chevron-right.svg"), false),
    ("close", include_str!("../icons/x.svg"), false),
    ("create/folder", include_str!("../icons/folder-plus.svg"), false),
    ("create/playlist", include_str!("../icons/list-music.svg"), false),
    ("dev/computer", include_str!("../icons/laptop.svg"), false),
    ("dev/phone", include_str!("../icons/smartphone.svg"), false),
    ("dev/speaker", include_str!("../icons/speaker.svg"), false),
    ("dev/tv", include_str!("../icons/tv.svg"), false),
    ("device", include_str!("../icons/monitor-speaker.svg"), false),
    ("down", include_str!("../icons/chevron-down.svg"), false),
    ("drawer/history", include_str!("../icons/history.svg"), false),
    ("drawer/news", include_str!("../icons/bell.svg"), false),
    ("feed/mute", include_str!("../icons/volume-x.svg"), false),
    ("gear", include_str!("../icons/settings.svg"), false),
    ("heart", include_str!("../icons/heart.svg"), false),
    ("heartFill", include_str!("../icons/heart.svg"), true),
    ("home", include_str!("../icons/house.svg"), false),
    ("lib/bookmark", include_str!("../icons/bookmark.svg"), true),
    ("lib/grid", include_str!("../icons/layout-grid.svg"), false),
    ("lib/list", include_str!("../icons/list.svg"), false),
    ("lib/pin", include_str!("../icons/pin.svg"), true),
    ("lib/sort", include_str!("../icons/arrow-up-down.svg"), false),
    ("library", include_str!("../icons/library.svg"), false),
    ("lyrics", include_str!("../icons/message-square-quote.svg"), false),
    ("menu/addLib", include_str!("../icons/circle-plus.svg"), false),
    ("menu/album", include_str!("../icons/disc-3.svg"), false),
    ("menu/artist", include_str!("../icons/user-round.svg"), false),
    ("menu/queue", include_str!("../icons/list-plus.svg"), false),
    ("menu/share", include_str!("../icons/share.svg"), false),
    ("mic", include_str!("../icons/mic-vocal.svg"), false),
    ("more", include_str!("../icons/ellipsis.svg"), false),
    ("next", include_str!("../icons/skip-forward.svg"), true),
    ("pause", include_str!("../icons/pause.svg"), true),
    ("play", include_str!("../icons/play.svg"), true),
    ("playlist", include_str!("../icons/list-music.svg"), false),
    ("podcast", include_str!("../icons/podcast.svg"), false),
    ("prev", include_str!("../icons/skip-back.svg"), true),
    ("q/handle", include_str!("../icons/grip-vertical.svg"), false),
    ("q/remove", include_str!("../icons/circle-minus.svg"), false),
    ("q/timer", include_str!("../icons/timer.svg"), false),
    ("queue", include_str!("../icons/list-music.svg"), false),
    ("repeat", include_str!("../icons/repeat.svg"), false),
    ("search", include_str!("../icons/search.svg"), false),
    ("share", include_str!("../icons/share.svg"), false),
    ("shuffle", include_str!("../icons/shuffle.svg"), false),
    ("speakerHigh", include_str!("../icons/volume-2.svg"), false),
    ("speakerLow", include_str!("../icons/volume.svg"), false),
    ("star", include_str!("../icons/star.svg"), false),
    ("starFill", include_str!("../icons/star.svg"), true),
];

/// gpui の svg() が読む口。"icons/<名前>.svg"
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let name = path.strip_prefix("icons/").and_then(|p| p.strip_suffix(".svg"));
        Ok(name.and_then(|n| ICONS.iter().find(|(k, _, _)| *k == n)).map(|&(_, v, fill)| {
            if fill { Cow::Owned(v.replacen("fill=\"none\"", "fill=\"currentColor\"", 1).into_bytes()) } else { Cow::Borrowed(v.as_bytes()) }
        }))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS.iter().map(|(k, _, _)| format!("icons/{k}.svg")).filter(|p| p.starts_with(path)).map(Into::into).collect())
    }
}

/// いまのテーマが Glass か（set_glass で変える）
static GLASS: AtomicBool = AtomicBool::new(false);
pub fn set_glass(on: bool) { GLASS.store(on, Ordering::Relaxed); }
pub fn is_glass() -> bool { GLASS.load(Ordering::Relaxed) }

/// 名前のアイコン。色は呼ぶ側が text_color で付ける
pub fn icon(name: &'static str) -> Svg { svg().path(format!("icons/{name}.svg")) }

#[cfg(test)]
mod tests {
    use super::*;

    fn get(name: &str) -> String {
        String::from_utf8(Assets.load(&format!("icons/{name}.svg")).unwrap().expect(name).into_owned()).unwrap()
    }

    #[test]
    fn transport_is_filled_and_lines_are_not() {
        for n in ["play", "pause", "next", "prev", "starFill", "heartFill"] { assert!(get(n).contains("fill=\"currentColor\""), "{n}"); }
        for n in ["shuffle", "star", "queue"] { assert!(get(n).contains("fill=\"none\""), "{n}"); }
        assert!(Assets.load("icons/nothing.svg").unwrap().is_none());
    }

    // 名前を間違えると何も出ないだけで気づけないので、画面のコードにある名前を全部引いてみる
    #[test]
    fn every_icon_in_the_ui_exists() {
        let mut found = 0;
        for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui")).unwrap() {
            let src = std::fs::read_to_string(f.unwrap().path()).unwrap();
            for call in src.split("icon(").skip(1) {
                // icon("名前") と icon(if … { "名前" } else { "名前" })
                let args = call.split(')').next().unwrap_or("");
                if !(args.starts_with('"') || args.starts_with("if ")) { continue; }
                for name in args.split('"').skip(1).step_by(2) { get(name); found += 1; }
            }
        }
        assert!(found > 30, "{found}");
    }
}
