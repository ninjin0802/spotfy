// Glass のテーマ（Apple Music の見た目）の画面。色と中身は Android の Glass.kt・GlassPages.kt・GlassLibrary.kt、並びと寸法は Mac の「ミュージック」（macOS 26 以降）に合わせる
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::library_view::{Sort, short_sub, view, with_liked};
use crate::model::{Card, Page, Shelf, Track, songs_footer};
use crate::theme::Colors;
use crate::ui::library::lib_cover;
use crate::ui::menu::MenuTarget;
use crate::ui::parts::{hex, loading_dots, placeholder};
use gpui::{AnyElement, App, ClickEvent, Context, FontWeight, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb, rgba};

/// 角の丸い画像（無ければ Card2 の四角）。size が None なら幅いっぱいの正方形
pub fn art(url: &str, size: Option<f32>, radius: f32, round: bool, c: Colors) -> gpui::Div {
    let r = px(if round { 9999. } else { radius });
    let d = div().flex_none().bg(rgb(c.card2)).rounded(r);
    let d = match size { Some(s) => d.size(px(s)), None => d.w_full().aspect_square() };
    d.when(!url.is_empty(), |d| d.child(crate::ui::pic::pic(url, r).size_full()))
}

/// 大きな見出し（28 太字）。右に action。上に帯が無いので、ここをつかんで窓を動かせる
pub fn title(text: &str, action: Option<AnyElement>) -> AnyElement {
    super::window_drag(div().id("title")).w_full().pl(px(20.)).pr_4().pt(px(18.)).pb_2().flex().items_center()
        .child(div().flex_1().min_w_0().text_size(px(28.)).font_weight(FontWeight::BOLD).truncate().child(text.to_string()))
        .children(action).into_any_element()
}

/// 節の見出し（17 太字と「＞」）
pub fn section_title(text: &str, c: Colors) -> AnyElement {
    div().px(px(20.)).pt(px(20.)).pb_2().flex().items_center()
        .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).truncate().child(text.to_string()))
        .child(icon("chevron").ml_1().flex_none().size(px(13.)).text_color(rgb(c.sub))).into_any_element()
}

fn row_line(left: f32, c: Colors) -> gpui::Div { div().ml(px(left)).h(px(1.)).bg(c.hairline()) }

/// 横に流れる棚（画像 165）
pub fn shelf(key: &str, s: &Shelf, c: Colors, cx: &mut Context<Root>) -> AnyElement {
    if s.items.is_empty() { return div().into_any_element(); }
    let cards = s.items.iter().enumerate().map(|(i, card)| {
        let uri = card.uri.clone();
        div().id(SharedString::from(format!("{key}-{i}"))).w(px(165.)).flex_none().flex().flex_col().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .child(art(&card.image, Some(165.), 10., card.round, c))
            .child(div().w_full().pt(px(6.)).text_size(px(13.)).truncate().when(card.round, |d| d.text_center()).child(card.title.clone()))
            .when(!card.subtitle.is_empty() && !card.round, |d| d.child(div().text_size(px(12.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone())))
    });
    div().flex().flex_col()
        .when(!s.title.is_empty(), |d| d.child(section_title(&s.title, c)))
        .child(div().id(SharedString::from(format!("{key}-row"))).flex().gap_3().px(px(20.)).overflow_x_scroll().restrict_scroll_to_axis().children(cards))
        .into_any_element()
}

/// 「あなたへのおすすめ」：縦長のカード（250×330）。ジャケットが下の色の帯へ溶ける
pub fn picks(items: &[Card], root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let cards = items.iter().enumerate().map(|(i, card)| {
        let (uri, color) = (card.uri.clone(), root.art_of(&card.image));
        div().w(px(250.)).flex_none().flex().flex_col()
            .child(div().h(px(24.)).pl(px(2.)).text_size(px(13.)).text_color(rgb(c.sub)).truncate().child(card.subtitle.clone()))
            .child(div().id(("pick", i)).w_full().h(px(330.)).relative().rounded(px(16.)).bg(rgb(color)).cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
                .when(!card.image.is_empty(), |d| d.child(crate::ui::pic::pic(&card.image, gpui::Corners { top_left: px(16.), top_right: px(16.), ..Default::default() }).w_full().h(px(250.))))
                .child(div().absolute().top(px(170.)).left_0().right_0().h(px(81.)).bg(linear_gradient(180., linear_color_stop(rgba(color << 8), 0.), linear_color_stop(rgb(color), 1.))))
                .child(div().absolute().bottom_0().left_0().right_0().px_4().py(px(18.)).text_center().text_size(px(17.)).line_height(px(21.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).line_clamp(2).child(card.title.clone())))
    });
    div().flex().flex_col()
        .child(section_title(tr("あなたへのおすすめ", "Top Picks for You"), c))
        .child(div().id("picks").flex().gap_3().px(px(20.)).overflow_x_scroll().restrict_scroll_to_axis().children(cards))
        .into_any_element()
}

/// ジャンルのタイル（電話は 2 列。窓は 3 列で、左下に名前）
pub fn genre_tiles(tiles: &[Card], c: Colors, cx: &mut Context<Root>) -> AnyElement {
    let tiles = tiles.iter().map(|t| {
        let uri = t.uri.clone();
        div().id(SharedString::from(format!("gt-{}", t.uri))).min_w_0().h(px(125.)).rounded(px(12.)).relative().cursor_pointer().bg(rgb(hex(&t.subtitle).unwrap_or(c.card2)))
            .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .when(!t.image.is_empty(), |d| d.child(crate::ui::pic::pic(&t.image, px(6.)).absolute().top(px(10.)).right(px(10.)).size(px(56.))))
            .child(div().absolute().left_0().right_0().bottom_0().p_3().text_size(px(15.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).line_clamp(2).child(t.title.clone()))
    });
    div().grid().grid_cols(3).gap(px(10.)).px_4().children(tiles).into_any_element()
}

/// 「見つける」：フォロー中のアーティストの新着と、ジャンル
pub fn browse(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let fresh = root.news.get("music").filter(|l| !l.is_empty()).map(|l| Shelf { title: tr("新着", "New releases").into(), items: l.clone(), feed: false });
    div().id("browse").size_full().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot())
        .child(title(tr("見つける", "New"), None))
        .children(fresh.map(|s| shelf("fresh", &s, c, cx)))
        .when(!root.browse.is_empty(), |d| d
            .child(div().pl_4().pt_6().pb_3().text_size(px(17.)).font_weight(FontWeight::BOLD).child(tr("ジャンル", "Browse by category")))
            .child(genre_tiles(&root.browse, c, cx)))
        .into_any_element()
}

pub fn kinds() -> [(&'static str, &'static str, &'static str); 4] {
    [
        ("playlist", tr("プレイリスト", "Playlists"), "playlist"),
        ("artist", tr("アーティスト", "Artists"), "mic"),
        ("album", tr("アルバム", "Albums"), "album"),
        ("show", tr("ポッドキャスト", "Podcasts"), "podcast"),
    ]
}

/// ライブラリ：サイドバーで選んだ種類（無ければ最近追加した項目）を、ジャケットの格子で出す
pub fn library(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let kind = root.lib.filter.and_then(|f| kinds().into_iter().find(|(k, _, _)| *k == f));
    let all = with_liked(&root.library);
    let cards = match kind { Some((k, _, _)) => view(&all, Some(k), Sort::Recent, ""), None => all.into_iter().skip(1).collect() };
    let grid = cards.iter().map(|card| {
        let uri = card.uri.clone();
        let sub = if card.kind == "liked" { root.user_name() } else { short_sub(card) };
        div().id(SharedString::from(format!("gg-{}", card.uri))).min_w_0().flex().flex_col().cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open(&uri, cx)))
            .child(if matches!(card.kind.as_str(), "liked" | "your-episodes") { lib_cover(card, None, c) } else { art(&card.image, None, 8., card.round, c).into_any_element() })
            .child(div().pt(px(6.)).text_size(px(13.)).truncate().when(card.round, |d| d.text_center()).child(card.title.clone()))
            .when(!card.round, |d| d.child(div().text_size(px(12.)).text_color(rgb(c.sub)).truncate().child(sub)))
    });
    let add = div().id("lib-add").p_2().cursor_pointer().on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(cx.listener(|this, _, _, cx| this.open_create(cx)))
        .child(icon("add").size(px(20.)).text_color(rgb(c.accent))).into_any_element();
    div().id(SharedString::from(format!("glass-lib-{}", root.lib.filter.unwrap_or("")))).size_full().overflow_y_scroll().restrict_scroll_to_axis().pb(c.foot())
        .child(title(kind.map_or(tr("最近追加した項目", "Recently Added"), |(_, label, _)| label), Some(add)))
        .child(div().grid().grid_cols(4).gap_x(px(16.)).gap_y(px(18.)).px(px(20.)).pt_2().children(grid))
        .into_any_element()
}

/// ミニプレーヤー：画面の下に浮くカプセル（Mac の「ミュージック」と同じ並び：操作・曲・歌詞とキューと音量）
pub fn mini(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let s = root.state.as_ref().filter(|s| s.has);
    let on = |x: bool| if x { c.accent } else { c.fg };
    let btn = |id: &'static str, name: &'static str, size: f32, color: u32| div().id(id).size(px(30.)).flex_none().flex().items_center().justify_center().rounded_full().cursor_pointer().hover(|s| s.bg(c.hover())).child(icon(name).size(px(size)).text_color(rgb(color)));
    let (title, artist) = match s {
        Some(s) => (s.title.clone(), if s.device.is_empty() { s.artist.clone() } else { s.device.clone() }),
        None => ((if root.ready { tr("再生していません", "Nothing playing") } else { tr("読み込み中…", "Loading…") }).to_string(), String::new()),
    };
    let remote = s.is_some_and(|s| !s.device.is_empty());
    let progress = s.filter(|s| s.dur > 0.).map_or(0., |s| (s.position_now() / s.dur).clamp(0., 1.) as f32);
    let track = div().id("mini").flex_1().min_w_0().h(px(44.)).flex().items_center().gap(px(9.)).cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| if this.state.as_ref().is_some_and(|s| s.has) { this.nav.open_player(); cx.notify(); }))
        .child(art(s.map_or("", |s| s.image.as_str()), Some(36.), 6., false, c))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(12.)).line_height(px(15.)).font_weight(FontWeight::SEMIBOLD).truncate().child(title))
            .child(div().text_size(px(11.)).line_height(px(14.)).text_color(rgb(if remote { c.accent } else { c.sub })).truncate().child(artist))
            .child(div().mt(px(3.)).h(px(3.)).w_full().rounded_full().bg(c.hairline()).child(div().h_full().w(relative(progress)).rounded_full().bg(rgb(c.sub)))));
    div().absolute().left_0().right_0().bottom_0().h(px(92.)).flex().items_end().justify_center().px_4().pb(px(14.))
        .bg(linear_gradient(180., linear_color_stop(rgba(c.bg << 8), 0.), linear_color_stop(rgba(c.bg << 8 | 0xE6), 1.)))
        .child(div().w_full().max_w(px(860.)).h(px(56.)).rounded_full().occlude().bg(c.panel()).border_1().border_color(c.hairline()).shadow_lg().px(px(14.)).flex().items_center().gap(px(2.))
            .child(btn("mini-shuffle", "shuffle", 15., on(s.is_some_and(|s| s.shuffle))).on_click(cx.listener(|this, _, _, cx| this.toggle_shuffle(cx))))
            .child(btn("mini-prev", "prev", 20., c.fg).on_click(cx.listener(|this, _, _, cx| this.simple("prev", cx))))
            .child(btn("mini-play", if s.is_some_and(|s| s.playing) { "pause" } else { "play" }, 24., c.fg).size(px(36.)).on_click(cx.listener(|this, _, _, cx| this.toggle_play(cx))))
            .child(btn("mini-next", "next", 20., c.fg).on_click(cx.listener(|this, _, _, cx| this.simple("next", cx))))
            .child(btn("mini-repeat", "repeat", 15., on(s.is_some_and(|s| s.repeat > 0))).on_click(cx.listener(|this, _, _, cx| this.cycle_repeat(cx))))
            .child(track.mx_2())
            .when(s.is_some(), |d| d
                .child(btn("mini-more", "more", 16., c.fg).on_click(cx.listener(|this, _, _, cx| this.player_menu(cx))))
                .child(btn("mini-lyrics", "lyrics", 16., c.fg).on_click(cx.listener(|this, _, _, cx| this.open_pane(1, cx))))
                .child(btn("mini-queue", "queue", 16., c.fg).on_click(cx.listener(|this, _, _, cx| this.open_pane(2, cx)))))
            .child(btn("mini-device", "device", 16., on(remote)).on_click(cx.listener(|this, _, _, cx| this.open_sheet(crate::ui::sheet::Sheet::Devices, cx))))
            .children(crate::ui::volume::volume(root, "mini-volume", rgb(c.fg), cx).map(|d| d.w(px(120.)).flex_none().ml_1())))
        .into_any_element()
}

/// 丸いボタン（ページの上の戻る・追加・その他）
fn circle(id: &'static str, name: &'static str, over_photo: bool, c: Colors) -> Stateful<gpui::Div> {
    let (bg, fg) = if over_photo { (rgba(0x00000066), 0xFFFFFF) } else { (rgba(c.surface2 << 8 | 0xE6), c.fg) };
    div().id(id).size(px(32.)).flex_none().rounded_full().bg(bg).border_1().border_color(c.hairline()).on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).flex().items_center().justify_center().cursor_pointer()
        .child(icon(name).size(px(16.)).text_color(rgb(fg)))
}

/// 上の帯。見出しが隠れるまで流したら、地と真ん中の名前を出す
fn top_bar(root: &Root, p: Option<&Page>, photo: bool, scrolled: bool, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let photo = photo && !scrolled;
    let right = p.filter(|p| !p.uri.contains(":collection")).map(|p| {
        let (uri, saved) = (p.uri.clone(), p.saved);
        let target = MenuTarget::Page { uri: p.uri.clone(), title: p.title.clone(), subtitle: if p.artist.is_empty() { p.subtitle.clone() } else { p.artist.clone() }, image: p.image.clone(), artist_uri: p.artist_uri.clone(), artist: p.artist.clone() };
        [circle("page-follow", if saved { "check" } else { "add" }, photo, c).on_click(cx.listener(move |this, _, _, cx| this.follow_page(&uri, !saved, cx))),
            circle("page-more", "more", photo, c).on_click(cx.listener(move |this, _, _, cx| this.open_menu(target.clone(), cx)))]
    });
    super::window_drag(div().id("page-bar")).absolute().top_0().left_0().right_0().h(px(52.)).px_3().flex().items_center().gap_2()
        .when(scrolled, |d| d.bg(rgba(c.surface << 8 | 0xF2)).border_b_1().border_color(c.hairline()))
        .child(div().w(px(96.)).child(circle("page-back", "back", photo, c).on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)))))
        .child(div().flex_1().min_w_0().text_center().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).truncate().when_some(p.filter(|_| scrolled), |d, p| d.child(p.title.clone())))
        .child(div().w(px(96.)).flex().justify_end().gap_2().children(right.into_iter().flatten()))
        .into_any_element()
}

fn play(p: &Page, shuffle: bool, cx: &mut Context<Root>) -> Box<dyn Fn(&ClickEvent, &mut Window, &mut App)> {
    let uri = p.uri.clone();
    Box::new(cx.listener(move |this, _: &ClickEvent, _, cx| this.play_all(&uri, shuffle, cx)))
}

/// アルバム・プレイリスト・アーティスト（ジャンルは Classic の形のまま）
pub fn page(root: &Root, uri: &str, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let Some(p) = root.pages.peek(uri) else {
        let body = if root.failed.contains(uri) { placeholder(tr("読み込めませんでした", "Couldn't load"), c) } else { loading_dots(c, 300.) };
        return div().size_full().relative().child(body).child(top_bar(root, None, false, false, cx)).into_any_element();
    };
    let photo = p.kind == "artist" && p.header && !p.image.is_empty();
    let scrolled = -f32::from(root.page_scroll.offset().y) > if photo { 300. } else { 180. };
    let pill = |id: &'static str, name: &'static str, label: &'static str, f: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>| {
        div().id(id).w(px(120.)).h(px(32.)).rounded_full().bg(rgb(c.accent)).text_color(rgb(c.on_accent)).flex().items_center().justify_center().gap(px(6.)).cursor_pointer().on_click(f)
            .child(icon(name).size(px(13.)).text_color(rgb(c.on_accent)))
            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(label))
    };
    let pills = (!p.tracks.is_empty()).then(|| div().flex_none().flex().gap(px(10.))
        .child(pill("pill-play", "play", tr("再生", "Play"), play(p, false, cx)))
        .child(pill("pill-shuffle", "shuffle", tr("シャッフル", "Shuffle"), play(p, true, cx))));
    let head = if photo {
        div().w_full().h(px(360.)).relative()
            .child(crate::ui::pic::pic(&p.image, px(0.)).size_full())
            .child(div().absolute().inset_0().bg(linear_gradient(180., linear_color_stop(rgba(0), 0.55), linear_color_stop(rgba(0x0000008C), 1.))))
            .child(div().absolute().left(px(20.)).right(px(90.)).bottom(px(20.)).text_size(px(34.)).line_height(px(40.)).font_weight(FontWeight::BOLD).text_color(rgb(0xFFFFFF)).line_clamp(2).child(p.title.clone()))
            .child(div().id("page-play").absolute().right_4().bottom_4().size(px(52.)).rounded_full().bg(rgb(c.accent)).flex().items_center().justify_center().cursor_pointer()
                .on_click(play(p, false, cx)).child(icon("play").size(px(24.)).text_color(rgb(0xFFFFFF))))
    } else {
        let who = if p.artist.is_empty() { p.subtitle.split(" • ").next().unwrap_or("").to_string() } else { p.artist.clone() };
        // 名前の下に種類と年。副題にもう年が入っていれば足さない
        let year: String = Some(p.date.chars().take(4).collect::<String>()).filter(|y| !p.subtitle.contains(y.as_str())).unwrap_or_default();
        let meta = [if p.artist.is_empty() { "" } else { p.subtitle.as_str() }, &year].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let artist = p.artist_uri.clone();
        let cover = if p.image.is_empty() {
            div().size(px(220.)).flex_none().rounded(px(10.)).bg(linear_gradient(135., linear_color_stop(rgb(0x450AF5), 0.), linear_color_stop(rgb(0xC4EFD9), 1.))).flex().items_center().justify_center().child(icon("heartFill").size(px(96.)).text_color(rgb(0xFFFFFF)))
        } else { art(&p.image, Some(220.), 10., p.round, c).shadow_lg() };
        // Mac の「ミュージック」と同じく、ジャケットを左、名前とボタンを右（ボタンは下の端にそろえる）
        div().w_full().pt(px(60.)).pb(px(18.)).px(px(20.)).flex().gap(px(24.))
            .child(cover)
            .child(div().flex_1().min_w_0().h(px(220.)).flex().flex_col()
                .child(div().flex_1().min_h_0().overflow_hidden().flex().flex_col().justify_center()
                    .child(div().w_full().text_size(px(26.)).line_height(px(32.)).font_weight(FontWeight::BOLD).line_clamp(2).child(p.title.clone()))
                    .when(!who.is_empty(), |d| d.child(div().id("page-artist").pt(px(2.)).text_size(px(20.)).text_color(rgb(c.accent)).truncate().child(who)
                        .when(!artist.is_empty(), |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.open(&artist, cx))))))
                    .when(!meta.is_empty(), |d| d.child(div().pt_1().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c.sub)).truncate().child(meta)))
                    .when(!p.description.is_empty(), |d| d.child(div().pt_2().text_size(px(12.)).line_height(px(16.)).text_color(rgb(c.sub)).line_clamp(2).child(p.description.clone()))))
                .children(pills))
    };
    div().size_full().relative()
        .child(div().id("page-scroll").size_full().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&root.page_scroll)
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
            .child(head)
            .when(photo && !p.tracks.is_empty(), |d| d.child(div().pl(px(20.)).pt_1().pb(px(6.)).text_size(px(17.)).font_weight(FontWeight::BOLD).child(tr("トップソング", "Top Songs"))))
            .children(p.tracks.iter().enumerate().map(|(i, t)| track_row(root, p, i, t, cx)))
            .when(!p.tracks.is_empty(), |d| d.child(div().pl(px(20.)).pt(px(14.)).pb_2().text_size(px(13.)).text_color(rgb(c.sub)).child(songs_footer(p))))
            .children(p.shelves.iter().enumerate().map(|(i, s)| shelf(&format!("pg-{i}"), s, c, cx)))
            .child(div().h(c.foot())))
        .child(top_bar(root, Some(p), photo, scrolled, cx))
        .into_any_element()
}

/// 曲の行。アルバムは番号、ほかはジャケット。再生中の曲には棒の印
fn track_row(root: &Root, p: &Page, i: usize, t: &Track, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let s = root.state.as_ref().filter(|s| s.uri == t.uri);
    let bars = |color: u32| s.map(|s| bars(s.position_now(), s.playing, color));
    let album = p.kind == "album";
    let (page, uri, artist) = (p.uri.clone(), t.uri.clone(), p.kind == "artist");
    let (track, liked) = (t.clone(), p.uri.contains(":collection").then_some(true));
    let lead = if album {
        div().w(px(30.)).flex_none().text_size(px(13.)).text_color(rgb(c.sub)).map(|d| match bars(c.accent) { Some(b) => d.child(b), None => d.child((i + 1).to_string()) })
    } else {
        div().mr_3().flex_none().relative().child(art(&t.image, Some(36.), 5., false, c))
            .when_some(bars(0xFFFFFF), |d, b| d.child(div().absolute().inset_0().rounded(px(5.)).bg(rgba(0x00000066)).flex().items_center().justify_center().child(b)))
    };
    div().id(("gtr", i)).w_full().flex().flex_col().cursor_pointer().hover(|s| s.bg(c.hover()))
        .on_click(cx.listener(move |this, _, _, cx| {
            let f = if artist { crate::api::play(&this.bridge, &uri, None) } else { crate::api::play(&this.bridge, &page, Some(&uri)) };
            this.run(f, "play", cx, |_, _, _| {});
        }))
        .child(div().w_full().h(px(if album { 38. } else { 48. })).pl(px(20.)).pr_2().flex().items_center()
            .child(lead)
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().text_size(px(13.)).truncate().child(t.title.clone()))
                .when(!album && !t.artist.is_empty(), |d| d.child(div().text_size(px(12.)).text_color(rgb(c.sub)).truncate().child(t.artist.clone()))))
            .child(div().id(("gtr-more", i)).size(px(36.)).flex_none().flex().items_center().justify_center()
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.open_menu(MenuTarget::Track { track: track.clone(), liked }, cx); }))
                .child(icon("more").size(px(16.)).text_color(rgb(c.accent)))))
        .child(row_line(if album { 50. } else { 68. }, c))
        .into_any_element()
}

/// 再生中の印（3 本の棒）。高さは再生位置から決め、止まっていれば低くそろえる。動きは再生中の描き直し（250 ms）に任せる
fn bars(pos: f64, playing: bool, color: u32) -> AnyElement {
    div().size(px(16.)).flex().items_end().gap(px(2.)).children((0..3).map(move |i| {
        let h = if playing { 0.65 + 0.35 * (pos / (120. + i as f64 * 40.) + i as f64 * 2.).sin() } else { 0.35 };
        div().flex_1().h(relative(h as f32)).rounded(px(1.)).bg(rgb(color))
    })).into_any_element()
}
