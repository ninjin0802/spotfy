// 橋から読むもの：ホーム・ライブラリ・ページ・新着・最近
use crate::*;

impl Root {
    pub(crate) fn reload_library(&mut self, cx: &mut Context<Self>) {
        self.run(api::library(&self.bridge), "library", cx, |this, l, _| {
            let _ = this.store.cache_set("library", &serde_json::Value::from(l.iter().map(Card::to_json).collect::<Vec<_>>()).to_string());
            this.library = l;
        });
    }

    /// 準備ができたら、ホーム・ライブラリ・検索のタイルを読み直す
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.run(api::user(&self.bridge), "user", cx, |this, u, _| {
            if let Some(u) = &u { let _ = this.store.cache_set("user", &u.to_json()); }
            this.user = u;
        });
        self.run(api::home(&self.bridge, ""), "home:", cx, |this, h, _| {
            let _ = this.store.cache_set("home", &h.to_json().to_string());
            this.home = Some(h);
        });
        ui::pic::forget_failed(cx);
        self.read_browse_news(cx);
        self.reload_library(cx);
        self.run(api::browse(&self.bridge), "browse", cx, |this, b, _| {
            let _ = this.store.cache_set("browse", &serde_json::Value::from(b.iter().map(Card::to_json).collect::<Vec<_>>()).to_string());
            this.browse = b;
        });
    }

    /// 橋の呼び出しを待ち、済んだら Root を書き換える。失敗は key を failed に入れ、ログに残す
    pub(crate) fn run<T: 'static>(&mut self, f: impl std::future::Future<Output = Result<T, BridgeError>> + 'static, key: &str, cx: &mut Context<Self>, done: impl FnOnce(&mut Root, T, &mut Context<Root>) + 'static) {
        let key = key.to_string();
        self.failed.remove(&key);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = f.await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(v) => done(this, v, cx),
                    Err(e) => { note(&this.log, "bridge.error", &format!("{key} {e:?}")); this.failed.insert(key); }
                }
                cx.notify();
            });
        }).detach();
    }

    /// ページを読む。覚えていれば先に出ていて、裏で差し替える
    pub(crate) fn load_page(&mut self, uri: &str, cx: &mut Context<Self>) {
        let u = uri.to_string();
        self.run(api::page(&self.bridge, uri), uri, cx, move |this, p, cx| { this.want_art(&p.image, cx); this.pages.put_as(&u, p); });
    }

    /// ホームのチップを替える。覚えていなければ読む
    pub(crate) fn set_facet(&mut self, facet: &str, cx: &mut Context<Self>) {
        self.facet = facet.to_string();
        if !facet.is_empty() {
            let f = facet.to_string();
            self.run(api::home(&self.bridge, facet), &format!("home:{facet}"), cx, move |this, h, _| { this.feeds.insert(f, h); });
        }
        cx.notify();
    }

    /// 「見つける」を出していれば、新着を読む
    pub(crate) fn read_browse_news(&mut self, cx: &mut Context<Self>) {
        if self.nav.tab == Tab::Browse && self.ready { self.run(api::whats_new(&self.bridge, "music"), "news:music", cx, |this, l, _| { this.news.insert("music", l); }); }
    }

    /// ページのライブラリへの出し入れ（アーティストはフォロー）
    pub(crate) fn follow_page(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        let u = uri.to_string();
        self.run(api::follow(&self.bridge, uri, on), "follow", cx, move |this, _, _| this.pages.update(&u, |p| p.saved = on));
    }

    /// 見えているフィードのカードのアルバムを読む（読んだもの・読み中のものは何もしない）
    // shortcut: 新着は一覧の全部を一度に読む。多くて重いなら、見えている所だけにする
    pub(crate) fn want_feed(&mut self, cx: &mut Context<Self>) {
        let feed = if self.facet.is_empty() { self.home.as_ref() } else { self.feeds.get(&self.facet) };
        let mut uris: Vec<String> = if self.nav.top().is_none() && self.nav.tab == Tab::Home {
            feed.map(|h| h.shelves.iter().filter(|s| s.feed).filter_map(|s| s.items.first()).map(|c| c.uri.clone()).collect()).unwrap_or_default()
        } else { vec![] };
        if self.nav.top() == Some("app:news") { uris.extend(self.news.get(self.news_type).into_iter().flatten().map(|c| c.uri.clone())); }
        for u in uris.into_iter().filter(|u| u.starts_with("spotify:album:")) {
            if self.feed_pages.contains_key(&u) { continue; }
            self.feed_pages.insert(u.clone(), None);
            let f = api::page(&self.bridge, &u);
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let r = f.await;
                let _ = this.update(cx, |this, cx| match r {
                    Ok(p) => { this.feed_pages.insert(u, Some(p)); cx.notify(); }
                    Err(e) => note(&this.log, "bridge.error", &format!("feed {e:?}")),
                });
            }).detach();
        }
    }

    /// フィードのカードの＋／✓。表示を先に替え、失敗したら戻す
    pub(crate) fn feed_follow(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        let set = |this: &mut Self, v: bool| if let Some(Some(p)) = this.feed_pages.get_mut(uri) { p.saved = v; };
        set(self, on);
        let (u, f) = (uri.to_string(), api::follow(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("follow {e:?}")); if let Some(Some(p)) = this.feed_pages.get_mut(&u) { p.saved = !on; } cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    pub(crate) fn open_recents(&mut self, cx: &mut Context<Self>) {
        self.nav.open("app:recents");
        self.run(api::recents(&self.bridge), "recents", cx, |this, (l, raw), _| { let _ = this.store.cache_set("recents", &raw); this.recents = Some(l); });
        cx.notify();
    }

    pub(crate) fn load_news(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        self.news_type = kind;
        self.run(api::whats_new(&self.bridge, kind), &format!("news:{kind}"), cx, move |this, l, _| { this.news.insert(kind, l); });
        cx.notify();
    }

    /// 今日の日付と、Mac の時差（起動したときに読んだもの）
    pub(crate) fn today(&self) -> (time::Date, time::UtcOffset) {
        let o = self.log.offset();
        (time::OffsetDateTime::now_utc().to_offset(o).date(), o)
    }
}
