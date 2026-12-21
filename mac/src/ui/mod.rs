pub mod home;
pub mod input;
pub mod library;
pub mod mini_player;
pub mod page;
pub mod player;
pub mod search;
pub mod parts;
pub mod sidebar;

use crate::Root;
use crate::nav::Tab;
use gpui::{AnyElement, Context};

/// 真ん中の画面。全画面プレーヤー → 積んだページ → タブの画面 の順に、上にあるものを出す
pub fn content(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    if let Some(uri) = root.nav.top() { let uri = uri.to_string(); return page::page(root, &uri, cx); }
    if root.nav.tab == Tab::Home { return home::home(root, cx); }
    if root.nav.tab == Tab::Library { return library::library(root, cx); }
    search::search(root, cx)
}
