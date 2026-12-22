// 画面から呼ぶ Root の操作。役割ごとに分ける（Root の中身と描画は main.rs）
mod go;
mod load;
mod menu;
mod playback;
mod profile;
mod queue;
mod search;
mod settings;
mod song;

use crate::*;

impl Root {
    /// 裏の結果を待ち、Root を書き換えて描き直す
    pub(crate) fn then<T: 'static>(&self, f: impl std::future::Future<Output = T> + 'static, cx: &mut Context<Self>, done: impl FnOnce(&mut Root, T, &mut Context<Root>) + 'static) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = f.await;
            let _ = this.update(cx, |this, cx| { done(this, r, cx); cx.notify(); });
        }).detach();
    }

    pub(crate) fn bridge_error(&self, key: &str, e: &BridgeError) { note(&self.log, "bridge.error", &format!("{key} {e:?}")); }

    /// 橋の呼び出しを待ち、済んだら Root を書き換える。失敗は key を failed に入れ、ログに残す
    pub(crate) fn run<T: 'static>(&mut self, f: impl std::future::Future<Output = Result<T, BridgeError>> + 'static, key: &str, cx: &mut Context<Self>, done: impl FnOnce(&mut Root, T, &mut Context<Root>) + 'static) {
        let key = key.to_string();
        self.failed.remove(&key);
        self.then(f, cx, move |this, r, cx| match r {
            Ok(v) => done(this, v, cx),
            Err(e) => { this.bridge_error(&key, &e); this.failed.insert(key); }
        });
    }

    /// 表示を先に替えた操作。失敗したら undo で戻す
    pub(crate) fn attempt<T: 'static>(&self, f: impl std::future::Future<Output = Result<T, BridgeError>> + 'static, key: &'static str, cx: &mut Context<Self>, undo: impl FnOnce(&mut Root) + 'static) {
        self.then(f, cx, move |this, r, _| if let Err(e) = r { this.bridge_error(key, &e); undo(this); });
        cx.notify();
    }
}
