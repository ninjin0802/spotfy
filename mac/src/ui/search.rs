// 検索（Android の SearchScreen と SearchTyping）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::Card;
use crate::theme::Colors;
use crate::ui::parts::{chip, cover, hex};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};

const FILTERS: [(&str, &str, &str); 6] = [("", "すべて", "All"), ("track", "曲", "Songs"), ("artist", "アーティスト", "Artists"), ("playlist", "プレイリスト", "Playlists"), ("album", "アルバム", "Albums"), ("show", "ポッドキャスト", "Podcasts")];

pub fn search(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    if root.nav.typing { return typing(root, cx); }
    let c = root.colors;
    let field = div().id("search-field").mx_4().h(px(if c.glass { 40. } else { 46. })).rounded(px(if c.glass { 12. } else { 6. })).bg(rgb(if c.glass { c.surface2 } else { c.fg })).px_3().flex().items_center().gap(px(10.)).cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| this.start_typing(window, cx)))
        .child(icon("search").size(px(if c.glass { 20. } else { 24. })).text_color(rgb(if c.glass { c.sub } else { c.on_accent })))
        .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).text_color(rgb(if c.glass { c.sub } else { 0x6A6A6A })).child(tr("何を聴きたいですか？", "What do you want to listen to?")));
    if c.glass {
        return div().id("search").size_full().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot())
            .child(super::glass::title(tr("検索", "Search"), None))
            .child(field)
            .when(!root.browse.is_empty(), |d| d.child(super::glass::section_title(tr("カテゴリーをブラウズ", "Browse Categories"), c)).child(super::glass::genre_tiles(&root.browse, c, cx)))
            .into_any_element();
    }
    // shortcut: ジャケットを 25° 回すのは gpui の img ではできないので、回さずに右下へはみ出させる
    let tiles: Vec<_> = root.browse.chunks(2).map(|row| {
        let cells: Vec<_> = row.iter().map(|t| tile(t, c, cx)).collect();
        div().flex().gap_2().px_4().py_1().children(cells).when(row.len() == 1, |d| d.child(div().flex_1()))
    }).collect();
    div().id("search").size_full().overflow_y_scroll().restrict_scroll_to_axis().pb_4()
        .child(div().px_4().pt_3().pb_3().text_size(px(24.)).font_weight(FontWeight::BOLD).child(tr("検索", "Search")))
        .child(field)
        .when(!root.browse.is_empty(), |d| d.child(div().h_4()))
        .children(tiles)
        .into_any_element()
}

fn tile(t: &Card, c: Colors, cx: &mut Context<Root>) -> gpui::Stateful<gpui::Div> {
    let uri = t.uri.clone();
    div().id(SharedString::from(format!("tile-{}", t.uri))).flex_1().min_w_0().h(px(46.)).rounded(px(4.)).overflow_hidden().relative().cursor_pointer()
        .bg(rgb(hex(&t.subtitle).unwrap_or(c.card2)))
        .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
        .child(div().pl_2().pt(px(6.)).pr(px(44.)).text_size(px(13.)).line_height(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).line_clamp(2).child(t.title.clone()))
        .when(!t.image.is_empty(), |d| d.child(crate::ui::pic::pic(&t.image, px(3.)).absolute().right(px(-8.)).bottom(px(-6.)).size(px(42.))))
}

fn row(id: String, card: &Card, c: Colors, cx: &mut Context<Root>) -> gpui::Stateful<gpui::Div> {
    let uri = card.uri.clone();
    div().id(SharedString::from(id)).flex_1().min_w_0().flex().items_center().gap_3().px_4().py_2().cursor_pointer().hover(|s| s.bg(rgb(c.card2)))
        .on_click(cx.listener(move |this, _, _, cx| this.pick(&uri, cx)))
        .child(cover(&card.image, 56., card.round, c))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(16.)).truncate().child(card.title.clone()))
            .child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone())))
}

fn typing(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let s = &root.search;
    let bar = div().flex().items_center().gap_1().px_1().py_2().bg(rgb(c.surface))
        .child(div().id("search-back").p_2().cursor_pointer().child(icon("back").size(px(22.)).text_color(rgb(c.fg)))
            .on_click(cx.listener(|this, _, window, cx| { this.nav.typing = false; window.focus(&this.focus, cx); cx.notify(); })))
        .child(div().flex_1().min_w_0().text_size(px(16.)).text_color(rgb(c.fg)).child(root.search_input.clone()))
        .when(!s.query.is_empty(), |d| d.child(div().id("search-clear").p_2().cursor_pointer().child(icon("close").size(px(20.)).text_color(rgb(c.fg)))
            .on_click(cx.listener(|this, _, window, cx| this.search_input.update(cx, |i, cx| i.clear(window, cx))))));

    let body = if s.query.is_empty() {
        div().flex().flex_col()
            .when(!s.recent.is_empty(), |d| d.child(div().p_4().text_size(px(16.)).font_weight(FontWeight::BOLD).child(tr("最近の検索", "Recent searches"))))
            .children(s.recent.iter().map(|card| {
                let uri = card.uri.clone();
                div().flex().items_center()
                    .child(row(format!("recent-{}", card.uri), card, c, cx))
                    .child(div().id(SharedString::from(format!("recent-x-{}", card.uri))).size(px(44.)).flex().items_center().justify_center().cursor_pointer()
                        .child(icon("close").size(px(18.)).text_color(rgb(c.sub)))
                        .on_click(cx.listener(move |this, _, _, cx| this.remove_recent(&uri, cx))))
            }))
            .into_any_element()
    } else {
        let shown: Vec<&Card> = s.results.iter().filter(|r| s.filter.is_empty() || r.kind == s.filter).collect();
        div().flex().flex_col()
            .child(div().flex().gap_2().px_4().py(px(10.)).children(FILTERS.iter().map(|&(k, ja, en)| {
                chip(SharedString::from(format!("sf-{k}")), tr(ja, en), s.filter == k, c)
                    .on_click(cx.listener(move |this, _, _, cx| { this.search.filter = k; cx.notify(); }))
            })))
            .children(shown.iter().map(|card| row(format!("res-{}", card.uri), card, c, cx)))
            .when(shown.is_empty() && !s.busy, |d| d.child(div().p_6().text_size(px(14.)).text_color(rgb(c.sub))
                .child(if crate::i18n::is_ja() { format!("「{}」に一致するものは見つかりませんでした", s.query) } else { format!("No results found for \"{}\"", s.query) })))
            .into_any_element()
    };
    div().size_full().flex().flex_col()
        .child(bar)
        .child(div().id("search-body").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot()).child(body))
        .into_any_element()
}
