// サイドメニューの「最近」と「あなたへのおすすめ新着」（Android の DrawerScreens.kt）
use crate::Root;
use crate::days::{day_label, kind_label};
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::Card;
use crate::ui::parts::{chip, cover, loading_dots, placeholder};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};

/// 見出し（戻る＋タイトル）
fn header(title: &'static str, fg: u32, cx: &mut Context<Root>) -> impl IntoElement {
    div().flex().items_center().gap_1().pr_4().py_1().flex_none()
        .child(div().id("drawer-back").size(px(40.)).flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)))
            .child(icon("back").size(px(22.)).text_color(rgb(fg))))
        .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).child(title))
}

fn row(id: String, image: AnyElement, title: &str, sub: String, c: crate::theme::Colors, uri: String, cx: &mut Context<Root>) -> AnyElement {
    div().id(SharedString::from(id)).flex().items_center().gap_3().px_4().py(px(6.)).cursor_pointer().hover(|s| s.bg(rgb(c.card2)))
        .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
        .child(image)
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(16.)).truncate().child(title.to_string()))
            .child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(sub)))
        .into_any_element()
}

pub fn recents(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let body = match &root.recents {
        None if root.failed.contains("recents") => placeholder(tr("読み込めませんでした", "Couldn't load"), c),
        None => loading_dots(c, 300.),
        Some(l) if l.is_empty() => placeholder(tr("最近再生したものはありません", "Nothing played recently"), c),
        Some(l) => {
            let (today, offset) = root.today();
            let mut rows = Vec::new();
            let mut last = String::new();
            for r in l {
                let day = day_label(r.at, today, offset);
                if day != last {
                    rows.push(div().pl_4().pt(px(20.)).pb_2().text_size(px(18.)).font_weight(FontWeight::BOLD).child(day.clone()).into_any_element());
                    last = day;
                }
                let round = r.round || r.uri.starts_with("spotify:artist:");
                let image = if r.uri.contains(":collection") {
                    div().size(px(56.)).flex_none().rounded(px(4.)).bg(rgb(0x5038A0)).flex().items_center().justify_center().text_size(px(22.)).child("♥").into_any_element()
                } else { cover(&r.image, 56., round, c) };
                let sub = if r.artist.is_empty() { kind_label(&r.uri).to_string() } else { format!("{} • {}", kind_label(&r.uri), r.artist) };
                rows.push(row(format!("recent-{}", r.uri), image, &r.title, sub, c, r.uri.clone(), cx));
            }
            div().id("recents-scroll").flex_1().min_h_0().overflow_y_scroll().pb(px(40.)).children(rows).into_any_element()
        }
    };
    div().size_full().flex().flex_col().bg(rgb(c.bg)).child(header(tr("最近", "Recents"), c.fg, cx)).child(body).into_any_element()
}

pub fn whats_new(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let chips = [("", tr("すべて", "All")), ("music", tr("音楽", "Music")), ("podcast", tr("ポッドキャスト", "Podcasts"))].map(|(k, label)| {
        chip(SharedString::from(format!("news-{k}")), label, root.news_type == k, c)
            .on_click(cx.listener(move |this, _, _, cx| this.load_news(k, cx)))
    });
    let key = format!("news:{}", root.news_type);
    let body = match root.news.get(root.news_type) {
        None if root.failed.contains(&key) => placeholder(tr("読み込めませんでした", "Couldn't load"), c),
        None => loading_dots(c, 300.),
        Some(l) if l.is_empty() => placeholder(tr("フォロー中のアーティストや番組の新着はまだありません", "No new releases from artists and shows you follow yet"), c),
        // shortcut: 1 行の並び。Task 13 でフィードのカード（feed_card）に替える
        Some(l) => div().id("news-scroll").flex_1().min_h_0().overflow_y_scroll().pb(px(40.))
            .children(l.iter().map(|card: &Card| row(format!("news-{}", card.uri), cover(&card.image, 56., card.round, c), &card.title, card.subtitle.clone(), c, card.uri.clone(), cx)))
            .into_any_element(),
    };
    div().size_full().flex().flex_col().bg(rgb(c.bg))
        .child(header(tr("あなたへのおすすめ新着", "What's new"), c.fg, cx))
        .child(div().flex().gap_2().px_4().py_1().children(chips))
        .child(body).into_any_element()
}
