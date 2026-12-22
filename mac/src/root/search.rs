// 検索
use crate::*;

impl Root {
    /// 検索欄を開く：最近の検索を読み、入力欄にフォーカス
    pub(crate) fn start_typing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.typing = true;
        self.search_input.update(cx, |i, cx| i.clear(window, cx));
        window.focus(&self.search_input.read(cx).focus_handle(cx), cx);
        self.run(api::recent(&self.bridge), "recent", cx, |this, r, _| this.search.recent = r);
        cx.notify();
    }

    /// 打つたびに呼ばれる。220 ms 打たなければ検索し、古い返事は捨てる
    pub(crate) fn on_query(&mut self, q: String, cx: &mut Context<Self>) {
        let seq = self.search.deb.bump();
        self.search.query = q.clone();
        if q.is_empty() { self.search.results.clear(); self.search.busy = false; cx.notify(); return; }
        self.search.busy = true;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(debounce::WAIT).await;
            let Ok(Some(fut)) = this.update(cx, |this, _| this.search.deb.is_current(seq).then(|| api::search(&this.bridge, &q))) else { return };
            let r = fut.await;
            let _ = this.update(cx, |this, cx| {
                if !this.search.deb.is_current(seq) { return; }
                this.search.busy = false;
                match r { Ok(v) => this.search.results = v, Err(e) => note(&this.log, "bridge.error", &format!("search {e:?}")) }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    /// 検索結果を選んだ：最近の検索に足してから開く
    pub(crate) fn pick(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.run(api::save_recent(&self.bridge, uri), "saveRecent", cx, |_, _, _| {});
        self.open(uri, cx);
    }

    pub(crate) fn remove_recent(&mut self, uri: &str, cx: &mut Context<Self>) {
        self.search.recent.retain(|c| c.uri != uri);
        self.run(api::remove_recent(&self.bridge, uri), "removeRecent", cx, |_, _, _| {});
        cx.notify();
    }
}
