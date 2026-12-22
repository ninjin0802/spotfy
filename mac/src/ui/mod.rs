pub mod create;
pub mod devices;
pub mod drawer;
pub mod glass;
pub mod glass_player;
pub mod home;
pub mod input;
pub mod library;
pub mod lyrics;
pub mod menu;
pub mod mini_player;
pub mod page;
pub mod pic;
pub mod player;
pub mod profile;
pub mod queue;
pub mod recents;
pub mod search;
pub mod settings;
pub mod sheet;
pub mod parts;
pub mod sidebar;
pub mod timer;
pub mod volume;

use crate::Root;
use crate::nav::Tab;
use gpui::{AnyElement, Context};

/// 窓の上の帯の高さ（Classic と、ログインのページを出しているとき）
pub const BAR: f32 = 40.;

/// つかむと窓が動き、2 回押すと Mac の設定どおり拡大・しまう（帯を自分で描くので、自分で受ける）
pub fn window_drag<E: gpui::InteractiveElement>(e: E) -> E {
    e.on_mouse_down(gpui::MouseButton::Left, |e, window, _| if e.click_count == 2 { window.titlebar_double_click() } else { window.start_window_move() })
}

/// 真ん中の画面。全画面プレーヤー → 積んだページ → タブの画面 の順に、上にあるものを出す
pub fn content(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    if let Some(id) = root.nav.top().and_then(|u| u.strip_prefix("app:profile:")) { let id = id.to_string(); return profile::profile(root, &id, cx); }
    if let Some((id, which)) = root.nav.top().and_then(|u| u.strip_prefix("app:follows:")).and_then(|r| r.rsplit_once(':')) {
        let (id, followers) = (id.to_string(), which == "true");
        return profile::follows(root, &id, followers, cx);
    }
    if root.nav.top() == Some("app:recents") { return recents::recents(root, cx); }
    if root.nav.top() == Some("app:news") { return recents::whats_new(root, cx); }
    if let Some(page) = root.nav.top().and_then(|u| u.strip_prefix("app:settings")) { return settings::settings(root, page.trim_start_matches(':'), cx); }
    if let Some(uri) = root.nav.top() { let uri = uri.to_string();
        if root.colors.glass && uri.split(':').nth(1) != Some("genre") { return glass::page(root, &uri, cx); }
        return page::page(root, &uri, cx);
    }
    if root.nav.tab == Tab::Home { return home::home(root, cx); }
    if root.nav.tab == Tab::Library { return if root.colors.glass { glass::library(root, cx) } else { library::library(root, cx) }; }
    if root.nav.tab == Tab::Browse { return glass::browse(root, cx); }
    search::search(root, cx)
}

/// いまのシートの中身（それぞれの段で作る）
pub fn sheet_body(root: &Root, sh: &sheet::Sheet, cx: &mut Context<Root>) -> AnyElement {
    if *sh == sheet::Sheet::Queue { return queue::queue_sheet(root, cx); }
    if *sh == sheet::Sheet::Devices { return devices::devices_sheet(root, cx); }
    if *sh == sheet::Sheet::Timer { return timer::timer_sheet(root, cx); }
    if *sh == sheet::Sheet::EditProfile { return sheet::sheet(Some(crate::i18n::tr("プロフィールを編集", "Edit profile")), profile::edit_sheet(root, cx), root.colors, cx); }
    if let sheet::Sheet::Menu(t) = sh {
        let body = menu::menu(root, t, cx);
        return if root.colors.glass { sheet::floating(body, root.colors, cx) } else { sheet::sheet(None, body, root.colors, cx) };
    }
    sheet::sheet(None, create::create(root, cx), root.colors, cx)
}

#[cfg(test)]
mod tests {
    // gpui は初めのままだと、縦に流した動きを横の棚に（横の動きを縦の画面に）使う。付け忘れると棚が勝手に左右へ動く
    #[test]
    fn every_scroller_keeps_to_its_axis() {
        for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui")).unwrap() {
            let path = f.unwrap().path();
            if path.ends_with("mod.rs") { continue; }
            for (i, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                for call in ["overflow_x_scroll()", "overflow_y_scroll()"] {
                    assert_eq!(line.matches(call).count(), line.matches(&format!("{call}.restrict_scroll_to_axis()")).count(), "{}:{}", path.display(), i + 1);
                }
            }
        }
    }
}
