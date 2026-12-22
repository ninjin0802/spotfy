// 全画面プレーヤー（Android の Player.kt）。ジャケット・曲名・シーク・操作
use crate::Root;
use crate::icons::icon;
use crate::ui::parts::{cover, fmt_time};
use gpui::{Bounds, ClickEvent, Context, DispatchPhase, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb, rgba};

/// 押した位置を、シークの線の上の割合（0〜1）にする
pub fn frac(b: Bounds<Pixels>, x: Pixels) -> f32 {
    let w = f32::from(b.size.width);
    if w <= 0.0 { 0.0 } else { (f32::from(x - b.origin.x) / w).clamp(0.0, 1.0) }
}

/// シークの線の置き場（高さ h）。押した所から始める
pub fn seek_track(root: &Root, h: f32, cx: &mut Context<Root>) -> gpui::Stateful<gpui::Div> {
    let (bounds, me) = (root.seek_bounds.clone(), cx.entity());
    div().id("pl-seek").h(px(h)).flex_none().flex().items_center().cursor_pointer().relative()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| { this.seek.dragging = Some(frac(this.seek_bounds.get(), e.position.x)); cx.notify(); }))
        // 線の外へ出ても、窓のどこで離しても、つかんだまま追いかける（音量と同じ）
        .child(canvas(move |b, _, _| bounds.set(b), move |_, _, window, _| {
            let up = me.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture { return; }
                me.update(cx, |this, cx| {
                    if this.seek.dragging.is_none() { return; }
                    if e.pressed_button == Some(MouseButton::Left) { this.seek.dragging = Some(frac(this.seek_bounds.get(), e.position.x)); cx.notify(); } else { this.seek_release(cx) }
                });
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture { up.update(cx, |this, cx| this.seek_release(cx)) });
        }).absolute().size_full())
}

/// size は窓の大きさ。プレーヤーを窓いっぱいに出し、その下に流すと歌詞などが続く
pub fn player(root: &Root, size: gpui::Size<Pixels>, cx: &mut Context<Root>) -> gpui::AnyElement {
    // Glass のプレーヤーは、Mac がライトでも暗い
    let c = if root.colors.glass { crate::theme::glass(false) } else { root.colors };
    let h = size.height;
    let Some(s) = root.state.as_ref().filter(|s| s.has) else { return div().into_any_element() };
    let shown = root.seek.shown_ms(s);
    let dur = s.dur.max(0.0) as u64;
    let f = if dur > 0 { (shown as f32 / dur as f32).clamp(0.0, 1.0) } else { 0.0 };
    let side = (f32::from(h) - 345.).clamp(140., 480.);
    let icon_btn = |id: &'static str, name: &'static str, size: f32, color: u32| div().id(id).size(px(size + 16.)).flex().items_center().justify_center().rounded_full().cursor_pointer().child(icon(name).size(px(size)).text_color(rgb(color)));
    let main = if c.glass { crate::ui::glass_player::main(root, s, size, cx) } else { div().w_full().h(h).flex_none().flex().flex_col().items_center().px(px(24.)).pt_3().pb_4()
        .bg(linear_gradient(180., linear_color_stop(rgb(root.art_of(&s.image)), 0.), linear_color_stop(rgb(c.bg), 0.85)))
        // 上段：閉じる・どこから再生中か・メニュー
        .child(div().w_full().flex().items_center()
            .child(icon_btn("pl-close", "down", 24., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| { this.nav.player_open = false; cx.notify(); })))
            .child(div().flex_1().min_w_0().flex().flex_col().items_center()
                .child(div().text_size(px(11.)).child(s.context_label()))
                .child(div().text_size(px(13.)).font_weight(FontWeight::BOLD).truncate().child(s.context_name.clone())))
            .child(icon_btn("pl-more", "more", 24., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.player_menu(cx)))))
        // ジャケット：窓の高さに合わせて最大 480（正方形のまま縮める）
        .child(div().flex_1().min_h_0().w_full().flex().items_center().justify_center().py_4()
            .child(div().size(px(side)).rounded(px(8.)).overflow_hidden().child(cover(&s.image, side, false, c))))
        .child(div().w_full().max_w(px(560.)).flex().flex_col().gap_2()
            // 曲名・アーティスト・お気に入り
            .child(div().flex().items_center().gap_3()
                .child(div().flex_1().min_w_0().flex().flex_col()
                    .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).truncate().child(s.title.clone()))
                    .child(div().text_size(px(16.)).text_color(rgb(c.sub)).truncate().child(s.artist.clone())))
                .child(icon_btn("pl-like", if s.liked { "check" } else { "add" }, 28., if s.liked { c.accent } else { c.fg }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_like(cx)))))
            // シーク：線 4、つまみ 12。ドラッグ中は表示だけ動かし、離したら送る
            .child(seek_track(root, 16., cx)
                .child(div().w_full().h(px(4.)).rounded_full().bg(rgba(0xFFFFFF4D)).child(div().h_full().w(relative(f)).rounded_full().bg(rgb(c.fg))))
                .child(div().absolute().left(relative(f)).ml(px(-6.)).size(px(12.)).rounded_full().bg(rgb(c.fg))))
            .child(div().flex().justify_between().text_size(px(11.)).text_color(rgb(c.sub)).child(fmt_time(shown)).child(fmt_time(dur)))
            // 操作：shuffle・前・再生・次・repeat
            .child(div().flex().items_center().justify_between().mt_1()
                .child(icon_btn("pl-shuffle", "shuffle", 24., if s.shuffle { c.accent } else { c.fg }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_shuffle(cx))))
                .child(icon_btn("pl-prev", "prev", 34., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.simple("prev", cx))))
                .child(div().id("pl-play").size(px(66.)).rounded_full().bg(rgb(c.fg)).flex().items_center().justify_center().cursor_pointer()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_play(cx)))
                    .child(icon(if s.playing { "pause" } else { "play" }).size(px(30.)).text_color(rgb(c.bg))))
                .child(icon_btn("pl-next", "next", 34., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.simple("next", cx))))
                .child(div().relative().child(icon_btn("pl-repeat", "repeat", 24., if s.repeat > 0 { c.accent } else { c.fg }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cycle_repeat(cx))))
                    .when(s.repeat == 2, |d| d.child(div().absolute().top(px(2.)).right(px(2.)).text_size(px(9.)).font_weight(FontWeight::BOLD).text_color(rgb(c.accent)).child("1")))))
            // 下段：デバイス・共有・キュー
            .child(div().flex().items_center().mt_2()
                .child(icon_btn("pl-device", "device", 20., if s.device.is_empty() { c.fg } else { c.accent }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Devices, cx))))
                .when(!s.device.is_empty(), |d| d.child(div().text_size(px(12.)).text_color(rgb(c.accent)).child(s.device.clone())))
                .child(div().flex_1())
                .children(crate::ui::volume::volume(root, "pl-volume", rgb(c.fg), cx).map(|d| d.w(px(180.)).mr_3()))
                .child(icon_btn("pl-share", "share", 20., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.share(cx))))
                .child(icon_btn("pl-queue", "queue", 20., c.fg).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Queue, cx)))))).into_any_element() };
    let extras = div().w_full().max_w(px(560.)).px_4().pb(px(48.)).flex().flex_col().gap_4()
        .children(crate::ui::lyrics::card(root, s, cx))
        .children(about_card(root, cx))
        .children(next_card(root, s, cx));
    // 重ねた画面なので、下の画面に押したことを届けない
    div().size_full().relative().bg(rgb(c.bg)).text_color(rgb(c.fg)).occlude()
        // Glass の歌詞・キューの面では、下に続くものを出さない（流すのはその面の中だけ）
        .child(div().id("pl-scroll").size_full().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&root.player_scroll).flex().flex_col().items_center().child(main).when(!c.glass || root.nav.pane == 0, |d| d.child(extras)))
        .when(root.nav.lyrics, |d| d.child(crate::ui::lyrics::full(root, s, cx)))
        .into_any_element()
}

/// 「アーティストについて」（画像・名前・月間リスナー・フォロー・紹介 3 行）
fn about_card(root: &Root, cx: &mut Context<Root>) -> Option<gpui::AnyElement> {
    let a = root.about.as_ref().and_then(|(_, a)| a.as_ref()).filter(|a| !a.name.is_empty())?;
    let c = root.colors;
    let on = root.follow_on.get(&a.uri).copied().unwrap_or(a.saved);
    let (open_uri, follow_uri) = (a.uri.clone(), a.uri.clone());
    Some(div().id("about-card").w_full().rounded(px(10.)).overflow_hidden().bg(rgb(0x242424)).cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.open(&open_uri, cx)))
        .child(div().w_full().h(px(200.)).relative()
            .child(crate::ui::pic::pic(&a.image, px(0.)).size_full())
            .child(div().absolute().top_4().left_4().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).child(crate::i18n::tr("アーティストについて", "About the artist"))))
        .child(div().p_4().flex().flex_col()
            .child(div().flex().items_center().gap_3()
                .child(div().flex_1().min_w_0().flex().flex_col()
                    .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).child(a.name.clone()))
                    .when(a.listeners > 0, |d| d.child(div().text_size(px(13.)).text_color(rgb(c.sub)).child(crate::model::listeners_label(a.listeners)))))
                .child(div().id("about-follow").px_4().py(px(7.)).rounded_full().bg(rgba(0xFFFFFF33)).text_size(px(13.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.follow_artist(&follow_uri, !on, cx); }))
                    .child(if on { crate::i18n::tr("フォロー中", "Following") } else { crate::i18n::tr("フォローする", "Follow") })))
            .when(!a.bio.is_empty(), |d| d.child(div().pt(px(10.)).text_size(px(14.)).line_height(px(20.)).text_color(rgb(c.sub)).line_clamp(3).child(a.bio.clone()))))
        .into_any_element())
}

/// 「次に再生」（いまの曲の次）
fn next_card(root: &Root, s: &crate::bridge::PlayerState, _cx: &mut Context<Root>) -> Option<gpui::AnyElement> {
    let t = root.next_up.as_ref().filter(|(u, _)| *u == s.uri).and_then(|(_, t)| t.as_ref())?;
    let c = root.colors;
    Some(div().w_full().rounded(px(10.)).bg(rgb(0x242424)).p_4()
        .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).child(crate::i18n::tr("次に再生", "Next in queue")))
        .child(div().pt_3().flex().items_center().gap_3()
            .child(cover(&t.image, 48., false, c))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(15.)).text_color(rgb(0xFFFFFF)).truncate().child(t.title.clone()))
                .child(div().text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(t.artist.clone()))))
        .into_any_element())
}
