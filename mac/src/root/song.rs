// いまの曲に付くもの：ジャケットの色・歌詞・アーティスト・次の曲
use crate::*;

impl Root {
    /// ジャケットの色。まだなら灰色
    pub(crate) fn art_of(&self, url: &str) -> u32 { self.arts_of(url).main }

    pub(crate) fn arts_of(&self, url: &str) -> art_color::Art { self.art.get(url).copied().unwrap_or(art_color::GRAY) }

    /// ジャケットの色を裏で読む（読み終えたら描き直す）
    pub(crate) fn want_art(&mut self, url: &str, cx: &mut Context<Self>) {
        if url.is_empty() || self.art.contains_key(url) || !self.art_pending.insert(url.to_string()) { return; }
        let (u, (tx, rx)) = (url.to_string(), futures::channel::oneshot::channel());
        let u2 = u.clone();
        std::thread::spawn(move || { let _ = tx.send(art_color::of_url(&u2)); });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = rx.await;
            let _ = this.update(cx, |this, cx| {
                this.art_pending.remove(&u);
                let Ok(r) = r else { return };
                if let Err(e) = &r { note(&this.log, "art.error", &e.to_string()); }
                this.art.insert(u, art_color::or_gray(r));
                cx.notify();
            });
        }).detach();
    }

    /// いまの曲の歌詞（読めていれば）
    pub(crate) fn lyrics_for(&self, uri: &str) -> Option<&lyrics::Lyrics> {
        self.lyrics.as_ref().filter(|(u, _)| u == uri).and_then(|(_, l)| l.as_ref())
    }

    /// 曲が変わったら歌詞を読み直す（曲のときだけ）
    pub(crate) fn want_lyrics(&mut self, uri: &str, image: &str, cx: &mut Context<Self>) {
        // 準備ができるまでは読まない（できたあとの描き直しで読む）
        if !self.ready || self.lyrics.as_ref().is_some_and(|(u, _)| u == uri) { return; }
        self.lyrics = Some((uri.to_string(), None));
        self.lyrics_shown.set(None);
        if !uri.starts_with("spotify:track:") { return; }
        let u = uri.to_string();
        self.run(api::lyrics(&self.bridge, uri, image), "lyrics", cx, move |this, l, _| {
            if let Some((cur, slot)) = this.lyrics.as_mut() { if *cur == u { *slot = Some(l); } }
        });
    }

    /// アーティストが変わったら「アーティストについて」を、曲が変わったら「次に再生」を読み直す
    pub(crate) fn want_extras(&mut self, cx: &mut Context<Self>) {
        let Some((uri, artist)) = self.state.as_ref().map(|s| (s.uri.clone(), s.artist_uri.clone())) else { return };
        if !self.ready { return; }
        if !artist.is_empty() && self.about.as_ref().is_none_or(|(a, _)| *a != artist) {
            self.about = Some((artist.clone(), None));
            self.run(api::about(&self.bridge, &artist), "about", cx, move |this, a, _| {
                if let Some((cur, slot)) = this.about.as_mut() { if *cur == artist { *slot = Some(a); } }
            });
        }
        if self.next_up.as_ref().is_none_or(|(u, _)| *u != uri) {
            self.next_up = Some((uri.clone(), None));
            self.run(api::next_up(&self.bridge), "nextUp", cx, move |this, t, _| {
                if let Some((cur, slot)) = this.next_up.as_mut() { if *cur == uri { *slot = t; } }
            });
        }
    }
}
