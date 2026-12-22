// 音量バー（Android の Glass.kt の GlassVolume）。この Mac で鳴らす音量だけを変える
use crate::Root;
use crate::icons::icon;
use crate::ui::player::frac;
use gpui::{Bounds, Context, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Rgba, canvas, div, prelude::*, px, relative, rgba};
use std::cell::Cell;
use std::rc::Rc;

/// つかんでいるあいだの、つかんだ線の場所と今の値
pub type Drag = (Bounds<Pixels>, f32);

/// ほかのデバイスで再生しているときは、この Mac の音量を変えても意味がないので出さない（Android と同じ）
pub fn volume(root: &Root, id: &'static str, color: Rgba, cx: &mut Context<Root>) -> Option<gpui::Stateful<gpui::Div>> {
    if root.state.as_ref().is_some_and(|s| !s.device.is_empty()) { return None; }
    let v = root.volume();
    let thick = if root.volume_drag.is_some() { 8. } else { 5. };
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let (put, me) = (bounds.clone(), cx.entity());
    let track = div().id(id).flex_1().min_w_0().h(px(24.)).flex().items_center().relative().cursor_pointer()
        .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
            // ミニプレーヤーを押したことにしない
            cx.stop_propagation();
            let b = bounds.get();
            this.volume_move((b, frac(b, e.position.x)), cx);
        }))
        // 線の外へ出ても、窓のどこで離しても、つかんだまま追いかける
        .child(canvas(move |b, _, _| put.set(b), move |_, _, window, _| {
            let up = me.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture { return; }
                me.update(cx, |this, cx| {
                    let Some((b, _)) = this.volume_drag else { return };
                    if e.pressed_button == Some(MouseButton::Left) { this.volume_move((b, frac(b, e.position.x)), cx) } else { this.volume_release(cx) }
                });
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture { up.update(cx, |this, cx| this.volume_release(cx)) });
        }).absolute().size_full())
        .child(div().w_full().h(px(thick)).rounded_full().overflow_hidden().bg(rgba(0x80808066)).child(div().h_full().w(relative(v)).rounded_full().bg(color)));
    let dim = Rgba { a: 0.6, ..color };
    Some(div().id((id, 1usize)).flex().items_center().gap(px(8.))
        .child(icon("glass/speakerLow").size(px(16.)).flex_none().text_color(dim))
        .child(track)
        .child(icon("glass/speakerHigh").size(px(18.)).flex_none().text_color(dim)))
}
