// 歌詞のカード（全画面プレーヤーの下）と、歌詞の全画面（Android の Player.kt の PlayerExtras・LyricsScreen）
use crate::Root;
use crate::bridge::PlayerState;
use crate::i18n::tr;
use crate::icons::icon;
use crate::lyrics::{Lyrics, lyrics_bg, lyrics_line};
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb, rgba};

/// 行の色：いまの行は白、過ぎた行は白 70%、先の行は黒 55%。同期していなければ全部白
fn line_color(l: &Lyrics, i: usize, cur: Option<usize>) -> gpui::Rgba {
    match cur {
        _ if !l.synced => rgb(0xFFFFFF),
        Some(c) if i == c => rgb(0xFFFFFF),
        Some(c) if i < c => rgba(0xFFFFFFB3),
        _ => rgba(0x0000008C),
    }
}

/// 全画面プレーヤーの下の「歌詞」のカード（いまの行の 1 つ前から 6 行）
pub fn card(root: &Root, s: &PlayerState, cx: &mut Context<Root>) -> Option<AnyElement> {
    let l = root.lyrics_for(&s.uri).filter(|l| !l.lines.is_empty())?;
    let cur = lyrics_line(l, s.position_now() as u64);
    let start = cur.unwrap_or(0).saturating_sub(1);
    let lines = l.lines.iter().enumerate().skip(start).take(6).map(|(i, (_, w))| {
        div().py(px(3.)).text_size(px(20.)).line_height(px(26.)).font_weight(FontWeight::BOLD).text_color(line_color(l, i, cur)).child(w.clone())
    });
    Some(div().id("lyrics-card").w_full().rounded(px(10.)).p_4().cursor_pointer().bg(rgb(lyrics_bg(Some(l), root.art_of(&s.image))))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.colors.glass { this.set_pane(1, cx); return; }
            this.lyrics_open = true; this.lyrics_shown.set(None); cx.notify();
        }))
        .child(div().pb_3().text_size(px(16.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).child(tr("歌詞", "Lyrics")))
        .children(lines).into_any_element())
}

/// 歌詞の全画面。いまの行が上から 3 行目に来るよう送る
pub fn full(root: &Root, s: &PlayerState, cx: &mut Context<Root>) -> AnyElement {
    let l = root.lyrics_for(&s.uri);
    let cur = l.and_then(|l| lyrics_line(l, s.position_now() as u64));
    if cur.is_some() && root.lyrics_shown.get() != cur {
        root.lyrics_shown.set(cur);
        root.lyrics_scroll.scroll_to_top_of_item(cur.unwrap_or(0).saturating_sub(2));
    }
    let lines: Vec<AnyElement> = match l {
        Some(l) if !l.lines.is_empty() => l.lines.iter().enumerate().map(|(i, (_, w))| {
            div().py(px(6.)).text_size(px(26.)).line_height(px(34.)).font_weight(FontWeight::BOLD).text_color(line_color(l, i, cur)).child(w.clone()).into_any_element()
        }).collect(),
        _ => vec![div().text_size(px(16.)).text_color(rgb(0xFFFFFF)).child(tr("この曲の歌詞はありません", "No lyrics for this song")).into_any_element()],
    };
    div().absolute().inset_0().occlude().flex().flex_col().bg(rgb(lyrics_bg(l, root.art_of(&s.image))))
        .child(div().flex().items_center().p_2()
            .child(div().id("lyrics-close").size(px(40.)).flex().items_center().justify_center().cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| { this.lyrics_open = false; cx.notify(); }))
                .child(icon("down").size(px(26.)).text_color(rgb(0xFFFFFF))))
            .child(div().flex_1().min_w_0().flex().flex_col().items_center()
                .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).truncate().child(s.title.clone()))
                .child(div().text_size(px(12.)).text_color(rgba(0xFFFFFFCC)).truncate().child(s.artist.clone())))
            .child(div().w(px(40.))))
        .child(div().id("lyrics-scroll").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&root.lyrics_scroll).px(px(24.)).py(px(24.)).children(lines))
        .into_any_element()
}
