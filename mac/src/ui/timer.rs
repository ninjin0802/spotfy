// おやすみタイマーのシート（Android の Extras.kt の SleepTimerSheet）
use crate::Root;
use crate::i18n::{is_ja, tr};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px, rgb, rgba};

pub fn timer_sheet(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let left = root.timer_minutes_left();
    let item = |id: String, label: String| div().id(SharedString::from(id)).w_full().px(px(20.)).py(px(14.)).text_size(px(16.)).cursor_pointer().hover(|s| s.bg(rgba(0xFFFFFF0D))).child(label);
    let rows = [5u64, 10, 15, 30, 45, 60].map(|m| {
        let label = if m == 60 { tr("1時間", "1 hour").to_string() } else if is_ja() { format!("{m}分") } else { format!("{m} min") };
        item(format!("timer-{m}"), label).on_click(cx.listener(move |this, _, _, cx| this.set_timer(m, cx)))
    });
    let body = div().pb_3()
        .when_some(left, |d, m| d.child(div().px(px(20.)).text_size(px(13.)).text_color(rgb(c.accent))
            .child(if is_ja() { format!("あと {m} 分で停止") } else { format!("Stopping in {m} min") })))
        .children(rows)
        .when(left.is_some(), |d| d.child(item("timer-off".into(), tr("タイマーをオフにする", "Turn off timer").into()).on_click(cx.listener(|this, _, _, cx| this.set_timer(0, cx)))))
        .into_any_element();
    crate::ui::sheet::sheet(Some(tr("おやすみタイマー", "Sleep timer")), body, c, cx)
}
