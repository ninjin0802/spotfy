// 画面の共通の部品（Android の Components.kt と、HomeScreen.kt の ShelfRow・Screens.kt の TrackRow）
use crate::Root;
use crate::model::{Card, Shelf, Track};
use crate::i18n::tr;
use crate::icons::icon;
use crate::theme::Colors;
use gpui::{Animation, AnimationExt as _, AnyElement, Context, ElementId, FontWeight, SharedString, div, img, prelude::*, px, rgb, rgba};
use std::time::Duration;

/// m:ss
pub fn fmt_time(ms: u64) -> String {
    let sec = ms / 1000;
    format!("{}:{:02}", sec / 60, sec % 60)
}

/// ジャケット。画像が無い・読めないときは Card2 の四角
pub fn cover(url: &str, size: f32, round: bool, c: Colors) -> AnyElement {
    let base = div().size(px(size)).flex_none().overflow_hidden().bg(rgb(c.card2));
    let base = if round { base.rounded_full() } else { base.rounded(px(4.)) };
    if url.is_empty() { return base.into_any_element(); }
    // overflow_hidden は角丸で切らないので、画像にも角丸を付ける
    let i = img(SharedString::from(url.to_string())).size_full().object_fit(gpui::ObjectFit::Cover);
    base.child(if round { i.rounded_full() } else { i.rounded(px(4.)) }).into_any_element()
}

/// 中央に Sub 15 の文字
pub fn placeholder(text: &str, c: Colors) -> AnyElement {
    div().size_full().flex().items_center().justify_center().text_size(px(15.)).text_color(rgb(c.sub)).child(text.to_string()).into_any_element()
}

/// 10 の点 3 つ。1200 ms で 1 回り、点ごとに 160 ms ずらす
pub fn loading_dots(c: Colors, height: f32) -> AnyElement {
    let dot = |i: usize| {
        div().size(px(10.)).rounded_full().bg(rgb(c.sub)).with_animation(
            ElementId::from(("dot", i)),
            Animation::new(Duration::from_millis(1200)).repeat(),
            move |d, t| {
                let t = (t - i as f32 * 160.0 / 1200.0).rem_euclid(1.0);
                d.opacity(0.3 + 0.7 * (1.0 - (t * 2.0 - 1.0).abs()))
            },
        )
    };
    div().w_full().h(px(height)).flex().items_center().justify_center().gap(px(8.)).children((0..3).map(dot)).into_any_element()
}

/// チップ。選んでいれば Accent に OnAccent、ほかは Card2
pub fn chip(id: impl Into<ElementId>, label: &str, selected: bool, c: Colors) -> gpui::Stateful<gpui::Div> {
    div().id(id).px(px(14.)).py(px(7.)).rounded_full().cursor_pointer().text_size(px(14.))
        .bg(rgb(if selected { c.accent } else { c.card2 })).text_color(rgb(if selected { c.on_accent } else { c.fg }))
        .child(label.to_string())
}

/// 見出し 22 太字と、横に流れるカード（幅 150・画像 150・タイトル 14・subtitle 13 の 2 行・間 12）
pub fn shelf_row(key: &str, shelf: &Shelf, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    let cards = shelf.items.iter().enumerate().map(|(i, card)| {
        let uri = card.uri.clone();
        div().id(ElementId::from(SharedString::from(format!("{key}-{i}")))).w(px(150.)).flex_none().flex().flex_col().gap_1().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .child(cover(&card.image, 150., card.round, c))
            .child(div().mt_1().text_size(px(14.)).text_color(rgb(c.fg)).truncate().child(card.title.clone()))
            .child(div().text_size(px(13.)).text_color(rgb(c.sub)).line_clamp(2).child(card.subtitle.clone()))
    });
    div().flex().flex_col().gap_3().mt_6()
        .when(!shelf.title.is_empty(), |d| d.child(div().px_4().text_size(px(22.)).font_weight(FontWeight::BOLD).child(shelf.title.clone())))
        .child(div().id(ElementId::from(SharedString::from(format!("{key}-row")))).flex().gap(px(12.)).px_4().overflow_x_scroll().children(cards))
        .into_any_element()
}

/// 曲の行（画像 48・16/13）。current ならタイトルを Accent に
/// liked：分かっていればお気に入りかどうか（⋮ のメニューに渡す）
pub fn track_row(key: &str, t: &Track, index: Option<usize>, current: bool, liked: Option<bool>, c: Colors, on_click: impl Fn(&mut Root, &mut Context<Root>) + 'static, cx: &mut Context<Root>) -> AnyElement {
    div().id(ElementId::from(SharedString::from(key.to_string()))).flex().items_center().gap_3().px_4().py(px(6.)).cursor_pointer()
        .hover(|s| s.bg(rgb(c.card2)))
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .when_some(index, |d, i| d.child(div().w(px(20.)).text_size(px(15.)).text_color(rgb(c.sub)).child((i + 1).to_string())))
        .when(!t.image.is_empty(), |d| d.child(cover(&t.image, 48., false, c)))
        .child(div().flex().flex_col().min_w_0().flex_1()
            .child(div().text_size(px(16.)).truncate().text_color(rgb(if current { c.accent } else { c.fg })).child(t.title.clone()))
            .child(div().text_size(px(13.)).truncate().text_color(rgb(c.sub)).child(t.artist.clone())))
        .child({
            let track = t.clone();
            div().id(ElementId::from(SharedString::from(format!("{key}-more")))).p_1().cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.open_menu(crate::ui::menu::MenuTarget::Track { track: track.clone(), liked }, cx); }))
                .child(crate::icons::icon("more").size(px(20.)).text_color(rgb(c.sub)))
        })
        .into_any_element()
}

/// フィードのカード（Android の FeedCard）：ジャケット・名前・アルバムなら曲数と曲名と出た日、プレビュー、＋／✓、再生、⋮
pub fn feed_card(key: &str, card: &Card, title: &str, root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let album = card.uri.starts_with("spotify:album:");
    let page = root.feed_pages.get(&card.uri).and_then(|p| p.as_ref());
    let saved = page.is_some_and(|p| p.saved);
    let (today, _) = root.today();
    let sub = if album {
        let when = page.map(|p| crate::days::ago(&p.date, today)).filter(|a| !a.is_empty());
        card.title.clone() + &when.map(|a| format!(" • {a}")).unwrap_or_default()
    } else { card.subtitle.clone() };
    let n = page.map_or(1, |p| p.tracks.len());
    let preview = if !album { tr("エピソードのプレビュー", "Episode preview") } else if n <= 1 || card.kind == "single" { tr("シングルをプレビュー", "Preview single") } else { tr("アルバムをプレビュー", "Preview album") };
    let id = |s: &str| ElementId::from(SharedString::from(format!("{key}-{s}")));
    let (u_open, u_play, u_play2, u_follow) = (card.uri.clone(), card.uri.clone(), card.uri.clone(), card.uri.clone());
    let target = crate::ui::menu::MenuTarget::Page { uri: card.uri.clone(), title: card.title.clone(), subtitle: card.subtitle.clone(), image: card.image.clone(), artist_uri: String::new(), artist: card.subtitle.clone() };
    let play = move |u: String| move |this: &mut Root, _: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut Context<Root>| { cx.stop_propagation(); this.run(crate::api::play(&this.bridge, &u, None), "play", cx, |_, _, _| {}); };
    div().flex().flex_col().px_4().pt_4()
        .when(!title.is_empty(), |d| d.child(div().pt_2().pb_3().text_size(px(22.)).font_weight(FontWeight::BOLD).child(title.to_string())))
        .child(div().id(id("card")).w_full().rounded(px(8.)).bg(rgb(feed_bg(&card.color).unwrap_or(c.card2))).p_4().flex().flex_col().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open(&u_open, cx)))
            .child(div().flex()
                .child(cover(&card.image, 88., false, c))
                .child(div().flex_1().min_w_0().pl_4().pt_1().flex().flex_col()
                    .child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).line_clamp(2).child(if album { card.subtitle.clone() } else { card.title.clone() }))
                    .child(div().pt(px(2.)).text_size(px(15.)).text_color(rgba(0xFFFFFFB3)).line_clamp(2).child(sub)))
                .child(div().id(id("more")).size(px(32.)).flex().items_center().justify_center().cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.open_menu(target.clone(), cx); }))
                    .child(icon("more").size(px(18.)).text_color(rgb(0xFFFFFF)))))
            .when_some(page.filter(|p| !p.tracks.is_empty()), |d, p| d.child(div().pt_5().text_size(px(14.)).text_color(rgba(0xFFFFFFB3)).line_clamp(2)
                .child(format!("{} • {}", crate::i18n::songs(p.tracks.len()), p.tracks.iter().map(|t| t.title.as_str()).collect::<Vec<_>>().join(" • ")))))
            .child(div().w_full().pt_3().flex().items_center()
                .child(div().id(id("preview")).pl_3().pr_4().py(px(9.)).rounded_full().bg(rgba(0x00000022)).flex().items_center().gap_2().cursor_pointer()
                    .on_click(cx.listener(play(u_play)))
                    .child(icon("feed/mute").size(px(24.)).text_color(rgba(0xFFFFFF66)))
                    .child(div().text_size(px(14.)).text_color(rgba(0xFFFFFF80)).child(preview)))
                .child(div().flex_1())
                .child(div().id(id("follow")).size(px(44.)).flex().items_center().justify_center().cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.feed_follow(&u_follow, !saved, cx); }))
                    .child(icon(if saved { "check" } else { "add" }).size(px(28.)).text_color(rgb(if saved { c.accent } else { 0xFFFFFF }))))
                .child(div().id(id("play")).ml_3().size(px(42.)).rounded_full().bg(rgb(0xFFFFFF)).flex().items_center().justify_center().cursor_pointer()
                    .on_click(cx.listener(play(u_play2)))
                    .child(icon("play").size(px(22.)).text_color(rgb(0x000000))))))
        .into_any_element()
}

/// フィードのカードの地：ジャケットの濃い色をさらに 0.62 倍に暗くした色（公式アプリと同じ見え方）
pub fn feed_bg(color: &str) -> Option<u32> {
    let v = hex(color)?;
    let f = |sh: u32| (((v >> sh) & 0xFF) as f32 * 0.62).round() as u32;
    Some(f(16) << 16 | f(8) << 8 | f(0))
}

/// "#RRGGBB"・"RRGGBB" の色。読めなければ None
pub fn hex(s: &str) -> Option<u32> {
    let h = s.trim_start_matches('#');
    if h.len() != 6 { return None; }
    u32::from_str_radix(h, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors() {
        assert_eq!(hex("#1E3264"), Some(0x1E3264));
        assert_eq!(hex("e8115b"), Some(0xE8115B));
        assert_eq!(hex("#fff"), None);
        assert_eq!(hex(""), None);
        assert_eq!(hex("#zzzzzz"), None);
    }

    #[test]
    fn fmt_time_cases() {
        assert_eq!(fmt_time(0), "0:00");
        assert_eq!(fmt_time(61_000), "1:01");
        assert_eq!(fmt_time(59_999), "0:59");
        assert_eq!(fmt_time(3_600_000), "60:00");
    }

    #[test]
    fn feed_bg_darkens() {
        assert_eq!(feed_bg("#808080"), Some(0x4F4F4F));
        assert_eq!(feed_bg("#FFFFFF"), Some(0x9E9E9E));
        assert_eq!(feed_bg(""), None);
    }
}
