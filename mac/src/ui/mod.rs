pub mod drawer;
pub mod home;
pub mod input;
pub mod library;
pub mod mini_player;
pub mod page;
pub mod player;
pub mod recents;
pub mod search;
pub mod settings;
pub mod sheet;
pub mod parts;
pub mod sidebar;

use crate::Root;
use crate::nav::Tab;
use gpui::{AnyElement, Context, prelude::*};

/// 真ん中の画面。全画面プレーヤー → 積んだページ → タブの画面 の順に、上にあるものを出す
pub fn content(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    if root.nav.top() == Some("app:recents") { return recents::recents(root, cx); }
    if root.nav.top() == Some("app:news") { return recents::whats_new(root, cx); }
    if let Some(page) = root.nav.top().and_then(|u| u.strip_prefix("app:settings")) { return settings::settings(root, page.trim_start_matches(':'), cx); }
    if let Some(uri) = root.nav.top() { let uri = uri.to_string(); return page::page(root, &uri, cx); }
    if root.nav.tab == Tab::Home { return home::home(root, cx); }
    if root.nav.tab == Tab::Library { return library::library(root, cx); }
    search::search(root, cx)
}

/// いまのシートの中身（それぞれの段で作る）
pub fn sheet_body(root: &Root, sh: &sheet::Sheet, cx: &mut Context<Root>) -> AnyElement {
    let body = gpui::div().p_4().child(format!("{sh:?}")).into_any_element();
    sheet::sheet(None, body, root.colors, cx)
}
