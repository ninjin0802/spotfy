// ホーム（Android の HomeScreen.kt）。チップ・ショートカット・棚
use crate::Root;
use crate::i18n::tr;
use crate::model::{Chip, HomeFeed};
use crate::ui::parts::{chip, cover, feed_card, loading_dots, placeholder, shelf_row};
use gpui::{AnyElement, Context, ElementId, FontWeight, SharedString, div, prelude::*, px, rgb};

/// フォロー中のポッドキャストのチップ（このときは「最新エピソード」）
pub const PODCAST_FOLLOW: &str = "podcasts-following-chip";

/// チップを押したあとの facet。もう一度押したら親に戻る（上の段なら「すべて」）
pub fn next_facet(chips: &[Chip], current: &str, pressed: &str) -> String {
    if pressed != current { return pressed.to_string(); }
    chips.iter().find(|c| c.sub.iter().any(|s| s.id == pressed)).map(|p| p.id.clone()).unwrap_or_default()
}

pub fn home(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let base = root.home.as_ref();
    let chips = base.map(|h| h.chips.clone()).unwrap_or_default();
    let feed = if root.facet.is_empty() { base } else { root.feeds.get(&root.facet) };
    let failed = root.failed.contains(&format!("home:{}", root.facet));

    // 上の帯：「すべて」とチップ。選んだチップの右に、その下の段（sub）がつながる
    let parent = chips.iter().find(|ch| ch.id == root.facet || ch.sub.iter().any(|s| s.id == root.facet));
    let mut bar = vec![chip("chip-all", tr("すべて", "All"), root.facet.is_empty(), c).on_click(cx.listener(|this, _, _, cx| this.set_facet("", cx))).into_any_element()];
    for ch in &chips {
        let id = ch.id.clone();
        let chosen = parent.is_some_and(|p| p.id == ch.id);
        bar.push(chip(ElementId::from(SharedString::from(format!("chip-{}", ch.id))), &ch.label, chosen, c)
            .on_click(cx.listener(move |this, _, _, cx| { let f = next_facet(&this.home.as_ref().map(|h| h.chips.clone()).unwrap_or_default(), &this.facet, &id); this.set_facet(&f, cx) })).into_any_element());
        if chosen {
            for sub in &ch.sub {
                let id = sub.id.clone();
                bar.push(chip(ElementId::from(SharedString::from(format!("chip-{}", sub.id))), &sub.label, root.facet == sub.id, c)
                    .on_click(cx.listener(move |this, _, _, cx| { let f = next_facet(&this.home.as_ref().map(|h| h.chips.clone()).unwrap_or_default(), &this.facet, &id); this.set_facet(&f, cx) })).into_any_element());
            }
        }
    }
    let header = div().flex().gap_2().px_4().py_3().flex_wrap().children(bar);

    let body: AnyElement = match feed {
        Some(h) => feed_body(h, &root.facet, root, cx),
        None if failed => placeholder(tr("読み込めませんでした", "Couldn't load"), c),
        None => loading_dots(c, 300.),
    };
    if c.glass {
        // Glass（Apple Music）には絞り込みが無い
        return div().id("home-scroll").size_full().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot()).child(super::glass::title(tr("ホーム", "Home"), None)).child(body).into_any_element();
    }
    div().size_full().flex().flex_col().child(header)
        .child(div().id("home-scroll").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().pb(px(170.)).child(body))
        .into_any_element()
}

fn feed_body(h: &HomeFeed, facet: &str, root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    // ショートカット：2 列、高さ 48、画像 48
    let shortcuts = h.shortcuts.chunks(2).enumerate().map(|(r, pair)| {
        div().flex().gap_2().children(pair.iter().enumerate().map(|(i, card)| {
            let uri = card.uri.clone();
            div().id(ElementId::from(SharedString::from(format!("sc-{r}-{i}")))).flex_1().min_w_0().h(px(48.)).flex().items_center().gap_2().rounded(px(4.)).overflow_hidden().bg(rgb(c.card2)).cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
                .child(cover(&card.image, 48., false, c))
                .child(div().pr_2().text_size(px(13.)).font_weight(FontWeight::BOLD).line_clamp(2).child(card.title.clone()))
        }))
    });
    let top = if !c.glass { div().flex().flex_col().gap_2().px_4().children(shortcuts).into_any_element() }
        else if h.shortcuts.is_empty() { div().into_any_element() } else { super::glass::picks(&h.shortcuts, root, cx) };
    let headline = if facet == PODCAST_FOLLOW { Some(tr("最新エピソード", "New episodes")) }
        else if h.shelves.first().is_some_and(|s| s.feed && s.title.is_empty()) { Some(tr("最新リリース", "New releases")) } else { None };
    let empty = h.empty_podcasts.then(|| {
        div().mx_4().mt_4().p_4().rounded(px(10.)).bg(rgb(c.surface)).flex().flex_col().gap_2()
            .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).child(tr("フォローしているポッドキャストはありません", "You don't follow any podcasts")))
            .child(div().text_size(px(14.)).text_color(rgb(c.sub)).child(tr("お気に入りをフォローして、最新情報を逃さずチェックしましょう。", "Follow your favorites to keep up with new episodes.")))
            .child(div().id("browse-podcasts").mt_2().self_start().px_4().py_2().rounded_full().bg(rgb(c.fg)).text_color(rgb(c.bg)).font_weight(FontWeight::BOLD).cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.select(crate::nav::Tab::Search, cx)))
                .child(tr("ポッドキャストをブラウズ", "Browse podcasts")))
    });
    let shows = (!h.shows.is_empty()).then(|| {
        div().id("shows").flex().gap_2().px_4().mt_4().overflow_x_scroll().restrict_scroll_to_axis()
            .children(h.shows.iter().enumerate().map(|(i, card)| {
                let uri = card.uri.clone();
                div().id(("show", i)).flex_none().rounded(px(6.)).overflow_hidden().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx))).child(cover(&card.image, 100., false, c))
            }))
            .child(div().id("show-add").size(px(100.)).flex_none().rounded(px(6.)).bg(rgb(c.card2)).flex().items_center().justify_center().text_size(px(32.)).cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.select(crate::nav::Tab::Search, cx))).child("+"))
    });
    div().flex().flex_col()
        .child(top)
        .when_some(headline, |d, t| d.child(div().px_4().mt_6().text_size(px(22.)).font_weight(FontWeight::BOLD).child(t)))
        .when_some(empty, |d, e| d.child(e))
        .when_some(shows, |d, s| d.child(s))
        .children(h.shelves.iter().enumerate().map(|(i, s)| {
            let key = format!("home-{facet}-{i}");
            match s.items.first() { Some(card) if s.feed => feed_card(&key, card, &s.title, root, cx), _ if c.glass => super::glass::shelf(&key, s, c, cx), _ => shelf_row(&key, s, c, cx) }
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chips() -> Vec<Chip> {
        vec![
            Chip { id: "music".into(), label: "音楽".into(), sub: vec![] },
            Chip { id: "podcasts".into(), label: "ポッドキャスト".into(), sub: vec![Chip { id: PODCAST_FOLLOW.into(), label: "フォロー中".into(), sub: vec![] }] },
        ]
    }

    #[test]
    fn facet_select_and_back() {
        let c = chips();
        assert_eq!(next_facet(&c, "", "music"), "music");
        assert_eq!(next_facet(&c, "music", "music"), "");
        assert_eq!(next_facet(&c, "podcasts", PODCAST_FOLLOW), PODCAST_FOLLOW);
        assert_eq!(next_facet(&c, PODCAST_FOLLOW, PODCAST_FOLLOW), "podcasts");
        assert_eq!(next_facet(&c, "music", ""), "");
    }
}
