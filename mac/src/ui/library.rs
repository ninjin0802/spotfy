// ライブラリ（Android の LibraryScreen）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::library_view::{Sort, view, with_liked};
use crate::model::Card;
use crate::theme::Colors;
use crate::ui::parts::{chip, cover};
use gpui::{AnyElement, Context, Focusable as _, FontWeight, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, rgb};

const FILTERS: [(&str, &str, &str); 4] = [("playlist", "プレイリスト", "Playlists"), ("show", "ポッドキャスト", "Podcasts"), ("album", "アルバム", "Albums"), ("artist", "アーティスト", "Artists")];

/// ジャケット。お気に入りの曲は紫→ミントにハート、保存したエピソードは緑にしおり
pub fn lib_cover(card: &Card, size: Option<f32>, c: Colors) -> AnyElement {
    let base = || { let d = div().flex_none().overflow_hidden().rounded(px(4.)).flex().items_center().justify_center(); match size { Some(s) => d.size(px(s)), None => d.w_full().aspect_square() } };
    match card.kind.as_str() {
        "liked" => base().bg(linear_gradient(135., linear_color_stop(rgb(0x450AF5), 0.), linear_color_stop(rgb(0xC4EFD9), 1.)))
            .child(icon("heartFill").size(gpui::relative(0.5)).text_color(rgb(0xFFFFFF))).into_any_element(),
        "your-episodes" => base().bg(rgb(0x006450)).child(icon("lib/bookmark").size(gpui::relative(0.5)).text_color(rgb(c.accent))).into_any_element(),
        _ => match size {
            Some(s) => cover(&card.image, s, card.round, c),
            None => base().bg(rgb(c.card2)).when(card.round, |d| d.rounded_full())
                .when(!card.image.is_empty(), |d| d.child(gpui::img(SharedString::from(card.image.clone())).size_full().object_fit(gpui::ObjectFit::Cover).when(card.round, |i| i.rounded_full()).when(!card.round, |i| i.rounded(px(4.)))))
                .into_any_element(),
        },
    }
}

pub fn library(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let ui = &root.lib;
    let items = view(&with_liked(&root.library), ui.filter, ui.sort, ui.query.as_deref().unwrap_or(""));

    let bar = if ui.query.is_some() {
        div().flex().items_center().gap_2().px_4().pt_3().pb_2()
            .child(div().flex_1().h(px(40.)).rounded(px(6.)).bg(rgb(c.card2)).px(px(10.)).flex().items_center().gap_2()
                .child(icon("search").size(px(18.)).text_color(rgb(c.fg)))
                .child(div().flex_1().min_w_0().text_size(px(14.)).text_color(rgb(c.fg)).child(root.lib_input.clone())))
            .child(div().id("lib-cancel").p_3().cursor_pointer().text_size(px(14.)).font_weight(FontWeight::BOLD).child(tr("キャンセル", "Cancel"))
                .on_click(cx.listener(|this, _, window, cx| { this.lib.query = None; window.focus(&this.focus, cx); cx.notify(); })))
    } else {
        div().flex().items_center().pl_4().pr_2().pt_3().pb_2()
            .child(div().flex_1().text_size(px(24.)).font_weight(FontWeight::BOLD).child(tr("マイライブラリ", "Your Library")))
            .child(div().id("lib-search").p_2().cursor_pointer().child(icon("search").size(px(24.)).text_color(rgb(c.fg)))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.lib_input.update(cx, |i, cx| i.clear(window, cx));
                    this.lib.query = Some(String::new());
                    window.focus(&this.lib_input.read(cx).focus_handle(cx), cx);
                    cx.notify();
                })))
            .child(div().id("lib-add").p_2().cursor_pointer().child(icon("add").size(px(26.)).text_color(rgb(c.fg)))
                .on_click(cx.listener(|this, _, _, cx| this.open_create(cx))))
    };

    let chips = div().flex().gap(px(6.)).px_4().py_1()
        .when(ui.filter.is_some(), |d| d.child(div().id("lib-clear").size(px(34.)).rounded_full().bg(rgb(c.card2)).flex().items_center().justify_center().cursor_pointer()
            .child(icon("close").size(px(16.)).text_color(rgb(c.fg)))
            .on_click(cx.listener(|this, _, _, cx| { this.lib.filter = None; cx.notify(); }))))
        .children(FILTERS.iter().filter(|(k, _, _)| ui.filter.is_none() || ui.filter == Some(*k)).map(|&(k, ja, en)| {
            chip(SharedString::from(format!("lib-f-{k}")), tr(ja, en), ui.filter == Some(k), c)
                .on_click(cx.listener(move |this, _, _, cx| { this.lib.filter = if this.lib.filter == Some(k) { None } else { Some(k) }; cx.notify(); }))
        }));

    let sort_label = match ui.sort { Sort::Recent => tr("再生履歴", "Recents"), Sort::Alpha => tr("アルファベット順", "Alphabetical"), Sort::Creator => tr("クリエーター", "Creator") };
    let tools = div().flex().items_center().pl_4().pr_2().pt_2().pb_1()
        .child(div().id("lib-sort").flex().items_center().gap(px(6.)).p_1().rounded_full().cursor_pointer()
            .child(icon("lib/sort").size(px(18.)).text_color(rgb(c.fg)))
            .child(div().text_size(px(13.)).font_weight(FontWeight::BOLD).child(sort_label))
            .on_click(cx.listener(|this, _, _, cx| { this.lib.sort = this.lib.sort.next(); cx.notify(); })))
        .child(div().flex_1())
        .child(div().id("lib-grid").p_2().cursor_pointer().child(icon(if ui.grid { "lib/list" } else { "lib/grid" }).size(px(20.)).text_color(rgb(c.fg)))
            .on_click(cx.listener(|this, _, _, cx| { this.lib.grid = !this.lib.grid; cx.notify(); })));

    let body = if ui.grid {
        div().grid().grid_cols(3).gap(px(12.)).px_4().py(px(6.)).children(items.iter().map(|card| {
            let uri = card.uri.clone();
            div().id(SharedString::from(format!("lg-{}", card.uri))).flex().flex_col().min_w_0().cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
                .child(lib_cover(card, None, c))
                .child(div().pt(px(6.)).text_size(px(13.)).truncate().child(card.title.clone()))
                .child(div().text_size(px(12.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.split(" • ").next().unwrap_or("").to_string()))
        })).into_any_element()
    } else {
        div().flex().flex_col().children(items.iter().map(|card| {
            let uri = card.uri.clone();
            div().id(SharedString::from(format!("ll-{}", card.uri))).flex().items_center().gap_3().px_4().py_2().cursor_pointer().hover(|s| s.bg(rgb(c.card2)))
                .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
                .child(lib_cover(card, Some(56.), c))
                .child(div().flex_1().min_w_0().flex().flex_col()
                    .child(div().text_size(px(16.)).truncate().child(card.title.clone()))
                    .child(div().flex().items_center().gap_1()
                        .when(card.pinned, |d| d.child(icon("lib/pin").size(px(13.)).text_color(rgb(c.accent))))
                        .child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone()))))
        })).into_any_element()
    };

    div().id("library").size_full().overflow_y_scroll().pb_4()
        .child(bar).child(chips)
        .child(div().mt(px(10.)).h(px(1.)).bg(rgb(c.card2)))
        .child(tools).child(body)
        .into_any_element()
}
