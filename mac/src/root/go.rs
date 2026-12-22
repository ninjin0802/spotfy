// 画面の行き来：ページ・シート・全画面プレーヤー・戻る・お知らせ
use crate::*;

impl Root {
    /// カードを押したとき（Android の open と同じ）
    pub(crate) fn open(&mut self, uri: &str, cx: &mut Context<Self>) {
        match model::route(uri) {
            Route::Profile(u) => self.open_profile(model::profile_id(&u), cx),
            Route::Folder(_) => note(&self.log, "ui.todo", "folder"),
            Route::Page(u) => { self.nav.open(&u); self.page_scroll.set_offset(gpui::Point::default()); self.load_page(&u, cx); }
            Route::Play(u) => self.run(api::play(&self.bridge, &u, None), "play", cx, |_, _, _| {}),
        }
        cx.notify();
    }

    pub(crate) fn select(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.nav.select(tab);
        self.read_browse_news(cx);
        cx.notify();
    }

    /// 上に重ねたもの（シート・サイドメニュー）を閉じ、入力欄からも抜ける。キーで画面を替える前に呼ぶ
    pub(crate) fn uncover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        self.drawer_open = false;
        window.focus(&self.focus, cx);
    }

    /// 窓を閉じる（赤いボタン・⌘W）。終わらずに隠すだけ（Dock のアイコンで戻る）。background がオフなら一時停止する
    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        if !self.background.get() { self.simple("pause", cx); }
        cx.hide();
    }

    /// 戻る（⌘[・Esc・マウスの戻る）。シート → 全画面プレーヤー → …。ライブラリ内の検索を開いていれば、ページより後に閉じる
    pub(crate) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.take().is_some() { cx.notify(); return; }
        if std::mem::take(&mut self.drawer_open) { cx.notify(); return; }
        if self.nav.player_open && std::mem::take(&mut self.nav.lyrics) { cx.notify(); return; }
        let lib_query = !self.nav.player_open && self.nav.tab == Tab::Library && self.nav.top().is_none() && self.lib.query.take().is_some();
        let page = !self.nav.player_open && self.nav.top().is_some();
        // Glass のライブラリで開いた種類の一覧も、ホームへ戻る前に閉じる
        let kind = self.colors.glass && !self.nav.player_open && self.nav.tab == Tab::Library && self.nav.top().is_none() && self.lib.filter.take().is_some();
        if lib_query || kind || self.nav.back() {
            // shortcut: ページのスクロールはひとつを使い回すので、戻ったら一番上から。前の位置を戻すならページごとに覚える
            if page { self.page_scroll.set_offset(gpui::Point::default()); }
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub(crate) fn open_sheet(&mut self, sh: ui::sheet::Sheet, cx: &mut Context<Self>) {
        if sh == ui::sheet::Sheet::Queue { self.queue_edit = false; self.load_queue(cx); }
        if sh == ui::sheet::Sheet::Devices && self.sheet != Some(sh.clone()) { self.dev_failed = None; self.poll_devices(cx); }
        self.sheet = Some(sh);
        cx.notify();
    }

    /// メニューを閉じ、プレーヤーも閉じてページを開く
    pub(crate) fn go_to(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.sheet = None;
        self.nav.player_open = false;
        self.open(uri, cx);
    }

    /// Glass のプレーヤーの面を替える。出ている面をもう一度選んだらジャケットに戻る
    pub(crate) fn set_pane(&mut self, pane: u8, cx: &mut Context<Self>) {
        self.nav.pane = if self.nav.pane == pane { 0 } else { pane };
        self.player_scroll.set_offset(gpui::Point::default());
        self.lyrics_shown.set(None);
        if self.nav.pane == 2 { self.load_queue(cx); }
        cx.notify();
    }

    /// ミニプレーヤーの歌詞・キューのボタン（Glass）：その面でプレーヤーを開く
    pub(crate) fn open_pane(&mut self, pane: u8, cx: &mut Context<Self>) { self.open_player(cx); self.set_pane(pane, cx); }

    /// 全画面プレーヤーを、いちばん上から開く
    pub(crate) fn open_player(&mut self, cx: &mut Context<Self>) {
        if !self.state.as_ref().is_some_and(|s| s.has) { return; }
        self.nav.open_player();
        self.player_scroll.set_offset(gpui::Point::default());
        // つまみをつかんだまま閉じていたら、忘れる
        self.seek.dragging = None;
        cx.notify();
    }

    /// サイドバーの「ライブラリ」の行（Glass）。kind が None なら最近追加した項目
    pub(crate) fn open_kind(&mut self, kind: Option<&'static str>, cx: &mut Context<Self>) {
        self.nav.select_root(Tab::Library);
        self.lib.filter = kind;
        cx.notify();
    }

    /// 設定を開く（page が "" なら一覧）。開いている設定の上に同じものは積まない
    pub(crate) fn open_settings(&mut self, page: &str, cx: &mut Context<Self>) {
        let uri = if page.is_empty() { "app:settings".to_string() } else { format!("app:settings:{page}") };
        if self.nav.top() != Some(uri.as_str()) { self.nav.open(&uri); }
        if page == "quality" { self.read_bitrate(cx); }
        cx.notify();
    }

    /// 下に少しのあいだお知らせを出す
    pub(crate) fn toast(&mut self, text: &str, cx: &mut Context<Self>) {
        self.toast = Some(toast::Toast::new(text, Instant::now()));
        self.then(cx.background_executor().timer(toast::SHOW), cx, |this, _, _| if this.toast.as_ref().is_some_and(|t| !t.visible(Instant::now())) { this.toast = None; });
        cx.notify();
    }
}
