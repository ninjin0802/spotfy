// 左の一覧。上にホーム・検索・ライブラリ、その下にライブラリの中身（Android のタブとサイドメニューの代わり）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::library_view::{Sort, view, with_liked};
use crate::nav::Tab;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgb};

fn tab_label(t: Tab) -> (&'static str, &'static str) {
    match t {
        Tab::Home => ("home", tr("ホーム", "Home")),
        Tab::Search => ("search", tr("検索", "Search")),
        Tab::Browse => ("browse", tr("見つける", "New")),
        Tab::Library => ("library", tr("ライブラリ", "Your Library")),
    }
}

pub fn sidebar(root: &Root, cx: &mut Context<Root>) -> gpui::AnyElement {
    if root.colors.glass { return glass(root, cx); }
    let c = root.colors;
    let tabs = Tab::all(false).iter().map(|&t| {
        let (name, label) = tab_label(t);
        let on = root.nav.tab == t && !root.nav.player_open;
        let color = if on { c.fg } else { c.sub };
        div().id(name).flex().items_center().gap_3().px_4().h(px(40.)).cursor_pointer().text_size(px(14.)).font_weight(gpui::FontWeight::BOLD).text_color(rgb(color))
            .on_click(cx.listener(move |this, _, _, cx| this.select(t, cx)))
            .child(icon(name).size(px(24.)).text_color(rgb(color)))
            .child(label)
    });
    let lib = crate::library_view::with_liked(&root.library);
    let items = lib.iter().map(|card| {
        let uri = card.uri.clone();
        div().id(gpui::SharedString::from(format!("lib-{}", card.uri))).flex().items_center().gap_3().px_3().py_1().rounded_md().cursor_pointer()
            .hover(|s| s.bg(c.hover()))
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
    div().w(px(240.)).flex_none().h_full().flex().flex_col().bg(c.panel()).border_r_1().border_color(rgb(c.surface))
        .child(me)
        .children(tabs)
        .child(div().mx_4().my_2().h(px(1.)).bg(rgb(c.surface)))
        .child(div().id("sidebar-library").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().px_1().children(items))
        .into_any_element()
}

/// Glass：Mac の「ミュージック」のサイドバー。窓の上に浮いた板で、信号機のボタンも中に入る。
/// 検索・ホーム・見つける、「ライブラリ」（種類）、「プレイリスト」、いちばん下にアカウント
fn glass(root: &Root, cx: &mut Context<Root>) -> gpui::AnyElement {
    let c = root.colors;
    let here = !root.nav.player_open;
    let top = root.nav.top();
    let lists = view(&with_liked(&root.library), Some("playlist"), Sort::Recent, "");
    // 下の一覧にあるプレイリストを開いているときは、そちらだけに地を敷く
    let listed = lists.iter().any(|l| top == Some(l.uri.as_str()));
    let row = |id: SharedString, on: bool| div().id(id).mx(px(10.)).px_2().h(px(30.)).flex_none().rounded(px(8.)).flex().items_center().gap(px(9.)).cursor_pointer().text_size(px(13.))
        .when(on, |d| d.bg(c.hairline())).when(!on, |d| d.hover(|s| s.bg(c.hover())));
    let sign = |name: &'static str| icon(name).size(px(17.)).flex_none().text_color(rgb(c.accent));
    let head = |t: &'static str| div().pl(px(18.)).pt(px(14.)).pb_1().flex_none().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c.sub)).child(t);
    let tabs = [Tab::Search, Tab::Home, Tab::Browse].map(|t| {
        let (name, label) = tab_label(t);
        row(name.into(), here && root.nav.tab == t && !listed).on_click(cx.listener(move |this, _, _, cx| this.select(t, cx))).child(sign(name)).child(label)
    });
    let in_lib = here && root.nav.tab == Tab::Library && top.is_none();
    let recent = row("kind-recent".into(), in_lib && root.lib.filter.is_none()).on_click(cx.listener(|this, _, _, cx| this.open_kind(None, cx)))
        .child(sign("library")).child(tr("最近追加した項目", "Recently Added"));
    let kinds = super::glass::kinds().map(|(k, label, ic)| row(k.into(), in_lib && root.lib.filter == Some(k)).on_click(cx.listener(move |this, _, _, cx| this.open_kind(Some(k), cx))).child(sign(ic)).child(label));
    let lists = lists.iter().map(|card| {
        let uri = card.uri.clone();
        row(format!("lib-{uri}").into(), here && top == Some(card.uri.as_str())).on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .child(div().size(px(20.)).flex_none().rounded(px(4.)).overflow_hidden().child(crate::ui::library::lib_cover(card, Some(20.), c)))
            .child(div().min_w_0().truncate().child(card.title.clone()))
    }).collect::<Vec<_>>();
    let me = row("sidebar-me".into(), false).h(px(40.)).my(px(6.)).on_click(cx.listener(|this, _, _, cx| { this.drawer_open = true; cx.notify(); }))
        .child(crate::ui::drawer::avatar(root.user.as_ref(), 26.))
        .child(div().min_w_0().truncate().child(root.user_name()));
    div().w(px(240.)).flex_none().h_full().p_2().child(
        div().size_full().flex().flex_col().rounded(px(18.)).overflow_hidden().bg(c.panel()).border_1().border_color(c.hairline()).shadow_lg()
            .child(super::window_drag(div().id("sidebar-top")).h(px(38.)).flex_none())
            .child(div().id("sidebar-library").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().flex().flex_col().gap(px(1.)).pb_2()
                .children(tabs)
                .child(head(tr("ライブラリ", "Library"))).child(recent).children(kinds)
                .child(head(tr("プレイリスト", "Playlists"))).children(lists))
            .child(div().mx_3().h(px(1.)).bg(c.hairline()))
            .child(me))
        .into_any_element()
}
