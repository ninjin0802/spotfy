// 設定（Android の SettingsScreen と同じ並び）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::settings::crossfade_value;
use crate::theme::{ACCENTS, Colors};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb, rgba};

/// 音質の選択肢（値・名前・説明）
fn qualities() -> [(&'static str, &'static str, &'static str); 5] {
    [
        ("auto", tr("自動", "Automatic"), tr("通信状況に合わせて調整", "Adjusts to your connection")),
        ("low", tr("低音質", "Low"), tr("通信量を抑える", "Uses less data")),
        ("normal", tr("標準", "Normal"), tr("通信量を少し抑える", "Uses a little less data")),
        ("high", tr("高音質", "High"), tr("AAC 128 kbps（無料プランの Web Player の上限）", "AAC 128 kbps (the Web Player's limit on the free plan)")),
        ("very_high", tr("最高音質", "Very high"), tr("AAC 256 kbps（Spotify Premium のみ）", "AAC 256 kbps (Spotify Premium only)")),
    ]
}

fn languages() -> [(&'static str, &'static str, &'static str); 3] {
    [
        ("", tr("Mac の設定に合わせる", "System default"), tr("Mac の言語が日本語なら日本語、それ以外は英語", "Japanese if your Mac is set to Japanese, otherwise English")),
        ("ja", "日本語", "Japanese"),
        ("en", "English", "英語"),
    ]
}

/// page は "" が一覧、ほかは account・look・playback・quality・language・about
pub fn settings(root: &Root, page: &str, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let title = match page {
        "quality" => tr("メディアの音質", "Media quality"),
        "playback" => tr("再生", "Playback"),
        "account" => tr("アカウント", "Account"),
        "look" => tr("コンテンツと表示", "Content and display"),
        "about" => tr("このアプリについて", "About"),
        "language" => tr("言語", "Language"),
        _ => tr("設定", "Settings"),
    };
    let get = |name: &str, fallback: &str| root.setting(name, fallback);
    let mut rows: Vec<AnyElement> = Vec::new();
    match page {
        "account" => {
            rows.push(row("name", tr("ユーザー名", "Username"), &root.user_name(), c, |_, _| {}, cx));
            rows.push(row("logout", tr("ログアウト", "Log out"), tr("このアプリからログアウトします", "Log out of this app"), c, |this, cx| this.logout(cx), cx));
        }
        "look" => {
            rows.push(section(tr("テーマ", "Theme"), c));
            rows.push(div().px_4().py_3().flex().gap_2().children([("classic", "Classic"), ("glass", "Glass")].map(|(key, label)| {
                crate::ui::parts::chip(key, label, c.glass == (key == "glass"), c).on_click(cx.listener(move |this, _, _, cx| this.set_setting("theme", key, cx)))
            })).into_any_element());
            rows.push(div().px_4().text_size(px(13.)).text_color(rgb(c.sub)).child(if c.glass {
                tr("Apple Music のような見た目。背景は Mac のライト／ダークに合わせます", "Looks like Apple Music. Follows your Mac's light/dark setting")
            } else { tr("いままでの見た目", "The original look") }).into_any_element());
        }
        _ => {}
    }
    match page {
        "look" if !c.glass => {
            rows.push(section(tr("テーマカラー", "Theme color"), c));
            let now = get("accent", "green");
            let dots = ACCENTS.iter().map(|(key, color)| {
                let (key, color) = (*key, *color);
                let ring = if now == key { rgb(c.fg) } else { rgba(0) };
                div().id(SharedString::from(format!("accent-{key}"))).size(px(44.)).rounded_full().bg(ring).p(px(3.)).cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.set_setting("accent", key, cx)))
                    .child(div().size_full().rounded_full().bg(rgb(color)))
            });
            // 1 段に 5 色まで
            rows.push(div().px_4().py_3().w(px(16. * 2. + 44. * 5. + 16. * 4.)).flex().flex_wrap().gap_4().children(dots).into_any_element());
            let on = get("amoled", "false") == "true";
            rows.push(switch("amoled", tr("AMOLED ブラック", "AMOLED black"), tr("背景を真っ黒にして電池を節約", "Pure black background to save battery"), on, c, cx));
        }
        "playback" => {
            for (name, t, d) in [
                ("background", tr("バックグラウンド再生", "Background playback"), tr("窓を閉じても再生を続ける", "Keep playing after closing the window")),
                ("adblock", tr("広告をブロック", "Handle ads"), tr("広告マネージャーを停止し、広告をミュートして早送りする", "Stops the ad managers, and mutes and fast-forwards ads")),
                ("prewarm", tr("起動時に再生の準備をする", "Get ready to play at launch"), tr("起動したとき音を消して一瞬だけ再生し、最初の再生をすぐ始められるようにする（ほかの端末で再生中のときはしない）", "Briefly plays muted at launch so the first play starts right away (skipped when another device is playing)")),
                ("gapless", tr("ギャップレス再生", "Gapless playback"), tr("曲と曲のあいだの無音をなくして、続けて再生する", "Removes the silence between songs")),
            ] {
                rows.push(switch(name, t, d, get(name, "true") == "true", c, cx));
            }
            let xf = crossfade_value(&get("crossfade", "0"));
            rows.push(card(c).id("xf").px_4().py(px(10.)).flex().items_center().cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| { let v = if xf > 0 { "0".to_string() } else { this.xf_last.to_string() }; this.set_setting("crossfade", &v, cx); }))
                .child(texts(tr("クロスフェード", "Crossfade"), tr("曲と曲のあいだを指定した秒数でフェードさせる", "Fades between songs over the seconds you choose"), c.fg, c.sub))
                .child(toggle(xf > 0, c)).into_any_element());
            if xf > 0 {
                // shortcut: スライダーは押した目盛りに合わせるだけ（つまみのドラッグはしない）。ドラッグしたくなったらシークバーと同じ作りにする
                let ticks = (1..=12u8).map(|n| {
                    let fill = if n <= xf { rgb(c.accent) } else { rgba(c.fg << 8 | 0x4D) };
                    div().id(SharedString::from(format!("xf-{n}"))).flex_1().h(px(20.)).flex().items_center().cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| { this.xf_last = n; this.set_setting("crossfade", &n.to_string(), cx); }))
                        .child(div().w_full().h(px(4.)).bg(fill))
                });
                rows.push(div().px_4().flex().items_center().gap_2()
                    .child(div().w(px(48.)).text_size(px(14.)).child(format!("{xf}{}", tr(" 秒", " s"))))
                    .child(div().flex_1().flex().gap(px(2.)).children(ticks)).into_any_element());
            }
        }
        "quality" => {
            rows.push(section(tr("ストリーミング", "Streaming"), c));
            let now = get("quality", "auto");
            for (key, t, d) in qualities() {
                let premium = key == "very_high";
                rows.push(radio(key, t, d, now == key, !premium, c, move |this, cx| this.set_setting("quality", key, cx), cx));
            }
            rows.push(section(tr("いまの状態", "Current status"), c));
            let rate = match root.bitrate {
                None => tr("確認中…", "Checking…").to_string(),
                Some(r) if r > 0 => format!("AAC {} kbps", r / 1000),
                Some(_) => tr("不明（この Mac で再生中の曲がありません）", "Unknown (nothing is playing on this Mac)").to_string(),
            };
            rows.push(row("rate", tr("いま再生中の音質", "Current playback quality"), &rate, c, |_, _| {}, cx));
        }
        "language" => {
            let now = get("lang", "");
            for (key, t, d) in languages() {
                rows.push(radio(if key.is_empty() { "system" } else { key }, t, d, now == key, true, c, move |this, cx| this.set_setting("lang", key, cx), cx));
            }
        }
        "about" => {
            rows.push(div().w_full().pt_6().pb_2().flex().flex_col().items_center()
                .child(div().text_size(px(26.)).font_weight(FontWeight::BOLD).child("spotfy"))
                .child(div().mt_2().px_3().py_1().rounded_full().bg(rgba(c.accent << 8 | 0x26)).text_color(rgb(c.accent)).text_size(px(13.)).font_weight(FontWeight::BOLD)
                    .child(format!("{} {}", tr("バージョン", "Version"), include_str!("../../../VERSION").trim())))
                .child(div().mt_3().px_6().text_color(rgb(c.sub)).text_size(px(13.)).child(tr("Spotify Web Player を、公式アプリのような操作感で", "The Spotify Web Player, with the feel of the official app")))
                .into_any_element());
        }
        "look" | "account" => {}
        _ => {
            for (key, t, d) in [
                ("account", tr("アカウント", "Account"), root.user_name()),
                ("look", tr("コンテンツと表示", "Content and display"), tr("テーマ・テーマカラー・背景", "Theme, theme color, background").into()),
                ("playback", tr("再生", "Playback"), tr("バックグラウンド再生・広告抑制・クロスフェード", "Background playback, ad handling, crossfade").into()),
                ("quality", tr("メディアの音質", "Media quality"), tr("ストリーミングの音質", "Streaming quality").into()),
                ("language", tr("言語", "Language"), languages().iter().find(|l| l.0 == get("lang", "")).map_or("", |l| l.1).into()),
            ] {
                rows.push(row(key, t, &d, c, move |this, cx| this.open_settings(key, cx), cx));
            }
            rows.push(row("log", tr("デバッグログを Finder で表示", "Show debug log in Finder"), tr("直近の広告の検出・ミュート・早送りなどの記録", "Recent ad detection, muting and fast-forward events"), c, |this, _| this.reveal_log(), cx));
            rows.push(row("about", tr("このアプリについて", "About this app"), tr("Spotify Web Player を使った非公式のアプリです。曲は Mac に保存しません", "An unofficial app built on the Spotify Web Player. Nothing is saved to your Mac"), c, |this, cx| this.open_settings("about", cx), cx));
        }
    }
    div().size_full().flex().flex_col().bg(rgb(c.grouped().0))
        .child(div().h(px(56.)).px_1().flex().items_center().flex_none()
            .child(div().id("settings-back").size(px(40.)).flex().items_center().justify_center().cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)))
                .child(icon("back").size(px(24.)).text_color(rgb(c.fg))))
            .child(div().pl_2().text_size(px(17.)).font_weight(FontWeight::BOLD).child(title)))
        .child(div().id("settings-scroll").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot())
            .child(div().w_full().when(c.glass, |d| d.max_w(px(640.)).mx_auto()).children(rows)))
        .into_any_element()
}

fn section(t: &'static str, c: Colors) -> AnyElement {
    if c.glass { return div().pl(px(32.)).pt_6().pb(px(6.)).text_size(px(13.)).text_color(rgb(c.sub)).child(t).into_any_element(); }
    div().pl_4().pt(px(20.)).pb_1().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(c.fg)).child(t).into_any_element()
}

/// 1 行の入れ物。Glass は角の丸いカード（Mac のシステム設定に合わせ、文字 13・11）
fn card(c: Colors) -> gpui::Div {
    if c.glass { div().mx_4().my(px(2.)).rounded(px(10.)).bg(rgb(c.grouped().1)) } else { div().w_full() }
}

fn texts(t: &str, d: &str, fg: u32, sub: u32) -> gpui::Div {
    div().flex_1().min_w_0().flex().flex_col()
        .child(div().text_size(px(if crate::icons::is_glass() { 13. } else { 16. })).text_color(rgb(fg)).child(t.to_string()))
        .when(!d.is_empty(), |e| e.child(div().pt(px(2.)).text_size(px(if crate::icons::is_glass() { 11. } else { 13. })).text_color(rgb(sub)).child(d.to_string())))
}

fn row(id: &'static str, t: &str, d: &str, c: Colors, f: impl Fn(&mut Root, &mut Context<Root>) + 'static, cx: &mut Context<Root>) -> AnyElement {
    card(c).id(SharedString::from(format!("set-{id}"))).px_4().py(px(if c.glass { 8. } else { 12. })).flex().items_center().cursor_pointer().hover(|s| if c.glass { s } else { s.bg(c.hover()) })
        .on_click(cx.listener(move |this, _, _, cx| f(this, cx)))
        .child(texts(t, d, c.fg, c.sub))
        .when(c.glass, |e| e.child(icon("chevron").size(px(14.)).text_color(rgb(c.sub)))).into_any_element()
}

fn toggle(on: bool, c: Colors) -> gpui::Div {
    div().w(px(40.)).h(px(24.)).rounded_full().p(px(2.)).flex().bg(rgb(if !on { c.surface2 } else if c.glass { 0x34C759 } else { c.accent })).when(on, |d| d.justify_end())
        .child(div().size(px(20.)).rounded_full().bg(rgb(0xFFFFFF)))
}

fn switch(name: &'static str, t: &str, d: &str, on: bool, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    card(c).id(SharedString::from(format!("sw-{name}"))).px_4().py(px(if c.glass { 7. } else { 10. })).flex().items_center().gap_3().cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.set_setting(name, if on { "false" } else { "true" }, cx)))
        .child(texts(t, d, c.fg, c.sub)).child(toggle(on, c)).into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn radio(id: &'static str, t: &str, d: &str, selected: bool, enabled: bool, c: Colors, f: impl Fn(&mut Root, &mut Context<Root>) + 'static, cx: &mut Context<Root>) -> AnyElement {
    let (fg, sub) = if !enabled { (c.fg << 8 | 0x66, c.sub << 8 | 0x55) } else { ((if selected { c.accent } else { c.fg }) << 8 | 0xFF, c.sub << 8 | 0xFF) };
    let mark = if selected {
        div().size(px(22.)).rounded_full().bg(rgb(c.accent)).flex().items_center().justify_center().child(div().size(px(9.)).rounded_full().bg(rgb(if c.glass { c.on_accent } else { c.bg })))
    } else {
        div().size(px(22.)).rounded_full().border_2().border_color(rgb(0x7C7C7C))
    };
    card(c).id(SharedString::from(format!("radio-{id}"))).px_4().py(px(if c.glass { 7. } else { 10. })).flex().items_center().gap_3()
        .when(enabled, |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| f(this, cx))))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(if crate::icons::is_glass() { 13. } else { 16. })).text_color(rgba(fg)).child(t.to_string()))
            .child(div().pt(px(2.)).text_size(px(if crate::icons::is_glass() { 11. } else { 13. })).text_color(rgba(sub)).child(d.to_string())))
        .child(mark).into_any_element()
}
