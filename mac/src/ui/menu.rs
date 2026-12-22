// 「⋮」で開くメニュー（Android の Sheets.kt の MenuSheet）
use crate::Root;
use crate::api;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::Track;
use crate::theme::Colors;
use crate::ui::parts::cover;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, rgb};

/// メニューの対象
#[derive(Debug, Clone, PartialEq)]
pub enum MenuTarget {
    /// liked：分かっていればお気に入りかどうか（お気に入りの曲のページなら true）
    Track { track: Track, liked: Option<bool> },
    Page { uri: String, title: String, subtitle: String, image: String, artist_uri: String, artist: String },
}

fn header(image: &str, title: &str, sub: &str, round: bool, c: Colors) -> AnyElement {
    if c.glass {
        // 押した物を大きく浮かせ、その下にメニュー
        return div().w_full().pb(px(14.)).flex().flex_col().items_center()
            .child(crate::ui::glass::art(image, Some(200.), 14., round, c).shadow_xl())
            .child(div().max_w_full().pt_3().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).truncate().child(title.to_string()))
            .when(!sub.is_empty(), |d| d.child(div().max_w_full().text_size(px(14.)).text_color(rgb(c.sub)).truncate().child(sub.to_string())))
            .into_any_element();
    }
    div().flex().flex_col()
        .child(div().w_full().px_4().py_2().flex().items_center().gap_3()
            .child(cover(image, 52., round, c))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).truncate().child(title.to_string()))
                .when(!sub.is_empty(), |d| d.child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(sub.to_string())))))
        .child(div().my_2().w_full().h(px(1.)).bg(rgb(c.surface2)))
        .into_any_element()
}

fn item(id: &'static str, lead: AnyElement, label: &str, c: Colors) -> gpui::Stateful<gpui::Div> {
    if c.glass {
        // 左に名前、右にアイコン、あいだに細い線
        return div().id(SharedString::from(id)).w_full().px_4().py(px(13.)).flex().items_center().cursor_pointer().border_b_1().border_color(c.hairline()).hover(|s| s.bg(c.hover()))
            .child(div().flex_1().text_size(px(17.)).child(label.to_string()))
            .child(lead);
    }
    div().id(SharedString::from(id)).w_full().px(px(20.)).py(px(14.)).flex().items_center().gap(px(18.)).cursor_pointer().hover(|s| s.bg(rgb(c.surface2)))
        .child(lead)
        .child(div().text_size(px(16.)).child(label.to_string()))
}

fn ic(name: &'static str, c: Colors) -> AnyElement { icon(name).size(px(if c.glass { 22. } else { 26. })).text_color(rgb(if c.glass { c.fg } else { c.sub })).into_any_element() }

/// お気に入りの曲の紫からミントの四角にハート
fn heart(c: Colors) -> AnyElement {
    if c.glass { return ic("heart", c); }
    div().size(px(26.)).rounded(px(3.)).bg(linear_gradient(135., linear_color_stop(rgb(0x450AF5), 0.), linear_color_stop(rgb(0xC4EFD9), 1.)))
        .flex().items_center().justify_center().child(icon("heartFill").size(gpui::relative(0.5)).text_color(rgb(0xFFFFFF))).into_any_element()
}

/// 見出しの下に項目を並べる。Glass は項目を角の丸いカードにまとめる
fn wrap(header: AnyElement, c: Colors, items: impl FnOnce(gpui::Div) -> gpui::Div) -> AnyElement {
    let list = div().flex().flex_col();
    let list = if c.glass { list.rounded(px(14.)).overflow_hidden().bg(rgb(if c.light { 0xFFFFFF } else { c.surface2 })) } else { list };
    div().flex().flex_col().when(!c.glass, |d| d.pb_2()).child(header).child(items(list)).into_any_element()
}

pub fn menu(root: &Root, t: &MenuTarget, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let queued = tr("[次に再生] に追加しました", "Added to queue");
    match t {
        MenuTarget::Track { track, liked } => {
            let liked = root.menu_info.as_ref().and_then(|i| i.as_ref().map(|i| i.liked)).or(*liked).unwrap_or(false);
            let (u1, u2, u3) = (track.uri.clone(), track.uri.clone(), track.uri.clone());
            wrap(header(&track.image, &track.title, &track.artist, false, c), c, |d| d
                .child(item("m-share", ic("menu/share", c), tr("シェア", "Share"), c).on_click(cx.listener(move |this, _, _, cx| this.copy_link(&u1, cx))))
                .child(item("m-like", heart(c), if liked { tr("お気に入りの曲から削除", "Remove from Liked Songs") } else { tr("お気に入りの曲に追加", "Add to Liked Songs") }, c)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let done = if liked { tr("お気に入りの曲から削除しました", "Removed from Liked Songs") } else { tr("お気に入りの曲に追加しました", "Added to Liked Songs") };
                        this.menu_act(api::like(&this.bridge, &u2, !liked), "like", done, cx);
                    })))
                .child(item("m-queue", ic("menu/queue", c), tr("[次に再生] に追加", "Add to queue"), c)
                    .on_click(cx.listener(move |this, _, _, cx| this.menu_act(api::add_to_queue(&this.bridge, &u3), "queue", queued, cx))))
                .child(item("m-album", ic("menu/album", c), tr("アルバムに移動", "Go to album"), c).on_click(cx.listener(|this, _, _, cx| this.menu_go_to(true, cx))))
                .child(item("m-artist", ic("menu/artist", c), tr("アーティストに移動", "Go to artist"), c).on_click(cx.listener(|this, _, _, cx| this.menu_go_to(false, cx)))))
        }
        MenuTarget::Page { uri, title, subtitle, image, artist_uri, .. } => {
            let artist_page = uri.split(':').nth(1) == Some("artist");
            let (u1, u2, u3, a) = (uri.clone(), uri.clone(), uri.clone(), artist_uri.clone());
            wrap(header(image, title, subtitle, artist_page, c), c, |d| d
                .child(item("m-share", ic("menu/share", c), tr("シェア", "Share"), c).on_click(cx.listener(move |this, _, _, cx| this.copy_link(&u1, cx))))
                .when_some(root.menu_lib, |d, on| {
                    let label = match (artist_page, on) {
                        (true, true) => tr("フォローをやめる", "Unfollow"), (true, false) => tr("フォローする", "Follow"),
                        (false, true) => tr("マイライブラリから削除", "Remove from Your Library"), (false, false) => tr("マイライブラリに追加", "Add to Your Library"),
                    };
                    d.child(item("m-lib", ic("menu/addLib", c), label, c).on_click(cx.listener(move |this, _, _, cx| {
                        let done = if on { tr("マイライブラリから削除しました", "Removed from Your Library") } else { tr("マイライブラリに追加しました", "Added to Your Library") };
                        let u = u2.clone();
                        this.pages.update(&u, |p| p.saved = !on);
                        this.menu_act(api::follow(&this.bridge, &u, !on), "follow", done, cx);
                    })))
                })
                .child(item("m-queue", ic("menu/queue", c), tr("[次に再生] に追加", "Add to queue"), c)
                    .on_click(cx.listener(move |this, _, _, cx| this.menu_act(api::add_to_queue(&this.bridge, &u3), "queue", queued, cx))))
                .when(!a.is_empty(), |d| d.child(item("m-artist", ic("menu/artist", c), tr("アーティストに移動", "Go to artist"), c)
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to(&a, cx))))))
        }
    }
}
