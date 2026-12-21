// ライブラリの「＋」：プレイリスト・フォルダを作る（Android の Extras.kt の CreateSheet）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::theme::Colors;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};

fn row(kind: &'static str, title: &str, sub: &str, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    let name = if kind == "playlist" { "create/playlist" } else { "create/folder" };
    div().id(SharedString::from(format!("create-{kind}"))).w_full().px_4().py(px(10.)).flex().items_center().gap(px(14.)).cursor_pointer().hover(|s| s.bg(rgb(c.surface2)))
        .on_click(cx.listener(move |this, _, window, cx| this.name_new(kind, window, cx)))
        .child(div().size(px(56.)).rounded_full().bg(rgb(c.surface2)).flex().items_center().justify_center().child(icon(name).size(px(26.)).text_color(rgb(c.sub))))
        .child(div().flex().flex_col()
            .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).child(title.to_string()))
            .child(div().text_size(px(13.)).text_color(rgb(c.sub)).child(sub.to_string())))
        .into_any_element()
}

pub fn create(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let Some(kind) = root.create_kind else {
        return div().flex().flex_col().pb_2()
            .child(row("playlist", tr("プレイリスト", "Playlist"), tr("楽曲やエピソードでプレイリストを作成します", "Build a playlist with songs or episodes"), c, cx))
            .child(row("folder", tr("フォルダ", "Folder"), tr("プレイリストを整理できます", "Organize your playlists"), c, cx))
            .into_any_element();
    };
    let ok = !root.create_input.read(cx).text().trim().is_empty();
    div().flex().flex_col().items_center().pb_2()
        .child(div().pt_4().text_size(px(20.)).font_weight(FontWeight::BOLD)
            .child(if kind == "playlist" { tr("プレイリストに名前を付けよう", "Give your playlist a name") } else { tr("フォルダに名前を付けよう", "Give your folder a name") }))
        .child(div().w_full().px_6().py_6().text_size(px(28.)).font_weight(FontWeight::BOLD).child(root.create_input.clone()))
        .child(div().id("create-go").px(px(32.)).py_3().rounded_full().bg(rgb(c.accent)).text_color(rgb(c.on_accent)).text_size(px(15.)).font_weight(FontWeight::BOLD)
            .when(!ok, |d| d.opacity(0.4))
            .when(ok, |d| d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.create_now(cx))))
            .child(tr("作成", "Create")))
        .into_any_element()
}
