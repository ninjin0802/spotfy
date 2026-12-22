// 再生の操作と、おやすみタイマー・デバイス
use crate::*;

impl Root {
    /// ページを全部再生（Glass の「再生」「シャッフル」）。シャッフルの切り替えに失敗しても、再生はする
    pub(crate) fn play_all(&mut self, uri: &str, shuffle: bool, cx: &mut Context<Self>) {
        let Some((target, track)) = self.pages.peek(uri).and_then(model::play_target) else { return };
        let bridge = self.bridge.clone();
        self.run(async move {
            let _ = api::shuffle(&bridge, shuffle).await;
            api::play(&bridge, &target, track.as_deref()).await
        }, "play", cx, |_, _, _| {});
    }

    /// 再生／一時停止。表示を先に替える（失敗しても、次に橋から来る状態で正しくなる）
    pub(crate) fn toggle_play(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        let was = s.playing;
        s.pos = s.position_now();
        s.received_at = Instant::now();
        s.playing = !was;
        self.run(api::toggle(&self.bridge, was), "toggle", cx, |_, _, _| {});
        cx.notify();
    }

    /// 引数の無い操作（next・prev）
    pub(crate) fn simple(&mut self, method: &'static str, cx: &mut Context<Self>) {
        // まだ送っていないキーのシークを、次の曲に当てない
        if matches!(method, "next" | "prev") { self.seek_keys.bump(); self.seek.dragging = None; }
        self.run(api::act(&self.bridge, method, serde_json::json!({})), method, cx, |_, _, _| {});
    }

    pub(crate) fn toggle_like(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut().filter(|s| s.has) else { return };
        s.liked = !s.liked;
        let (uri, on) = (s.uri.clone(), s.liked);
        self.run(api::like(&self.bridge, &uri, on), "like", cx, |_, _, _| {});
        cx.notify();
    }

    pub(crate) fn toggle_shuffle(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        s.shuffle = !s.shuffle;
        let on = s.shuffle;
        self.run(api::shuffle(&self.bridge, on), "shuffle", cx, |_, _, _| {});
        cx.notify();
    }

    pub(crate) fn cycle_repeat(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_mut() else { return };
        s.repeat = (s.repeat + 1) % 3;
        let m = s.repeat as u8;
        self.run(api::repeat(&self.bridge, m), "repeat", cx, |_, _, _| {});
        cx.notify();
    }

    /// シークのつまみを離した
    pub(crate) fn seek_release(&mut self, cx: &mut Context<Self>) {
        let dur = self.state.as_ref().map(|s| s.dur.max(0.0) as u64).unwrap_or(0);
        let Some(ms) = self.seek.release(dur) else { return };
        if let Some(s) = self.state.as_mut() { s.pos = ms as f64; s.received_at = Instant::now(); }
        self.run(api::seek(&self.bridge, ms), "seek", cx, |_, _, _| {});
        cx.notify();
    }

    /// 少し進める・戻す（⇧→・⇧←）。続けて押したら、止まってから 1 回だけ送る
    pub(crate) fn seek_by(&mut self, delta_ms: f64, cx: &mut Context<Self>) {
        let Some(s) = self.state.as_ref().filter(|s| s.has) else { return };
        let uri = s.uri.clone();
        self.seek.nudge(s, delta_ms);
        let seq = self.seek_keys.bump();
        self.then(cx.background_executor().timer(debounce::WAIT), cx, move |this, _, cx| {
            if !this.seek_keys.is_current(seq) { return; }
            // 待つあいだに曲が替わっていたら送らない
            if this.state.as_ref().is_some_and(|s| s.uri == uri) { this.seek_release(cx) } else { this.seek.dragging = None }
        });
        cx.notify();
    }

    /// 曲の URL をクリップボードへ
    pub(crate) fn share(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.state.as_ref().and_then(|s| s.uri.strip_prefix("spotify:track:")).map(str::to_string) else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("https://open.spotify.com/track/{id}")));
        self.toast(tr("リンクをコピーしました", "Link copied"), cx);
    }

    /// タイマーの残りの分（掛けていなければ None）
    pub(crate) fn timer_minutes_left(&self) -> Option<u64> { self.timer.ends_at.map(|_| self.timer.minutes_left(Instant::now())) }

    /// おやすみタイマーを掛ける（前のは落とす）。0 なら切る。時間が来たら一時停止して切る
    pub(crate) fn set_timer(&mut self, min: u64, cx: &mut Context<Self>) {
        self.timer_task = None;
        self.sheet = None;
        if min == 0 {
            self.timer.ends_at = None;
            self.toast(tr("タイマーをオフにしました", "Sleep timer turned off"), cx);
            return;
        }
        let d = Duration::from_secs(min * 60);
        self.timer.ends_at = Some(Instant::now() + d);
        self.timer_task = Some(cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(d).await;
            let _ = this.update(cx, |this, cx| {
                note(&this.log, "sleep.fire", "");
                this.timer.ends_at = None;
                this.timer_task = None;
                this.simple("pause", cx);
                cx.notify();
            });
        }));
        let label = sleep::duration_label(min);
        self.toast(&if i18n::is_ja() { format!("{label}後に停止します") } else { format!("Stopping in {label}") }, cx);
    }

    /// デバイスのシートを開いているあいだ、2 秒ごとに読み直す（閉じたら止まる）
    pub(crate) fn poll_devices(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
            let Ok(f) = this.update(cx, |this, _| (this.sheet == Some(ui::sheet::Sheet::Devices)).then(|| api::devices(&this.bridge))) else { break };
            let Some(f) = f else { break };
            if let Ok(d) = f.await { if this.update(cx, |this, cx| { this.devices = Some(d); cx.notify(); }).is_err() { break; } }
            cx.background_executor().timer(Duration::from_secs(2)).await;
        }).detach();
    }

    /// 再生をそのデバイスへ移す。いま鳴っている所なら閉じるだけ。移せたら閉じる
    pub(crate) fn transfer_to(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.devices.as_ref().is_some_and(|d| d.active == id) { self.sheet = None; cx.notify(); return; }
        self.dev_busy = Some(id.to_string());
        self.dev_failed = None;
        let (u, f) = (id.to_string(), api::transfer(&self.bridge, id));
        self.then(f, cx, |this, r, _| {
            this.dev_busy = None;
            if r.unwrap_or(false) { this.sheet = None; } else { this.dev_failed = Some(u); }
        });
        cx.notify();
    }
}
