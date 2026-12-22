// サイドメニュー（Android の Drawer と同じ：アカウントのカード、最近・新着・設定）。「アカウントを追加する」は Mac では出さない
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::{User, avatar_initial};
use gpui::{AnyElement, Context, FontWeight, ObjectFit, div, img, prelude::*, px, rgb, rgba};

/// 丸いアバター。画像が無ければ名前の 1 文字
pub fn avatar(user: Option<&User>, size: f32) -> AnyElement {
    let d = div().size(px(size)).flex_none().rounded_full().bg(rgb(0xE8A87C)).flex().items_center().justify_center();
    match user {
        Some(u) if !u.image.is_empty() => d.child(img(u.image.clone()).size_full().rounded_full().object_fit(ObjectFit::Cover)),
        _ => d.text_color(rgb(0x000000)).font_weight(FontWeight::BOLD).text_size(px(size / 2.2)).child(avatar_initial(user.map_or("", |u| u.name.as_str()))),
    }.into_any_element()
}

fn item(id: &'static str, name: &'static str, label: &'static str, c: crate::theme::Colors, f: impl Fn(&mut Root, &mut Context<Root>) + 'static, cx: &mut Context<Root>) -> AnyElement {
    let hover = c.hover();
    div().id(id).flex().items_center().gap_4().px(px(20.)).py(px(14.)).cursor_pointer().hover(|s| s.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| { this.drawer_open = false; f(this, cx); }))
        .child(icon(name).size(px(26.)).text_color(rgb(c.fg)))
        .child(div().text_size(px(16.)).child(label)).into_any_element()
}

/// Glass：サイドバーのアカウントの行の上に出る、小さなメニュー（後ろは暗くしない）
fn popover(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let sign = |name: &'static str| icon(name).size(px(17.)).flex_none().text_color(rgb(c.sub)).into_any_element();
    let item = |id: &'static str, sign: AnyElement, label: &'static str, f: fn(&mut Root, &mut Context<Root>)| {
        div().id(id).h(px(30.)).px_2().rounded(px(8.)).flex().items_center().gap(px(9.)).text_size(px(13.)).cursor_pointer().hover(|s| s.bg(rgb(c.accent)).text_color(rgb(c.on_accent)))
            .on_click(cx.listener(move |this, _, _, cx| { this.drawer_open = false; f(this, cx); }))
            .child(sign).child(label)
    };
    let items = [
        item("drawer-profile", avatar(root.user.as_ref(), 17.), tr("プロフィールを表示", "View profile"), |this, cx| this.open_profile("", cx)),
        item("drawer-recents", sign("drawer/history"), tr("最近", "Recents"), |this, cx| this.open_recents(cx)),
        item("drawer-news", sign("drawer/news"), tr("あなたへのおすすめ新着", "What's new"), |this, cx| { this.nav.open("app:news"); this.load_news("", cx); }),
        item("drawer-settings", sign("gear"), tr("設定とプライバシー", "Settings and privacy"), |this, cx| this.open_settings("", cx)),
    ];
    div().id("drawer-scrim").absolute().inset_0().occlude().on_click(cx.listener(|this, _, _, cx| { this.drawer_open = false; cx.notify(); }))
        .child(div().id("drawer").absolute().left(px(16.)).bottom(px(66.)).w(px(208.)).p(px(6.)).rounded(px(14.)).bg(rgb(c.surface)).border_1().border_color(c.hairline()).shadow_xl()
            .on_click(|_, _, cx| cx.stop_propagation()).children(items))
        .into_any_element()
}

pub fn drawer(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    if c.glass { return popover(root, cx); }
    let user = root.user.as_ref();
    let card = div().mx_3().my_2().rounded(px(8.)).bg(rgb(0x2A2A2A))
        .child(div().id("drawer-profile").flex().items_center().gap_3().px(px(14.)).py_3().cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| { this.drawer_open = false; this.open_profile("", cx); }))
            .child(avatar(user, 52.))
            .child(div().flex_col().min_w_0()
                .child(div().text_size(px(20.)).font_weight(FontWeight::BOLD).truncate().child(user.map_or(String::new(), |u| u.name.clone())))
                .child(div().text_size(px(13.)).text_color(rgb(c.sub)).child(tr("プロフィールを表示", "View profile")))));
    div().absolute().inset_0()
        .child(div().id("drawer-scrim").absolute().inset_0().occlude().bg(rgba(0x00000099))
            .on_click(cx.listener(|this, _, _, cx| { this.drawer_open = false; cx.notify(); })))
        .child(div().id("drawer").absolute().top_0().left_0().h_full().w(px(310.)).pt_2().bg(rgb(0x1F1F1F)).text_color(rgb(c.fg))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(card)
            .child(item("drawer-recents", "drawer/history", tr("最近", "Recents"), c, |this, cx| this.open_recents(cx), cx))
            .child(item("drawer-news", "drawer/news", tr("あなたへのおすすめ新着", "What's new"), c, |this, cx| { this.nav.open("app:news"); this.load_news("", cx); }, cx))
            .child(item("drawer-settings", "gear", tr("設定とプライバシー", "Settings and privacy"), c, |this, cx| this.open_settings("", cx), cx)))
        .into_any_element()
}
