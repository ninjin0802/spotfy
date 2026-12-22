// 窓の下のミニプレーヤー（Android の Player.kt の MiniPlayer）。押すと全画面プレーヤー
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::ui::parts::cover;
use gpui::{ClickEvent, Context, FontWeight, div, prelude::*, px, relative, rgb};

pub fn mini_player(root: &Root, cx: &mut Context<Root>) -> impl IntoElement {
    let c = root.colors;
    let s = root.state.as_ref().filter(|s| s.has);
    let (title, image) = match s {
        Some(s) => (if s.artist.is_empty() { s.title.clone() } else { format!("{} • {}", s.title, s.artist) }, s.image.clone()),
        None => ((if root.ready { tr("再生していません", "Nothing playing") } else { tr("読み込み中…", "Loading…") }).to_string(), String::new()),
    };
    let device = s.map(|s| s.device.clone()).filter(|d| !d.is_empty());
    let (playing, liked) = (s.is_some_and(|s| s.playing), s.is_some_and(|s| s.liked));
    let progress = s.filter(|s| s.dur > 0.0).map(|s| (s.position_now() / s.dur).clamp(0.0, 1.0) as f32).unwrap_or(0.0);
    let btn = |id: &'static str, name: &'static str, size: f32, color: u32| div().id(id).size(px(40.)).flex().items_center().justify_center().rounded_full().cursor_pointer().child(icon(name).size(px(size)).text_color(rgb(color)));
    let (track, sub) = if c.glass { (c.hairline(), rgb(c.sub)) } else { (rgb(0x4D4D4D), rgb(0xCCCCCC)) };
    div().when(c.glass, |d| d.bg(c.panel()).border_t_1().border_color(c.hairline()).pt_2()).px_2().pb_2().child(
        div().id("mini").relative().h(px(56.)).rounded(px(6.)).overflow_hidden().when(!c.glass, |d| d.bg(rgb(c.surface))).flex().items_center().gap_2().px_2().cursor_pointer()
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| { if this.state.as_ref().is_some_and(|s| s.has) { this.nav.open_player(); cx.notify(); } }))
            .child(cover(&image, 40., false, c))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).truncate().child(title))
                .child(match device {
                    Some(d) => div().text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(rgb(c.accent)).truncate().child(d),
                    None => div().text_size(px(12.)).text_color(sub).child(tr("この Mac", "This Mac")),
                }))
            .children(crate::ui::volume::volume(root, "mini-volume", rgb(c.fg), cx).map(|d| d.w(px(130.)).flex_none()))
            .child(btn("mini-device", "device", 24., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.open_sheet(crate::ui::sheet::Sheet::Devices, cx); })))
            .child(btn("mini-like", if liked { "check" } else { "add" }, 24., if liked { c.accent } else { c.fg }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.toggle_like(cx); })))
            .child(btn("mini-prev", "prev", 22., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.simple("prev", cx); })))
            .child(btn("mini-play", if playing { "pause" } else { "play" }, 26., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.toggle_play(cx); })))
            .child(btn("mini-next", "next", 22., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.simple("next", cx); })))
            .child(div().absolute().left_0().right_0().bottom_0().h(px(2.)).bg(track).child(div().h_full().w(relative(progress)).bg(rgb(c.fg)))),
    )
}
