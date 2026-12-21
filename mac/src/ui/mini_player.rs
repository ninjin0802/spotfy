// 窓の下のミニプレーヤー。曲名・アーティストと、前へ・再生／一時停止・次へ
use crate::bridge::PlayerState;
use crate::icons::icon;
use crate::theme::Colors;
use gpui::{App, ClickEvent, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

/// ボタンを押したときに、bridge.js のメソッド名（prev・toggle・next）を渡す
pub fn mini_player(s: Option<&PlayerState>, ready: bool, c: Colors, on: Rc<dyn Fn(&'static str, &mut App)>) -> impl IntoElement {
    let (title, artist) = match s {
        Some(s) if s.has => (s.title.clone(), s.artist.clone()),
        _ if ready => ("再生していません".to_string(), String::new()),
        _ => ("読み込み中…".to_string(), String::new()),
    };
    let playing = s.is_some_and(|s| s.playing);
    let button = |id: &'static str, label: &'static str, method: &'static str| {
        let on = on.clone();
        div().id(id).size(px(40.)).flex().items_center().justify_center().rounded_full().cursor_pointer()
            .hover(|st| st.bg(rgb(0x2A2A2A)))
            .on_click(move |_: &ClickEvent, _: &mut Window, cx: &mut App| on(method, cx))
            .child(icon(label).size(px(24.)).text_color(rgb(c.fg)))
    };
    div().flex().items_center().gap_4().h(px(72.)).px_4().bg(rgb(0x181818)).border_t_1().border_color(rgb(0x282828))
        .child(div().flex_1().flex().flex_col().overflow_hidden()
            .child(div().text_color(rgb(c.fg)).truncate().child(title))
            .child(div().text_sm().text_color(rgb(c.sub)).truncate().child(artist)))
        .child(div().flex().items_center().gap_2()
            .child(button("prev", "prev", "prev"))
            .child(button("toggle", if playing { "pause" } else { "play" }, "toggle"))
            .child(button("next", "next", "next")))
        .child(div().flex_1())
}
