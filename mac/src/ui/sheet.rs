// Android の下から出るシートの代わりに、窓の上に重ねる板。外を押すか Esc で閉じる
use crate::Root;
use crate::theme::Colors;
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb, rgba};

/// いま出しているシート
#[derive(Debug, Clone, PartialEq)]
pub enum Sheet { Devices, Queue, Timer, Create, EditProfile, Menu(crate::ui::menu::MenuTarget) }

/// 暗い幕の上に、下寄せの板（幅 480、窓が狭ければ全幅）。上につまみ、あれば題
pub fn sheet(title: Option<&str>, body: AnyElement, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    div().id("sheet-scrim").absolute().inset_0().occlude().bg(rgba(0x00000099)).flex().flex_col().justify_end().items_center()
        .on_click(cx.listener(|this, _, _, cx| { this.sheet = None; cx.notify(); }))
        .child(div().id("sheet").w_full().max_w(px(480.)).max_h(gpui::relative(0.92)).rounded_t(px(12.)).bg(rgb(c.surface)).flex().flex_col().pb_4()
            // 板の中を押しても閉じない
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(div().flex().justify_center().pt(px(10.)).pb(px(6.)).child(div().w(px(36.)).h(px(4.)).rounded_full().bg(rgb(0x6A6A6A))))
            .when_some(title, |d, t| d.child(div().px_4().py_2().text_size(px(18.)).font_weight(FontWeight::BOLD).child(t.to_string())))
            .child(div().id("sheet-body").flex_1().min_h_0().overflow_y_scroll().child(body)))
        .into_any_element()
}

/// 窓の高さの 92% の板。上（head）と下（foot）は動かず、真ん中だけ流れる
pub fn tall_sheet(head: AnyElement, body: AnyElement, foot: AnyElement, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    div().id("sheet-scrim").absolute().inset_0().occlude().bg(rgba(0x00000099)).flex().flex_col().justify_end().items_center()
        .on_click(cx.listener(|this, _, _, cx| { this.sheet = None; cx.notify(); }))
        .child(div().id("sheet").w_full().max_w(px(480.)).h(gpui::relative(0.92)).rounded_t(px(12.)).bg(rgb(c.surface)).flex().flex_col()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(div().flex().justify_center().pt(px(10.)).pb(px(6.)).child(div().w(px(36.)).h(px(4.)).rounded_full().bg(rgb(0x6A6A6A))))
            .child(head)
            .child(div().id("sheet-body").flex_1().min_h_0().overflow_y_scroll().child(body))
            .child(foot))
        .into_any_element()
}

/// 下中央のお知らせ（白に黒 14）
pub fn toast(text: &str) -> AnyElement {
    div().absolute().bottom(px(84.)).left_0().right_0().flex().justify_center()
        .child(div().px_4().py_2().rounded(px(8.)).bg(rgb(0xFFFFFF)).text_color(rgb(0x000000)).text_size(px(14.)).child(text.to_string()))
        .into_any_element()
}
