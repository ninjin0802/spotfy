pub mod home;
pub mod library;
pub mod mini_player;
pub mod page;
pub mod player;
pub mod parts;
pub mod sidebar;

use crate::Root;
use crate::nav::Tab;
use gpui::{AnyElement, Context, div, prelude::*, rgb};

/// 真ん中の画面。全画面プレーヤー → 積んだページ → タブの画面 の順に、上にあるものを出す
pub fn content(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    if let Some(uri) = root.nav.top() { let uri = uri.to_string(); return page::page(root, &uri, cx); }
    if root.nav.tab == Tab::Home { return home::home(root, cx); }
    if root.nav.tab == Tab::Library { return library::library(root, cx); }
    let label = match (root.nav.top(), root.nav.tab) {
        (Some(uri), _) => uri.to_string(),
        (None, Tab::Home) => "home".into(),
        (None, Tab::Search) => "search".into(),
        (None, Tab::Library) => "library".into(),
    };
    div().size_full().flex().items_center().justify_center().text_color(rgb(c.sub)).child(label).into_any_element()
}
