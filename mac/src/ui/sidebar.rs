// 左の一覧。上にホーム・検索・ライブラリ、その下にライブラリの中身（Android のタブとサイドメニューの代わり）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::nav::Tab;
use gpui::{Context, div, prelude::*, px, rgb};

fn tab_label(t: Tab) -> (&'static str, &'static str) {
    match t {
        Tab::Home => ("home", tr("ホーム", "Home")),
        Tab::Search => ("search", tr("検索", "Search")),
        Tab::Library => ("library", tr("ライブラリ", "Your Library")),
    }
}

pub fn sidebar(root: &Root, cx: &mut Context<Root>) -> impl IntoElement {
    let c = root.colors;
    let tabs = Tab::ALL.into_iter().map(|t| {
        let (name, label) = tab_label(t);
        let color = if root.nav.tab == t && !root.nav.player_open { c.fg } else { c.sub };
        div().id(name).flex().items_center().gap_3().px_4().h(px(40.)).cursor_pointer().text_size(px(14.)).font_weight(gpui::FontWeight::BOLD).text_color(rgb(color))
            .on_click(cx.listener(move |this, _, _, cx| this.select(t, cx)))
            .child(icon(name).size(px(24.)).text_color(rgb(color)))
            .child(label)
    });
    let lib = crate::library_view::with_liked(&root.library);
    let items = lib.iter().map(|card| {
        let uri = card.uri.clone();
        div().id(gpui::SharedString::from(format!("lib-{}", card.uri))).flex().items_center().gap_3().px_3().py_1().rounded_md().cursor_pointer()
            .hover(|s| s.bg(rgb(c.card2)))
            .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .child(crate::ui::library::lib_cover(card, Some(40.), c))
            .child(div().flex().flex_col().min_w_0()
                .child(div().text_size(px(14.)).text_color(rgb(c.fg)).truncate().child(card.title.clone()))
                .child(div().text_size(px(12.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone())))
    });
    let name = root.user.as_ref().map_or(String::new(), |u| u.name.clone());
    let me = div().id("sidebar-me").flex().items_center().gap_3().px_4().h(px(48.)).cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| { this.drawer_open = true; cx.notify(); }))
        .child(crate::ui::drawer::avatar(root.user.as_ref(), 32.))
        .child(div().text_size(px(14.)).font_weight(gpui::FontWeight::BOLD).truncate().child(name));
    div().w(px(240.)).flex_none().h_full().flex().flex_col().bg(rgb(c.bg)).border_r_1().border_color(rgb(c.surface)).pt_2()
        .child(me)
        .children(tabs)
        .child(div().mx_4().my_2().h(px(1.)).bg(rgb(c.surface)))
        .child(div().id("sidebar-library").flex_1().min_h_0().overflow_y_scroll().px_1().children(items))
}
