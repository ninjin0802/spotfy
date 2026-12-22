// キューのシート（Android の Extras.kt の QueueSheet）。右の ≡ をつかんで上下に動かすと並べ替え
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::queue::{QItem, drop_index};
use crate::theme::Colors;
use crate::ui::parts::{cover, loading_dots};
use gpui::{AnyElement, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, SharedString, div, prelude::*, px, rgb};

pub const ROW_H: f32 = 60.;

/// つかんでいる行（0 = 次に再生、1 = この後に再生）
#[derive(Debug, Clone, Copy)]
pub struct QDrag { pub section: u8, pub from: usize, pub start_y: f32, pub dy: f32 }

fn row(key: String, i: &QItem, current: bool, edit: bool, handle: Option<(u8, usize)>, dragging: bool, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    let (skip, remove) = (i.clone(), i.clone());
    div().id(SharedString::from(key)).h(px(ROW_H)).px_4().flex().items_center().gap_3().when(dragging, |d| d.bg(rgb(c.surface2)))
        .when(!current, |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.queue_skip(&skip, cx))))
        .when(edit && !current, |d| d.child(div().id("rm").size(px(36.)).flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.queue_remove(&remove, cx); }))
            .child(icon("q/remove").size(px(24.)).text_color(rgb(0xE91429)))))
        .child(cover(&i.image, 48., false, c))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(15.)).truncate().text_color(rgb(if current { c.accent } else { c.fg })).child(i.title.clone()))
            .child(div().text_size(px(13.)).truncate().text_color(rgb(c.sub)).child(i.artist.clone())))
        .when_some(handle, |d, (section, ix)| d.child(div().id("handle").size(px(44.)).flex().items_center().justify_center().cursor_grab()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.qdrag = Some(QDrag { section, from: ix, start_y: f32::from(e.position.y), dy: 0. });
                cx.notify();
            }))
            .child(icon("q/handle").size(px(22.)).text_color(rgb(c.sub)))))
        .into_any_element()
}

/// 一節（つかんでいれば、いまの行き先に並べ替えて出す）
fn section(root: &Root, n: u8, list: &[QItem], cx: &mut Context<Root>) -> Vec<AnyElement> {
    let mut order: Vec<usize> = (0..list.len()).collect();
    let drag = root.qdrag.filter(|d| d.section == n);
    if let Some(d) = drag {
        let to = drop_index(d.from, d.dy, ROW_H, list.len());
        let x = order.remove(d.from.min(list.len().saturating_sub(1)));
        order.insert(to.min(order.len()), x);
    }
    order.into_iter().map(|i| {
        let it = &list[i];
        row(format!("q{n}-{}-{}", it.uid, it.uri), it, false, root.queue_edit, Some((n, i)), drag.is_some_and(|d| d.from == i), root.colors, cx)
    }).collect()
}

fn bar_button(id: &'static str, name: &'static str, label: String, on: bool, c: Colors) -> gpui::Stateful<gpui::Div> {
    let color = rgb(if on { c.accent } else { c.fg });
    div().id(id).px_3().py(px(6.)).rounded(px(8.)).flex().flex_col().items_center().cursor_pointer()
        .child(icon(name).size(px(24.)).text_color(color))
        .child(div().pt_1().text_size(px(12.)).text_color(color).child(label))
}

pub fn queue_sheet(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let q = root.queue.as_ref();
    let context = q.map(|q| q.context.clone()).unwrap_or_default();
    let head = div().px_4().py_1().flex().items_center()
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(18.)).font_weight(FontWeight::BOLD).child(tr("次に再生", "Next in queue")))
            .when(!context.is_empty(), |d| d.child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate()
                .child(if crate::i18n::is_ja() { format!("{context} を再生中") } else { format!("Playing {context}") }))))
        .child(div().id("q-edit").p(px(10.)).rounded_full().cursor_pointer().text_size(px(14.)).font_weight(FontWeight::BOLD)
            .on_click(cx.listener(|this, _, _, cx| { this.queue_edit = !this.queue_edit; cx.notify(); }))
            .child(if root.queue_edit { tr("完了", "Done") } else { tr("編集", "Edit") }))
        .into_any_element();
    let title = |t: String| div().pl_4().pt_4().pb_1().text_size(px(15.)).font_weight(FontWeight::BOLD).child(t).into_any_element();
    let mut rows: Vec<AnyElement> = Vec::new();
    match q {
        None => rows.push(loading_dots(c, 200.)),
        Some(q) => {
            if let Some(cur) = &q.current { rows.push(row(format!("qc-{}", cur.uri), cur, true, false, None, false, c, cx)); }
            if !q.queued.is_empty() { rows.push(title(tr("次に再生", "Next in queue").into())); rows.extend(section(root, 0, &q.queued, cx)); }
            if !q.next.is_empty() {
                let t = if context.is_empty() { tr("この後に再生", "Next from").to_string() } else if crate::i18n::is_ja() { format!("この後に再生：{context}") } else { format!("Next from: {context}") };
                rows.push(title(t));
                rows.extend(section(root, 1, &q.next, cx));
            }
        }
    }
    let body = div().w_full().children(rows)
        .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
            if let Some(d) = this.qdrag.as_mut() {
                if e.pressed_button != Some(MouseButton::Left) { return; }
                d.dy = f32::from(e.position.y) - d.start_y;
                cx.notify();
            }
        }))
        .into_any_element();
    let s = root.state.as_ref();
    let (shuffle, repeat) = s.map_or((false, 0), |s| (s.shuffle, s.repeat));
    let timer = root.timer_minutes_left();
    let foot = div().w_full().py(px(10.)).flex().justify_around()
        .child(bar_button("q-shuffle", "shuffle", tr("シャッフル", "Shuffle").into(), shuffle, c).on_click(cx.listener(|this, _, _, cx| this.toggle_shuffle(cx))))
        .child(bar_button("q-repeat", "repeat", if repeat == 2 { tr("1曲リピート", "Repeat one") } else { tr("リピート", "Repeat") }.into(), repeat > 0, c).on_click(cx.listener(|this, _, _, cx| this.cycle_repeat(cx))))
        .child(bar_button("q-timer", "q/timer", match timer {
            Some(m) => if crate::i18n::is_ja() { format!("あと{m}分") } else { format!("{m} min left") },
            None => tr("タイマー", "Timer").into(),
        }, timer.is_some(), c).on_click(cx.listener(|this, _, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Timer, cx))))
        .into_any_element();
    div().absolute().inset_0()
        .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.queue_drop(cx)))
        .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.queue_drop(cx)))
        .child(crate::ui::sheet::tall_sheet(head, body, foot, c, cx))
        .into_any_element()
}
