// ページ（Android の Screens.kt の PageScreen）。アルバム・プレイリスト・アーティスト・ジャンル・お気に入りの曲
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::Page;
use crate::ui::parts::{cover, hex, loading_dots, placeholder, shelf_row, track_row};
use gpui::{AnyElement, Context, FontWeight, ObjectFit, SharedString, div, img, linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba};

/// 上の帯に色を付け、タイトルを出す深さ
const BAR_AT: f32 = 400.;

pub fn page(root: &Root, uri: &str, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let Some(p) = root.pages.peek(uri) else {
        let body = if root.failed.contains(uri) { placeholder(tr("読み込めませんでした", "Couldn't load"), c) } else { loading_dots(c, 300.) };
        return div().size_full().relative().child(body).child(top_bar(root, None, cx)).into_any_element();
    };
    let scrolled = -f32::from(root.page_scroll.offset().y) > BAR_AT;
    div().size_full().relative()
        .child(div().id("page-scroll").size_full().overflow_y_scroll().track_scroll(&root.page_scroll)
            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
            .child(header(root, p, cx))
            .child(actions(root, p, cx))
            .child(tracks(root, p, cx))
            .children(p.shelves.iter().enumerate().map(|(i, s)| shelf_row(&format!("pg-{i}"), s, c, cx)))
            .child(div().h(px(170.))))
        .child(top_bar(root, scrolled.then_some(p.title.as_str()), cx))
        .into_any_element()
}

/// 高さ 52、戻る 40（#66000000 の円）。深く流したら Surface にしてタイトル 16
fn top_bar(root: &Root, title: Option<&str>, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    div().absolute().top_0().left_0().right_0().h(px(52.)).flex().items_center().gap_3().px_2()
        .when(title.is_some(), |d| d.bg(rgb(c.surface)))
        .child(div().id("page-back").size(px(40.)).rounded_full().bg(rgba(0x00000066)).flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| { this.nav.back(); cx.notify(); }))
            .child(icon("back").size(px(24.)).text_color(rgb(c.fg))))
        .when_some(title, |d, t| d.child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).truncate().child(t.to_string())))
        .into_any_element()
}

fn header(root: &Root, p: &Page, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let fade = |top: u32| linear_gradient(180., linear_color_stop(rgb(top), 0.), linear_color_stop(rgb(c.bg), 1.));
    if p.kind == "genre" {
        let top = hex(&p.subtitle).unwrap_or(c.surface);
        return div().w_full().h(px(220.)).flex().items_end().px_4().pb_4().bg(fade(top))
            .child(div().text_size(px(32.)).font_weight(FontWeight::BLACK).child(p.title.clone())).into_any_element();
    }
    if p.kind == "artist" && p.header && !p.image.is_empty() {
        return div().w_full().h(px(340.)).relative().overflow_hidden()
            .child(img(SharedString::from(p.image.clone())).size_full().object_fit(ObjectFit::Cover))
            .child(div().absolute().inset_0().bg(linear_gradient(180., linear_color_stop(rgba(0x00000000), 0.4), linear_color_stop(rgba(0x000000CC), 1.))))
            .child(div().absolute().left_4().bottom_4().text_size(px(44.)).font_weight(FontWeight::BLACK).child(p.title.clone()))
            .into_any_element();
    }
    let artist_uri = p.artist_uri.clone();
    div().w_full().flex().flex_col().items_center().pt(px(64.)).px_4().gap_2().bg(fade(root.art_of(&p.image)))
        .child(cover(&p.image, 240., p.round, c))
        .child(div().self_start().mt_3().text_size(px(24.)).font_weight(FontWeight::BOLD).child(p.title.clone()))
        .when(!p.description.is_empty(), |d| d.child(div().self_start().text_size(px(13.)).text_color(rgb(c.sub)).line_clamp(2).child(p.description.clone())))
        .when(!p.artist.is_empty(), |d| d.child(div().id("page-artist").self_start().text_size(px(13.)).font_weight(FontWeight::BOLD).cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| if !artist_uri.is_empty() { this.open(&artist_uri, cx) }))
            .child(p.artist.clone())))
        .into_any_element()
}

fn actions(root: &Root, p: &Page, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let playing_here = root.state.as_ref().is_some_and(|s| s.context_uri == p.uri && s.playing);
    let collection = p.uri.contains(":collection");
    let (uri, saved) = (p.uri.clone(), p.saved);
    let follow = if p.kind == "artist" {
        Some(div().id("page-follow").px_4().py(px(6.)).rounded_full().border_1().border_color(rgb(c.sub)).text_size(px(13.)).font_weight(FontWeight::BOLD).cursor_pointer()
            .child(if saved { tr("フォロー中", "Following") } else { tr("フォローする", "Follow") }).into_any_element())
    } else if !collection {
        Some(div().id("page-follow").cursor_pointer().child(icon(if saved { "check" } else { "add" }).size(px(28.)).text_color(rgb(if saved { c.accent } else { c.sub }))).into_any_element())
    } else { None };
    let first = p.tracks.first().map(|t| t.uri.clone());
    let target = crate::ui::menu::MenuTarget::Page { uri: p.uri.clone(), title: p.title.clone(), subtitle: p.subtitle.clone(), image: p.image.clone(), artist_uri: p.artist_uri.clone(), artist: p.artist.clone() };
    let play_uri = p.uri.clone();
    div().flex().items_center().gap_4().px_4().py_3()
        .when_some(follow, |d, f| d.child(div().id("follow-wrap").on_click(cx.listener(move |this, _, _, cx| {
            let u = uri.clone();
            this.run(crate::api::follow(&this.bridge, &u, !saved), "follow", cx, move |this, _, _| this.pages.update(&u, |p| p.saved = !saved));
        })).child(f)))
        .child(div().id("page-more").cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_menu(target.clone(), cx))).child(icon("more").size(px(24.)).text_color(rgb(c.sub))))
        .child(div().flex_1())
        .child(div().id("page-play").size(px(54.)).rounded_full().bg(rgb(c.accent)).flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                if playing_here { let p = this.state.as_ref().is_some_and(|s| s.playing); this.run(crate::api::toggle(&this.bridge, p), "toggle", cx, |_, _, _| {}); }
                else if collection { this.run(crate::api::play(&this.bridge, &play_uri, first.as_deref()), "play", cx, |_, _, _| {}); }
                else { this.run(crate::api::play(&this.bridge, &play_uri, None), "play", cx, |_, _, _| {}); }
            }))
            .child(icon(if playing_here { "pause" } else { "play" }).size(px(26.)).text_color(rgb(c.on_accent))))
        .into_any_element()
}

fn tracks(root: &Root, p: &Page, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let now = root.state.as_ref().map(|s| s.uri.clone()).unwrap_or_default();
    let artist = p.kind == "artist";
    let liked = (p.uri == "spotify:collection:tracks").then_some(true);
    div().flex().flex_col()
        .when(artist && !p.tracks.is_empty(), |d| d.child(div().px_4().mt_2().mb_2().text_size(px(20.)).font_weight(FontWeight::BOLD).child(tr("人気曲", "Popular"))))
        .children(p.tracks.iter().enumerate().map(|(i, t)| {
            let (page, track) = (p.uri.clone(), t.uri.clone());
            track_row(&format!("tr-{i}"), t, artist.then_some(i), t.uri == now, liked, c, move |this, cx| {
                let f = if artist { crate::api::play(&this.bridge, &track, None) } else { crate::api::play(&this.bridge, &page, Some(&track)) };
                this.run(f, "play", cx, |_, _, _| {});
            }, cx)
        }))
        .into_any_element()
}
