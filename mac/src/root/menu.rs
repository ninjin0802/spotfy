// 「⋮」のメニューと、作成のシート
use crate::*;

impl Root {
    /// 全画面プレーヤーの「⋮」
    pub(crate) fn player_menu(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_ref() else { return };
        let track = model::Track { uri: s.uri.clone(), title: s.title.clone(), artist: s.artist.clone(), image: s.image.clone(), dur: 0 };
        self.open_menu(ui::menu::MenuTarget::Track { track, liked: None }, cx);
    }

    /// 「⋮」のメニューを開く。曲ならアルバム・アーティスト・お気に入りか、ページならライブラリにあるかを裏で調べる
    pub(crate) fn open_menu(&mut self, t: ui::menu::MenuTarget, cx: &mut Context<Self>) {
        (self.menu_info, self.menu_go, self.menu_lib) = (None, None, None);
        let sh = ui::sheet::Sheet::Menu(t.clone());
        let want = sh.clone();
        match t {
            ui::menu::MenuTarget::Track { track, .. } => {
                let f = api::track_info(&self.bridge, &track.uri);
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let r = f.await.ok();
                    let _ = this.update(cx, |this, cx| {
                        if this.sheet.as_ref() != Some(&want) { return; }
                        this.menu_info = Some(r);
                        if let Some(album) = this.menu_go.take() { this.menu_go_to(album, cx); }
                        cx.notify();
                    });
                }).detach();
            }
            ui::menu::MenuTarget::Page { uri, .. } => {
                let f = api::in_library(&self.bridge, &uri);
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let r = f.await;
                    let _ = this.update(cx, |this, cx| { if let Err(e) = &r { note(&this.log, "bridge.error", &format!("inLibrary {e:?}")); }
                        let r = r.ok(); if this.sheet.as_ref() == Some(&want) { this.menu_lib = r; cx.notify(); } });
                }).detach();
            }
        }
        self.open_sheet(sh, cx);
    }

    /// 曲メニューの「アルバムに移動」「アーティストに移動」。調べ中なら、済んでから動く
    pub(crate) fn menu_go_to(&mut self, album: bool, cx: &mut Context<Self>) {
        let Some(info) = &self.menu_info else { self.menu_go = Some(album); return };
        let uri = info.as_ref().map(|i| if album { i.album.clone() } else { i.artist.clone() }).unwrap_or_default();
        if uri.is_empty() {
            self.toast(if album { tr("アルバムが見つかりませんでした", "Couldn't find the album") } else { tr("アーティストが見つかりませんでした", "Couldn't find the artist") }, cx);
            return;
        }
        self.go_to(&uri, cx);
    }

    /// メニューの操作：先に閉じ、済んだらお知らせ
    pub(crate) fn menu_act(&mut self, f: impl std::future::Future<Output = Result<serde_json::Value, BridgeError>> + 'static, key: &str, done: &'static str, cx: &mut Context<Self>) {
        self.sheet = None;
        self.run(f, key, cx, move |this, _, cx| this.toast(done, cx));
    }

    /// リンクをクリップボードへ
    pub(crate) fn copy_link(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.sheet = None;
        let Some(url) = model::share_url(uri) else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
        self.toast(tr("リンクをコピーしました", "Link copied"), cx);
    }

    /// ライブラリの「＋」：作成のシート
    pub(crate) fn open_create(&mut self, cx: &mut Context<Self>) {
        self.create_kind = None;
        self.open_sheet(ui::sheet::Sheet::Create, cx);
    }

    /// 作るものを選んだ：名前の欄に決まりの名前を入れてフォーカス
    pub(crate) fn name_new(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.create_kind = Some(kind);
        let name = if kind == "playlist" { tr("マイプレイリスト", "My playlist") } else { tr("新しいフォルダ", "New folder") };
        self.create_input.update(cx, |i, cx| i.set_text(name, window, cx));
        window.focus(&self.create_input.focus_handle(cx), cx);
        cx.notify();
    }

    /// 名前を付けて作る（空なら作らない）。プレイリストは作ったらそのページを開く
    pub(crate) fn create_now(&mut self, cx: &mut Context<Self>) {
        let name = self.create_input.read(cx).text().trim().to_string();
        let Some(kind) = self.create_kind.filter(|_| !name.is_empty()) else { return };
        self.sheet = None;
        let done = if i18n::is_ja() { format!("「{name}」を作成しました") } else { format!("Created \"{name}\"") };
        let bridge = self.bridge.clone();
        let f = async move {
            if kind == "playlist" { api::create_playlist(&bridge, &name).await } else { api::create_folder(&bridge, &name).await.map(|_| String::new()) }
        };
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = f.await;
            let _ = this.update(cx, |this, cx| match r {
                Ok(uri) => { this.toast(&done, cx); this.reload_library(cx); if !uri.is_empty() { this.open(&uri, cx); } }
                Err(e) => { note(&this.log, "bridge.error", &format!("create {e:?}")); this.toast(tr("作成できませんでした", "Couldn't create it"), cx); }
            });
        }).detach();
        cx.notify();
    }
}
