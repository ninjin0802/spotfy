// Android の下から出るシートの代わりに、窓の上に重ねる板。外を押すか Esc で閉じる
use crate::Root;
use crate::theme::Colors;
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb, rgba};

/// いま出しているシート
#[derive(Debug, Clone, PartialEq)]
pub enum Sheet { Devices, Queue, Timer, Create, EditProfile, Menu(crate::ui::menu::MenuTarget) }

/// 幕と板。Classic は下寄せ。Glass は Mac のダイアログのように、真ん中に浮かべる
fn board(c: Colors, cx: &mut Context<Root>, fill: impl FnOnce(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div>) -> AnyElement {
    let d = div().id("sheet").w_full().max_w(px(480.)).bg(rgb(c.surface)).flex().flex_col().overflow_hidden()
        // 板の中を押しても閉じない
        .on_click(|_, _, cx| cx.stop_propagation())
        .map(|d| if c.glass { d.rounded(px(18.)).border_1().border_color(c.hairline()).shadow_xl().pt_3() }
            else { d.rounded_t(px(12.)).child(div().flex().justify_center().pt(px(10.)).pb(px(6.)).child(div().w(px(36.)).h(px(4.)).rounded_full().bg(rgb(0x6A6A6A)))) });
    div().id("sheet-scrim").absolute().inset_0().occlude().bg(rgba(if c.glass { 0x00000066 } else { 0x00000099 })).flex().flex_col().items_center()
        .map(|d| if c.glass { d.justify_center().p_6() } else { d.justify_end() })
        .on_click(cx.listener(|this, _, _, cx| { this.sheet = None; cx.notify(); }))
        .child(fill(d)).into_any_element()
}

/// 暗い幕の上に、下寄せの板（幅 480、窓が狭ければ全幅）。上につまみ、あれば題
pub fn sheet(title: Option<&str>, body: AnyElement, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    board(c, cx, |d| d.max_h(gpui::relative(0.92)).pb_4()
        .when_some(title, |d, t| d.child(div().px_4().py_2().text_size(px(18.)).font_weight(FontWeight::BOLD).child(t.to_string())))
        .child(div().id("sheet-body").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().child(body)))
}

/// Glass のメニュー：窓の真ん中に浮かべる（幅 320 まで）。後ろはぼかせないので、幕を濃くする
pub fn floating(body: AnyElement, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    let veil = if c.light { rgba(0xF2F2F7E6) } else { rgba(0x000000D9) };
    div().id("sheet-scrim").absolute().inset_0().occlude().bg(veil).p_6().flex().items_center().justify_center()
        .on_click(cx.listener(|this, _, _, cx| { this.sheet = None; cx.notify(); }))
        .child(div().id("sheet").w_full().max_w(px(320.)).max_h_full().overflow_y_scroll().restrict_scroll_to_axis().on_click(|_, _, cx| cx.stop_propagation()).child(body))
        .into_any_element()
}

/// 窓の高さの 92% の板。上（head）と下（foot）は動かず、真ん中だけ流れる
pub fn tall_sheet(head: AnyElement, body: AnyElement, foot: AnyElement, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    board(c, cx, |d| d.h(gpui::relative(0.92)).child(head)
        .child(div().id("sheet-body").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().child(body))
        .child(foot))
}

/// 下中央のお知らせ（白に黒 14）
pub fn toast(text: &str) -> AnyElement {
    div().absolute().bottom(px(84.)).left_0().right_0().flex().justify_center()
        .child(div().px_4().py_2().rounded(px(8.)).bg(rgb(0xFFFFFF)).text_color(rgb(0x000000)).text_size(px(14.)).child(text.to_string()))
        .into_any_element()
}
