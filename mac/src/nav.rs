// 移動の状態。タブごとにページを積み、戻る操作は Android と同じ順に閉じる（全画面プレーヤー → 検索の入力 → ページ → ホーム）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab { #[default] Home, Search, Library,
    /// 見つける（Glass だけ）
    Browse }

impl Tab {
    /// 左の一覧に出す順
    pub fn all(glass: bool) -> &'static [Tab] {
        if glass { &[Tab::Home, Tab::Browse, Tab::Library, Tab::Search] } else { &[Tab::Home, Tab::Search, Tab::Library] }
    }
    fn i(self) -> usize { self as usize }
}

#[derive(Debug, Default)]
pub struct Nav {
    pub tab: Tab,
    stacks: [Vec<String>; 4],
    pub player_open: bool,
    /// Glass のプレーヤーの面（0 ジャケット・1 歌詞・2 キュー）
    pub pane: u8,
    pub typing: bool,
    /// 歌詞の全画面（Classic）
    pub lyrics: bool,
}

impl Nav {
    /// いまのタブにページを積む
    pub fn open(&mut self, uri: &str) {
        self.player_open = false;
        self.stacks[self.tab.i()].push(uri.to_string());
    }
    /// タブを替える。いまのタブをもう一度選んだら、積んだページを空にする
    pub fn select(&mut self, tab: Tab) {
        if tab == self.tab { self.stacks[tab.i()].clear(); }
        self.tab = tab;
        self.player_open = false;
        self.typing = false;
    }
    /// 全画面プレーヤーを、ジャケットの面で開く
    pub fn open_player(&mut self) { self.player_open = true; self.pane = 0; self.lyrics = false; }
    /// タブを替え、そこに積んだページも空にする
    pub fn select_root(&mut self, tab: Tab) { self.tab = tab; self.select(tab); }
    /// Classic には「見つける」が無いので、開いていたらホームへ。積んだページも忘れる
    pub fn leave_browse(&mut self) {
        self.stacks[Tab::Browse.i()].clear();
        if self.tab == Tab::Browse { self.select(Tab::Home); }
    }
    /// 戻れたら true
    pub fn back(&mut self) -> bool {
        if self.player_open && self.pane != 0 { self.pane = 0; return true; }
        if self.player_open { self.player_open = false; return true; }
        if self.stacks[self.tab.i()].pop().is_some() { return true; }
        if self.typing { self.typing = false; return true; }
        if self.tab != Tab::Home { self.tab = Tab::Home; return true; }
        false
    }
    /// いまのタブで一番上のページ
    pub fn top(&self) -> Option<&str> {
        self.stacks[self.tab.i()].last().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_same_tab_clears_stack() {
        let mut n = Nav::default();
        n.open("a");
        n.open("b");
        n.select(Tab::Home);
        assert_eq!(n.top(), None);
    }

    #[test]
    fn leaving_glass_leaves_browse() {
        let mut n = Nav::default();
        n.select(Tab::Browse);
        n.open("a");
        n.leave_browse();
        assert_eq!((n.tab, n.top()), (Tab::Home, None));
        n.select(Tab::Library);
        n.leave_browse();
        assert_eq!(n.tab, Tab::Library, "ほかのタブはそのまま");
        assert!(!Tab::all(false).contains(&Tab::Browse) && Tab::all(true).contains(&Tab::Browse));
    }

    #[test]
    fn leaving_glass_forgets_browse_pages() {
        let mut n = Nav::default();
        n.select(Tab::Browse);
        n.open("app:settings");
        n.leave_browse();
        n.select(Tab::Browse);
        assert_eq!(n.top(), None);
        n.open("a");
        n.select(Tab::Home);
        n.leave_browse();
        n.select(Tab::Browse);
        assert_eq!(n.top(), None, "ほかのタブにいるときも空にする");
    }

    #[test]
    fn select_root_forgets_pages_from_another_tab() {
        let mut n = Nav::default();
        n.select(Tab::Library);
        n.open("album");
        n.select(Tab::Home);
        n.select_root(Tab::Library);
        assert_eq!((n.tab, n.top()), (Tab::Library, None));
    }

    #[test]
    fn player_opens_without_lyrics() {
        let mut n = Nav::default();
        n.open_player();
        n.lyrics = true;
        n.open("app:settings");
        n.open_player();
        assert!(!n.lyrics);
    }

    #[test]
    fn back_closes_pane_first() {
        let mut n = Nav::default();
        n.open_player();
        n.pane = 2;
        assert!(n.back() && n.player_open && n.pane == 0);
        assert!(n.back() && !n.player_open);
        n.open_player();
        n.pane = 1;
        n.open("a");
        n.open_player();
        assert_eq!(n.pane, 0, "閉じて開き直したらジャケットから");
    }

    #[test]
    fn back_order() {
        let mut n = Nav::default();
        n.select(Tab::Search);
        n.typing = true;
        n.open("a");
        n.open("b");
        assert!(n.typing, "検索結果からページを開いても、入力中の画面は下に残る");
        n.player_open = true;
        assert!(n.back() && !n.player_open);
        assert!(n.back() && n.top() == Some("a"));
        assert!(n.back() && n.top().is_none() && n.typing, "ページを全部閉じたら検索結果に戻る");
        assert!(n.back() && !n.typing);
        assert!(n.back() && n.tab == Tab::Home);
        assert!(!n.back());
    }

    #[test]
    fn tabs_keep_own_stacks() {
        let mut n = Nav::default();
        n.open("h");
        n.select(Tab::Library);
        n.open("l");
        n.select(Tab::Home);
        assert_eq!(n.top(), Some("h"));
        n.select(Tab::Library);
        assert_eq!(n.top(), Some("l"));
    }
}
