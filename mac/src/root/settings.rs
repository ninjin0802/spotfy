// 設定・音量・ログアウト
use crate::*;

impl Root {
    pub(crate) fn setting(&self, name: &str, fallback: &str) -> String { self.store.get(name, fallback) }

    pub(crate) fn volume(&self) -> f32 { self.volume_drag.map_or_else(|| settings::volume_value(&self.setting("volume", "1")), |(_, v)| v) }

    /// 音量バーを動かした。すぐ鳴る音に効かせ、覚えるのは離したとき
    pub(crate) fn volume_move(&mut self, drag: ui::volume::Drag, cx: &mut Context<Self>) {
        self.volume_drag = Some(drag);
        self.tell_setting("volume", &format!("{:.3}", drag.1));
        cx.notify();
    }

    pub(crate) fn volume_release(&mut self, cx: &mut Context<Self>) {
        if let Some((_, v)) = self.volume_drag.take() { self.set_setting("volume", &format!("{v:.3}"), cx); }
    }

    /// 音量を 1 段上げ下げする（⌘↑・⌘↓）。ほかのデバイスで再生しているときは、音量バーと同じく変えない
    pub(crate) fn step_volume(&mut self, up: bool, cx: &mut Context<Self>) {
        if self.state.as_ref().is_some_and(|s| !s.device.is_empty()) { return; }
        let v = settings::volume_step(self.volume(), up);
        self.set_setting("volume", &format!("{v:.3}"), cx);
    }

    /// ページ（shim.js）に設定の値を知らせる
    pub(crate) fn tell_setting(&self, name: &str, value: &str) {
        let js = serde_json::json!([name, value]);
        self.web.eval(&format!("window.__native && __native.applySetting && __native.applySetting.apply(null, {js})"));
    }

    /// 設定を変える。ページ（shim.js）にも知らせ、すぐ効くものは当てる
    pub(crate) fn set_setting(&mut self, name: &str, value: &str, cx: &mut Context<Self>) {
        if let Err(e) = self.store.set(name, value) { note(&self.log, "settings.save", &e.to_string()); }
        self.tell_setting(name, value);
        match name {
            "gapless" | "crossfade" | "quality" => self.apply_playback(cx),
            "accent" | "amoled" | "theme" => {
                self.colors = pick_colors(&self.store, self.light);
                icons::set_glass(self.colors.glass);
                // Glass のホームには絞り込みが無く、Classic には「見つける」が無い
                if self.colors.glass { self.facet.clear(); } else { self.nav.leave_browse(); }
            }
            "lang" => { i18n::set_lang(value); cx.set_menus(keys::menus()); }
            "background" => self.background.set(value != "false"),
            _ => {}
        }
        if name == "quality" { self.read_bitrate(cx); }
        cx.notify();
    }

    /// 再生の設定を橋に当てる（準備ができたときと、設定を変えたとき。Android の MainActivity と同じ）
    pub(crate) fn apply_playback(&mut self, cx: &mut Context<Self>) {
        if !self.ready { return; }
        let on = self.setting("gapless", "true") == "true";
        let sec = settings::crossfade_value(&self.setting("crossfade", "0"));
        let level = self.setting("quality", "auto");
        self.run(api::act(&self.bridge, "gapless", serde_json::json!({"on": on})), "gapless", cx, |_, _, _| {});
        self.run(api::act(&self.bridge, "crossfade", serde_json::json!({"sec": sec})), "crossfade", cx, |_, _, _| {});
        self.run(api::act(&self.bridge, "quality", serde_json::json!({"level": level})), "quality", cx, |_, _, _| {});
    }

    pub(crate) fn read_bitrate(&mut self, cx: &mut Context<Self>) {
        self.bitrate = None;
        self.run(api::act(&self.bridge, "bitrate", serde_json::json!({})), "bitrate", cx, |this, v, _| this.bitrate = Some(v.as_i64().unwrap_or(0)));
    }

    /// WebKit のデータ（Cookie など）を消して、ログインの画面を出す
    pub(crate) fn logout(&mut self, cx: &mut Context<Self>) {
        // Android と同じく、前のアカウントの覚えと記録も消す（設定は残す）
        self.web.logout();
        // 待っている返事が、消したあとの覚えに書き戻さないように
        self.bridge.reset();
        self.ready = false;
        if let Err(e) = self.store.clear_cache() { note(&self.log, "cache.clear", &e.to_string()); }
        self.log.clear();
        note(&self.log, "account.logout", "");
        self.logged_in = Some(false);
        self.nav = Nav::default();
        (self.state, self.home, self.user, self.recents, self.queue, self.about, self.next_up, self.lyrics) = (None, None, None, None, None, None, None, None);
        (self.library, self.browse) = (vec![], vec![]);
        self.feeds.clear(); self.profiles.clear(); self.follows.clear(); self.follow_on.clear(); self.news.clear(); self.feed_pages.clear();
        self.pages = PageCache::default();
        cx.notify();
    }

    pub(crate) fn reveal_log(&self) {
        let _ = std::process::Command::new("open").arg("-R").arg(self.log.path()).spawn();
    }
}
