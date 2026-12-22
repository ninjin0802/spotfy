// Glass の全画面プレーヤー（Android の Glass.kt の GlassPlayerMain）。流れる背景の上に、ジャケット・歌詞・キューの 3 つの面
use crate::Root;
use crate::bridge::PlayerState;
use crate::i18n::{is_ja, tr};
use crate::icons::icon;
use crate::lyrics::lyrics_line;
use crate::model::device_icon;
use crate::ui::glass::art;
use crate::ui::parts::fmt_time;
use crate::ui::player::{seek_area, seek_track};
use gpui::{AnyElement, BoxShadow, Context, FontWeight, Pixels, SharedString, Size, Stateful, div, point, prelude::*, px, relative, rgb, rgba};
use std::f32::consts::TAU;

const WHITE: u32 = 0xFFFFFF;

/// 流れる丸 i の真ん中（窓に対する割合）。t は 0〜1 で 1 周し、速さが整数倍なので必ず元の位置に戻る
fn flow_pos(i: usize, t: f32) -> (f32, f32) {
    let n = i as f32;
    (0.5 + 0.4 * (TAU * t * (n + 1.) + n * 1.7).sin(), 0.5 + 0.35 * (TAU * t * (4. - n) + n * 2.3).cos())
}

/// ジャケットの 4 色の大きなぼんやりした丸。gpui に円のグラデーションは無いので、ぼかした影で描く
fn flow(colors: [u32; 4], t: f32, size: Size<Pixels>) -> impl IntoElement {
    let (w, h) = (f32::from(size.width), f32::from(size.height));
    let r = w.max(h) * 0.3;
    div().absolute().inset_0().overflow_hidden().children(colors.into_iter().enumerate().map(move |(i, color)| {
        let (x, y) = flow_pos(i, t);
        div().absolute().left(px(w * x - r)).top(px(h * y - r)).size(px(r * 2.)).rounded_full()
            .shadow(vec![BoxShadow { color: rgb(color).into(), offset: point(px(0.), px(0.)), blur_radius: px(r * 0.45), spread_radius: px(0.), inset: false }])
    }))
}

fn button(id: &'static str, name: &'static str, size: f32, area: f32, color: u32) -> Stateful<gpui::Div> {
    div().id(id).size(px(area)).flex_none().rounded_full().flex().items_center().justify_center().cursor_pointer().child(icon(name).size(px(size)).text_color(rgba(color)))
}

/// 歌詞・キューのボタン。出ているときは白い丸の上に
fn pane_button(id: &'static str, name: &'static str, on: bool) -> Stateful<gpui::Div> {
    button(id, name, 22., 40., if on { 0x000000BF } else { 0xFFFFFFB3 }).when(on, |d| d.bg(rgba(0xFFFFFFE6)))
}

pub fn main(root: &Root, s: &PlayerState, size: Size<Pixels>, cx: &mut Context<Root>) -> AnyElement {
    let arts = root.arts_of(&s.image);
    let (pane, h) = (root.nav.pane, f32::from(size.height));
    let actions = div().flex().flex_none().gap_3().pl_2()
        .child(button("pl-like", if s.liked { "starFill" } else { "star" }, 17., 32., 0xFFFFFFFF).bg(rgba(0xFFFFFF24)).on_click(cx.listener(|this, _, _, cx| this.toggle_like(cx))))
        .child(button("pl-more", "more", 18., 32., 0xFFFFFFFF).bg(rgba(0xFFFFFF24)).on_click(cx.listener(|this, _, _, cx| this.player_menu(cx))));
    let names = |title: f32, artist: f32| div().flex_1().min_w_0().flex().flex_col()
        .child(div().text_size(px(title)).font_weight(FontWeight::SEMIBOLD).truncate().child(s.title.clone()))
        .child(div().text_size(px(artist)).text_color(rgba(0xFFFFFF99)).truncate().child(s.artist.clone()));
    let c = crate::theme::glass(false);
    let top: AnyElement = if pane == 0 {
        // 止まっているあいだは小さく（Android と同じ 0.82）
        let side = (h - 385.).clamp(140., 460.) * if s.playing { 1. } else { 0.82 };
        div().flex_1().min_h_0().flex().flex_col()
            .child(div().flex_1().min_h_0().flex().items_center().justify_center().child(art(&s.image, Some(side), 14., false, c).shadow_2xl()))
            .child(div().flex().items_center().child(names(21., 19.)).child(actions))
            .into_any_element()
    } else {
        div().flex_1().min_h_0().flex().flex_col()
            .child(div().pt_1().pb_2().flex().items_center()
                .child(div().id("pl-small").cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.set_pane(0, cx))).child(art(&s.image, Some(64.), 8., false, c).shadow_md()))
                .child(names(17., 15.).pl(px(14.))).child(actions))
            .child(if pane == 1 { lyrics(root, s) } else { queue(root, s, cx) })
            .into_any_element()
    };
    let dur = s.dur.max(0.) as u64;
    let shown = root.seek.shown_ms(s).min(dur);
    let frac = if dur > 0 { shown as f32 / dur as f32 } else { 0. };
    let thick = if root.seek.dragging.is_some() { 10. } else { 6. };
    let time = |t: String| div().text_size(px(12.)).text_color(rgba(0xFFFFFF8C)).child(t);
    let device = if s.device.is_empty() { "dev/computer" } else { device_icon(&s.device_type) };
    let body = div().relative().size_full().max_w(px(520.)).px(px(28.)).flex().flex_col()
        // 上のつまみ（押すと閉じる）
        .child(div().id("pl-close").w_full().mt_2().h(px(28.)).flex_none().flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| { this.nav.player_open = false; cx.notify(); }))
            .child(div().w(px(40.)).h(px(5.)).rounded_full().bg(rgba(0xFFFFFF73))))
        .child(top)
        .child(seek_track(root, 24., cx).mt(px(14.)).child(div().w_full().h(px(thick)).rounded_full().bg(rgba(0xFFFFFF40)).child(div().h_full().w(relative(frac)).rounded_full().bg(rgba(0xFFFFFFD9)))))
        .child(div().flex().justify_between().child(time(fmt_time(shown))).child(time(format!("-{}", fmt_time(dur - shown)))))
        .child(div().py_2().flex().items_center().justify_around()
            .child(button("pl-prev", "prev", 32., 64., 0xFFFFFFFF).on_click(cx.listener(|this, _, _, cx| this.simple("prev", cx))))
            .child(button("pl-play", if s.playing { "pause" } else { "play" }, 42., 80., 0xFFFFFFFF).on_click(cx.listener(|this, _, _, cx| this.toggle_play(cx))))
            .child(button("pl-next", "next", 32., 64., 0xFFFFFFFF).on_click(cx.listener(|this, _, _, cx| this.simple("next", cx)))))
        .children(crate::ui::volume::volume(root, "pl-volume", rgba(0xFFFFFFD9), cx).map(|d| d.w_full().pb_2()))
        .child(div().pb_4().flex().items_center().justify_between()
            .child(pane_button("pl-lyrics", "lyrics", pane == 1).on_click(cx.listener(|this, _, _, cx| this.set_pane(1, cx))))
            .child(button("pl-device", device, 24., 48., if s.device.is_empty() { 0xFFFFFFB3 } else { c.accent << 8 | 0xFF }).on_click(cx.listener(|this, _, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Devices, cx))))
            .child(pane_button("pl-queue", "queue", pane == 2).on_click(cx.listener(|this, _, _, cx| this.set_pane(2, cx)))));
    seek_area(div(), cx).w_full().h(size.height).flex_none().relative().overflow_hidden().flex().justify_center().bg(rgb(arts.main)).text_color(rgb(WHITE))
        .child(flow(arts.flow, root.flow, size))
        .child(div().absolute().inset_0().bg(rgba(0x0000001F)))
        .child(body)
        .into_any_element()
}

/// 歌詞の面。いまの行は白、ほかは 35%。いまの行の 1 つ前が一番上に来るよう送る
fn lyrics(root: &Root, s: &PlayerState) -> AnyElement {
    let l = root.lyrics_for(&s.uri);
    let cur = l.and_then(|l| lyrics_line(l, s.position_now() as u64));
    if cur.is_some() && root.lyrics_shown.get() != cur {
        root.lyrics_shown.set(cur);
        root.lyrics_scroll.scroll_to_top_of_item(cur.unwrap_or(0).saturating_sub(1));
    }
    let lines: Vec<AnyElement> = match l {
        Some(l) if !l.lines.is_empty() => l.lines.iter().enumerate().map(|(i, (_, w))| {
            let on = !l.synced || cur == Some(i);
            div().py(px(9.)).text_size(px(28.)).line_height(px(35.)).font_weight(FontWeight::BOLD).text_color(rgba(if on { 0xFFFFFFFF } else { 0xFFFFFF59 })).child(w.clone()).into_any_element()
        }).collect(),
        Some(_) => vec![div().pt_6().text_size(px(17.)).text_color(rgba(0xFFFFFFB3)).child(tr("この曲の歌詞はありません", "No lyrics for this song")).into_any_element()],
        None => vec![],
    };
    div().id("lyrics-pane").flex_1().min_h_0().w_full().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&root.lyrics_scroll).children(lines).into_any_element()
}

/// シャッフル・リピートの四角いボタン（入っているときは白地）
fn toggle(id: &'static str, name: &'static str, on: bool, badge: bool) -> Stateful<gpui::Div> {
    div().id(id).w(px(46.)).h(px(32.)).flex_none().relative().rounded(px(10.)).bg(rgba(if on { 0xFFFFFFE6 } else { 0xFFFFFF24 })).flex().items_center().justify_center().cursor_pointer()
        .child(icon(name).size(px(18.)).text_color(rgba(if on { 0x000000BF } else { 0xFFFFFFFF })))
        .when(badge, |d| d.child(div().absolute().top(px(2.)).right(px(6.)).text_size(px(9.)).font_weight(FontWeight::BOLD).text_color(rgba(0x000000BF)).child("1")))
}

/// 「次に再生」の面。押すとその曲へ
fn queue(root: &Root, s: &PlayerState, cx: &mut Context<Root>) -> AnyElement {
    let q = root.queue.as_ref();
    let from = q.map(|q| q.context.clone()).filter(|t| !t.is_empty());
    let rows = q.into_iter().flat_map(|q| q.queued.iter().chain(&q.next)).enumerate().map(|(i, it)| {
        let item = it.clone();
        div().id(("gq", i)).w_full().py(px(6.)).rounded(px(8.)).flex().items_center().gap_3().cursor_pointer().hover(|s| s.bg(rgba(0xFFFFFF14)))
            .on_click(cx.listener(move |this, _, _, cx| this.queue_skip(&item, cx)))
            .child(art(&it.image, Some(46.), 6., false, crate::theme::glass(false)))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(15.)).truncate().child(it.title.clone()))
                .child(div().text_size(px(13.)).text_color(rgba(0xFFFFFF99)).truncate().child(it.artist.clone())))
    }).collect::<Vec<_>>();
    div().flex_1().min_h_0().w_full().flex().flex_col()
        .child(div().py(px(6.)).flex().items_center().gap(px(10.))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).child(tr("次に再生", "Playing Next")))
                .children(from.map(|t| div().text_size(px(13.)).text_color(rgba(0xFFFFFF99)).truncate().child(SharedString::from(if is_ja() { format!("再生元：{t}") } else { format!("From {t}") })))))
            .child(toggle("gq-shuffle", "shuffle", s.shuffle, false).on_click(cx.listener(|this, _, _, cx| this.toggle_shuffle(cx))))
            .child(toggle("gq-repeat", "repeat", s.repeat > 0, s.repeat == 2).on_click(cx.listener(|this, _, _, cx| this.cycle_repeat(cx))))
            .child(toggle("gq-timer", "q/timer", root.timer_minutes_left().is_some(), false).on_click(cx.listener(|this, _, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Timer, cx)))))
        .child(div().id("queue-pane").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().pt(px(6.)).children(rows))
        .into_any_element()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_loops() {
        for i in 0..4 {
            let ((x0, y0), (x1, y1)) = (flow_pos(i, 0.), flow_pos(i, 1.));
            assert!((x0 - x1).abs() < 1e-4 && (y0 - y1).abs() < 1e-4, "1 周で元の位置に戻る {i}");
            for n in 0..50 {
                let (x, y) = flow_pos(i, n as f32 / 50.);
                assert!((0.099..=0.901).contains(&x) && (0.149..=0.851).contains(&y), "{i} {x} {y}");
            }
        }
        assert_ne!(flow_pos(0, 0.3), flow_pos(1, 0.3));
    }
}
