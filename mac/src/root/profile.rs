// プロフィールとフォロー
use crate::*;

impl Root {
    /// プロフィールを開く（id が "" なら自分）
    pub(crate) fn open_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.nav.open(&format!("app:profile:{id}"));
        let key = id.to_string();
        self.run(api::profile(&self.bridge, (!id.is_empty()).then_some(id)), &format!("profile:{id}"), cx, move |this, p, cx| { this.want_art(&p.image, cx); this.profiles.insert(key, p); });
        cx.notify();
    }

    pub(crate) fn open_follows(&mut self, id: &str, followers: bool, cx: &mut Context<Self>) {
        self.nav.open(&format!("app:follows:{id}:{followers}"));
        let key = format!("follows:{id}:{followers}");
        self.run(api::follow_list(&self.bridge, id, followers), &key.clone(), cx, move |this, l, _| { this.follows.insert(key, l); });
        cx.notify();
    }

    /// 表示を先に替える。失敗したら戻す
    pub(crate) fn follow_user(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        self.follow_on.insert(uri.to_string(), on);
        let (u, f) = (uri.to_string(), api::follow_user(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("followUser {e:?}")); this.follow_on.insert(u, !on); cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    /// アーティストのフォローを切り替える。表示を先に替え、失敗したら戻す
    pub(crate) fn follow_artist(&mut self, uri: &str, on: bool, cx: &mut Context<Self>) {
        self.follow_on.insert(uri.to_string(), on);
        let (u, f) = (uri.to_string(), api::follow(&self.bridge, uri, on));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Err(e) = f.await {
                let _ = this.update(cx, |this, cx| { note(&this.log, "bridge.error", &format!("follow {e:?}")); this.follow_on.insert(u, !on); cx.notify(); });
            }
        }).detach();
        cx.notify();
    }

    pub(crate) fn edit_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.profiles.get("").map_or_else(|| self.user_name(), |p| p.name.clone());
        self.profile_input.update(cx, |i, cx| i.set_text(&name, window, cx));
        window.focus(&self.profile_input.focus_handle(cx), cx);
        self.open_sheet(ui::sheet::Sheet::EditProfile, cx);
    }

    /// 名前を保存する（30 文字まで）。済んだら自分のプロフィールと名前を読み直す
    pub(crate) fn save_profile(&mut self, cx: &mut Context<Self>) {
        let name: String = self.profile_input.read(cx).text().trim().chars().take(30).collect();
        if name.is_empty() { return; }
        self.saving = true;
        let f = api::edit_profile(&self.bridge, Some(&name));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ok = matches!(f.await, Ok(serde_json::Value::Bool(true)));
            let _ = this.update(cx, |this, cx| {
                this.saving = false;
                this.toast(if ok { tr("プロフィールを更新しました", "Profile updated") } else { tr("保存できませんでした", "Couldn't save") }, cx);
                if ok {
                    this.sheet = None;
                    this.run(api::profile(&this.bridge, None), "profile:", cx, |this, p, _| { this.profiles.insert(String::new(), p); });
                    this.run(api::user(&this.bridge), "user", cx, |this, u, _| { if let Some(u) = &u { let _ = this.store.cache_set("user", &u.to_json()); } this.user = u; });
                }
            });
        }).detach();
        cx.notify();
    }

    pub(crate) fn user_name(&self) -> String { self.user.as_ref().map_or(String::new(), |u| u.name.clone()) }
}
