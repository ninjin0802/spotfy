// プロフィール（Android の Extras.kt の ProfileScreen・FollowListScreen・EditProfileSheet）。写真の変更は出さない
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::Card;
use crate::theme::Colors;
use crate::ui::drawer::avatar;
use crate::ui::parts::{cover, loading_dots, placeholder};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba};

fn back(id: &'static str, c: Colors, cx: &mut Context<Root>) -> impl IntoElement {
    div().id(id).size(px(40.)).flex().items_center().justify_center().cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)))
        .child(icon("back").size(px(22.)).text_color(rgb(c.fg)))
}

/// フォローの丸いボタン（フォロー中は Fg 20%、まだなら 13%）
fn follow_button(id: String, on: bool, uri: String, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    div().id(SharedString::from(id)).px_4().py(px(7.)).rounded_full().cursor_pointer().text_size(px(13.)).font_weight(FontWeight::BOLD)
        .bg(rgba(c.fg << 8 | if on { 0x33 } else { 0x21 }))
        .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.follow_user(&uri, !on, cx); }))
        .child(if on { tr("フォロー中", "Following") } else { tr("フォローする", "Follow") }).into_any_element()
}

fn row(key: &str, card: &Card, c: Colors, trailing: Option<AnyElement>, cx: &mut Context<Root>) -> AnyElement {
    let uri = card.uri.clone();
    div().id(SharedString::from(format!("{key}-{}", card.uri))).flex().items_center().gap_3().px_4().py(px(6.)).cursor_pointer().hover(|s| s.bg(rgb(c.card2)))
        .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
        .child(cover(&card.image, 56., card.round, c))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(16.)).truncate().child(card.title.clone()))
            .child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone())))
        .children(trailing).into_any_element()
}

fn heading(t: &'static str) -> AnyElement {
    div().p_4().text_size(px(20.)).font_weight(FontWeight::BOLD).child(t).into_any_element()
}

/// id が "" なら自分
pub fn profile(root: &Root, id: &str, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let p = root.profiles.get(id);
    let mine = p.map_or(id.is_empty(), |p| p.mine);
    let me = root.user.clone().unwrap_or_default();
    let (name, image) = match p { Some(p) => (p.name.clone(), p.image.clone()), None if mine => (me.name, me.image), None => Default::default() };
    let top = root.art_of(&image);
    let shown = crate::model::User { name: name.clone(), image };
    let mut head = div().w_full().pb_4().bg(linear_gradient(180., linear_color_stop(rgb(top), 0.), linear_color_stop(rgb(c.bg), 1.)))
        .child(back("profile-back", c, cx))
        .child(div().flex().items_center().gap_4().px_4().py_2()
            .child(avatar(Some(&shown), 112.))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(26.)).font_weight(FontWeight::BLACK).line_clamp(2).child(name))
                .when_some(p, |d, p| {
                    let (a, b) = (p.id.clone(), p.id.clone());
                    d.child(div().pt(px(6.)).flex().text_size(px(13.)).text_color(rgb(c.sub))
                        .child(div().id("followers").cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_follows(&a, true, cx)))
                            .child(if crate::i18n::is_ja() { format!("{}人のフォロワー", p.followers) } else { format!("{} followers", p.followers) }))
                        .child(" • ")
                        .child(div().id("following").cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open_follows(&b, false, cx)))
                            .child(if crate::i18n::is_ja() { format!("{}人をフォロー中", p.following_count) } else { format!("{} following", p.following_count) })))
                })));
    if mine {
        head = head.child(div().flex().pl_4().pt_2().child(div().id("profile-edit").px_4().py(px(7.)).rounded_full().bg(rgba(c.fg << 8 | 0x33)).cursor_pointer()
            .text_size(px(13.)).font_weight(FontWeight::BOLD)
            .on_click(cx.listener(|this, _, window, cx| this.edit_profile(window, cx)))
            .child(tr("編集", "Edit"))));
    } else if let Some(p) = p {
        let uri = format!("spotify:user:{}", p.id);
        let on = root.follow_on.get(&uri).copied().unwrap_or(p.following);
        head = head.child(div().flex().pl_4().pt_2().child(follow_button("profile-follow".into(), on, uri, c, cx)));
    }
    let mut rows = vec![head.into_any_element()];
    match p {
        None if root.failed.contains(&format!("profile:{id}")) => rows.push(div().h(px(200.)).child(placeholder(tr("読み込めませんでした", "Couldn't load"), c)).into_any_element()),
        None => rows.push(loading_dots(c, 200.)),
        Some(p) => {
            if !p.playlists.is_empty() { rows.push(heading(tr("プレイリスト", "Playlists"))); rows.extend(p.playlists.iter().map(|card| row("pp", card, c, None, cx))); }
            if !p.artists.is_empty() { rows.push(heading(tr("最近聴いたアーティスト", "Recently played artists"))); rows.extend(p.artists.iter().map(|card| row("pa", card, c, None, cx))); }
        }
    }
    div().id("profile-scroll").size_full().overflow_y_scroll().restrict_scroll_to_axis().bg(rgb(c.bg)).pb(c.foot()).children(rows).into_any_element()
}

/// フォロワー／フォロー中の一覧。右のボタンでフォローの切り替え
pub fn follows(root: &Root, id: &str, followers: bool, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let key = format!("follows:{id}:{followers}");
    let body = match root.follows.get(&key) {
        None if root.failed.contains(&key) => placeholder(tr("読み込めませんでした", "Couldn't load"), c),
        None => loading_dots(c, 300.),
        Some(l) if l.is_empty() => placeholder(if followers { tr("まだフォロワーはいません", "No followers yet") } else { tr("まだ誰もフォローしていません", "Not following anyone yet") }, c),
        Some(l) => div().id("follows-scroll").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot())
            .children(l.iter().map(|card| {
                // 一覧の pinned は、いまフォローしているか
                let on = root.follow_on.get(&card.uri).copied().unwrap_or(card.pinned);
                let b = follow_button(format!("fb-{}", card.uri), on, card.uri.clone(), c, cx);
                row("fl", &Card { round: true, ..card.clone() }, c, Some(b), cx)
            })).into_any_element(),
    };
    div().size_full().flex().flex_col().bg(rgb(c.bg))
        .child(div().h(px(56.)).flex().items_center().flex_none().child(back("follows-back", c, cx))
            .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).child(if followers { tr("フォロワー", "Followers") } else { tr("フォロー中", "Following") })))
        .child(body).into_any_element()
}

/// 編集のシートの中身（名前だけ）
pub fn edit_sheet(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let text = root.profile_input.read(cx).text().trim().to_string();
    let ok = !text.is_empty() && !root.saving;
    div().flex().flex_col().items_center().pb_4()
        .child(div().w_full().px(px(20.)).py_4().flex().items_center()
            .child(div().w(px(72.)).text_size(px(15.)).font_weight(FontWeight::BOLD).child(tr("名前", "Name")))
            .child(div().flex_1().rounded(px(4.)).bg(rgb(c.surface2)).px_3().py(px(10.)).text_size(px(16.)).child(root.profile_input.clone())))
        .child(div().id("profile-save").px(px(36.)).py_3().rounded_full().bg(rgb(c.fg)).text_color(rgb(c.bg)).text_size(px(15.)).font_weight(FontWeight::BOLD)
            .when(!ok, |d| d.opacity(0.4))
            .when(ok, |d| d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.save_profile(cx))))
            .child(if root.saving { tr("保存中…", "Saving…") } else { tr("保存", "Save") }))
        .into_any_element()
}
