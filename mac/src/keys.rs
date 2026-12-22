// キーボードのショートカットと、メニューバー。割り当ては公式の Spotify と macOS の決まりに合わせる
use crate::i18n::tr;
use crate::nav::Tab;
use crate::Root;
use gpui::{App, Context, Div, KeyBinding, Menu, MenuItem, OsAction, actions, prelude::*};

actions!(spotfy, [
    Quit, HideApp, HideOthers, OpenSettings, Undo, Redo, Cut, Copy, Paste, SelectAll,
    TogglePlay, PlayPause, Next, Prev, Forward, Rewind, VolumeUp, VolumeDown, Shuffle, Repeat, Like,
    Back, Find, NewPlaylist, GoHome, GoSearch, GoLibrary, GoBrowse,
    CloseWindow, Minimize, FullScreen,
]);

/// ⇧→・⇧← で動かす ms
const SEEK: f64 = 5_000.0;

pub fn keys() -> Vec<KeyBinding> {
    // 修飾キーの無いキーと、文字を打てるキーは、入力欄の外でだけ効かせる
    let outside = Some("!TextInput");
    let mut all = vec![
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", HideApp, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        KeyBinding::new("space", TogglePlay, outside),
        KeyBinding::new("cmd-right", Next, None),
        KeyBinding::new("cmd-left", Prev, None),
        KeyBinding::new("shift-right", Forward, None),
        KeyBinding::new("shift-left", Rewind, None),
        KeyBinding::new("cmd-up", VolumeUp, None),
        KeyBinding::new("cmd-down", VolumeDown, None),
        KeyBinding::new("cmd-s", Shuffle, None),
        KeyBinding::new("cmd-r", Repeat, None),
        KeyBinding::new("alt-shift-b", Like, outside),
        KeyBinding::new("cmd-[", Back, None),
        KeyBinding::new("escape", Back, None),
        KeyBinding::new("cmd-f", Find, None),
        KeyBinding::new("cmd-k", Find, None),
        KeyBinding::new("cmd-n", NewPlaylist, None),
        KeyBinding::new("cmd-1", GoHome, None),
        KeyBinding::new("cmd-2", GoSearch, None),
        KeyBinding::new("cmd-3", GoLibrary, None),
        KeyBinding::new("cmd-4", GoBrowse, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("ctrl-cmd-f", FullScreen, None),
    ];
    // 条件の無い割り当てとは、あとに置いたほうが勝つ。入力欄の中では ⌘←→（行の端へ）と ⇧←→（選ぶ）を先に効かせる
    all.extend(crate::ui::input::keys());
    all
}

pub fn menus() -> Vec<Menu> {
    vec![
        Menu::new("spotfy").items([
            MenuItem::action(tr("設定…", "Settings…"), OpenSettings),
            MenuItem::separator(),
            MenuItem::action(tr("spotfy を隠す", "Hide spotfy"), HideApp),
            MenuItem::action(tr("ほかを隠す", "Hide Others"), HideOthers),
            MenuItem::separator(),
            MenuItem::action(tr("spotfy を終了", "Quit spotfy"), Quit),
        ]),
        Menu::new(tr("ファイル", "File")).items([
            MenuItem::action(tr("プレイリストやフォルダを作成…", "New Playlist or Folder…"), NewPlaylist),
            MenuItem::separator(),
            MenuItem::action(tr("ウインドウを閉じる", "Close Window"), CloseWindow),
        ]),
        // macOS では ⌘V などが「編集」メニューを通って入力欄（ログインのページ）に届く。無いと貼り付けできない
        Menu::new(tr("編集", "Edit")).items([
            MenuItem::os_action(tr("取り消す", "Undo"), Undo, OsAction::Undo),
            MenuItem::os_action(tr("やり直す", "Redo"), Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action(tr("カット", "Cut"), Cut, OsAction::Cut),
            MenuItem::os_action(tr("コピー", "Copy"), Copy, OsAction::Copy),
            MenuItem::os_action(tr("ペースト", "Paste"), Paste, OsAction::Paste),
            MenuItem::os_action(tr("すべてを選択", "Select All"), SelectAll, OsAction::SelectAll),
            MenuItem::separator(),
            MenuItem::action(tr("検索", "Search"), Find),
        ]),
        Menu::new(tr("表示", "View")).items([
            MenuItem::action(tr("ホーム", "Home"), GoHome),
            MenuItem::action(tr("検索のページ", "Search Page"), GoSearch),
            MenuItem::action(tr("マイライブラリ", "Your Library"), GoLibrary),
            MenuItem::action(tr("見つける", "Browse"), GoBrowse),
            MenuItem::separator(),
            MenuItem::action(tr("戻る", "Back"), Back),
            MenuItem::separator(),
            MenuItem::action(tr("フルスクリーン", "Full Screen"), FullScreen),
        ]),
        Menu::new(tr("再生", "Playback")).items([
            // スペースをメニューに割り当てると、入力欄で打った空白まで取られる。キーの無い PlayPause を使う
            MenuItem::action(tr("再生／一時停止（スペース）", "Play / Pause (Space)"), PlayPause),
            MenuItem::action(tr("次の曲", "Next"), Next),
            MenuItem::action(tr("前の曲", "Previous"), Prev),
            MenuItem::action(tr("5 秒進める", "Seek Forward"), Forward),
            MenuItem::action(tr("5 秒戻す", "Seek Backward"), Rewind),
            MenuItem::separator(),
            MenuItem::action(tr("シャッフル", "Shuffle"), Shuffle),
            MenuItem::action(tr("リピート", "Repeat"), Repeat),
            MenuItem::separator(),
            MenuItem::action(tr("音量を上げる", "Volume Up"), VolumeUp),
            MenuItem::action(tr("音量を下げる", "Volume Down"), VolumeDown),
        ]),
        Menu::new(tr("ウインドウ", "Window")).items([
            MenuItem::action(tr("しまう", "Minimize"), Minimize),
        ]),
    ]
}

/// 窓が無くても・隠れていても効くもの
pub fn on_app(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
}

/// 窓の中で効くもの。ログインのページを出しているあいだ（!ready）は窓の操作だけにし、ページの入力欄のキーを取らない
pub fn on_keys(d: Div, ready: bool, glass: bool, cx: &mut Context<Root>) -> Div {
    // 名前が 1 つも無いと、「!TextInput」の条件が成り立たない
    let d = d.key_context("Root")
        .on_action(cx.listener(|this, _: &CloseWindow, _, cx| this.close(cx)))
        .on_action(|_: &Minimize, window, _| window.minimize_window())
        .on_action(|_: &FullScreen, window, _| window.toggle_fullscreen());
    if !ready { return d; }
    d.on_action(cx.listener(|this, _: &TogglePlay, _, cx| this.toggle_play(cx)))
        .on_action(cx.listener(|this, _: &PlayPause, _, cx| this.toggle_play(cx)))
        .on_action(cx.listener(|this, _: &Next, _, cx| this.simple("next", cx)))
        .on_action(cx.listener(|this, _: &Prev, _, cx| this.simple("prev", cx)))
        .on_action(cx.listener(|this, _: &Forward, _, cx| this.seek_by(SEEK, cx)))
        .on_action(cx.listener(|this, _: &Rewind, _, cx| this.seek_by(-SEEK, cx)))
        .on_action(cx.listener(|this, _: &VolumeUp, _, cx| this.step_volume(true, cx)))
        .on_action(cx.listener(|this, _: &VolumeDown, _, cx| this.step_volume(false, cx)))
        .on_action(cx.listener(|this, _: &Shuffle, _, cx| this.toggle_shuffle(cx)))
        .on_action(cx.listener(|this, _: &Repeat, _, cx| this.cycle_repeat(cx)))
        .on_action(cx.listener(|this, _: &Like, _, cx| this.toggle_like(cx)))
        .on_action(cx.listener(|this, _: &Back, window, cx| this.go_back(window, cx)))
        .on_action(cx.listener(|this, _: &OpenSettings, window, cx| { this.uncover(window, cx); this.open_settings("", cx); }))
        .on_action(cx.listener(|this, _: &Find, window, cx| { this.uncover(window, cx); this.select(Tab::Search, cx); this.start_typing(window, cx); }))
        .on_action(cx.listener(|this, _: &NewPlaylist, window, cx| { this.uncover(window, cx); this.open_create(cx); }))
        .on_action(cx.listener(|this, _: &GoHome, window, cx| { this.uncover(window, cx); this.select(Tab::Home, cx); }))
        .on_action(cx.listener(|this, _: &GoSearch, window, cx| { this.uncover(window, cx); this.select(Tab::Search, cx); }))
        .on_action(cx.listener(|this, _: &GoLibrary, window, cx| { this.uncover(window, cx); this.select(Tab::Library, cx); }))
        // 「見つける」は Glass だけにある。Classic ではメニューも選べない
        .when(glass, |d| d.on_action(cx.listener(|this, _: &GoBrowse, window, cx| { this.uncover(window, cx); this.select(Tab::Browse, cx); })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_valid_and_unique() {
        // KeyBinding::new は、読めない書き方なら落ちる
        let mut seen: Vec<String> = keys().iter().map(|k| format!("{:?} {} {}", k.keystrokes()[0].modifiers(), k.keystrokes()[0].key(), k.predicate().is_some_and(|p| p.to_string() == "TextInput"))).collect();
        let n = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), n, "同じキーを 2 つに割り当てない");
    }

    /// 入力欄の中（typing）か外で、そのキーがどの操作になるか
    fn action(key: &'static str, typing: bool) -> Option<&'static str> {
        let map = gpui::Keymap::new(keys());
        let ctx: Vec<_> = ["Root", "TextInput"][..if typing { 2 } else { 1 }].iter().map(|c| gpui::KeyContext::parse(c).unwrap()).collect();
        let (found, _) = map.bindings_for_input(&[gpui::Keystroke::parse(key).unwrap()], &ctx);
        found.first().map(|b| b.action().name())
    }

    #[test]
    fn typing_keeps_editing_keys() {
        for (key, inside, outside) in [
            ("cmd-right", Some("text_input::End"), Some("spotfy::Next")),
            ("cmd-left", Some("text_input::Home"), Some("spotfy::Prev")),
            ("shift-right", Some("text_input::SelectRight"), Some("spotfy::Forward")),
            ("shift-left", Some("text_input::SelectLeft"), Some("spotfy::Rewind")),
            ("space", None, Some("spotfy::TogglePlay")),
            ("alt-shift-b", None, Some("spotfy::Like")),
            ("cmd-k", Some("spotfy::Find"), Some("spotfy::Find")),
        ] {
            assert_eq!((action(key, true), action(key, false)), (inside, outside), "{key}");
        }
    }

    // メニューのキーは入力欄より先に効くことがあるので、文字を打つキーをメニューに出さない
    #[test]
    fn menu_never_takes_typing_keys() {
        for m in menus() {
            for i in m.items {
                let MenuItem::Action { action, .. } = i else { continue };
                for k in keys().iter().filter(|k| k.action().partial_eq(action.as_ref())) {
                    let s = &k.keystrokes()[0];
                    let types = !s.modifiers().platform && !["left", "right", "escape"].contains(&s.key());
                    assert!(!types, "{} は入力欄で打てなくなる", action.name());
                }
            }
        }
    }
}
