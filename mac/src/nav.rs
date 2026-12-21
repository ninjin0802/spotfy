// 移動の状態。タブごとにページを積み、戻る操作は Android と同じ順に閉じる（全画面プレーヤー → 検索の入力 → ページ → ホーム）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab { #[default] Home, Search, Library }

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Home, Tab::Search, Tab::Library];
    fn i(self) -> usize { self as usize }
}

#[derive(Debug, Default)]
pub struct Nav {
    pub tab: Tab,
    stacks: [Vec<String>; 3],
    pub player_open: bool,
    pub typing: bool,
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
    /// 戻れたら true
    pub fn back(&mut self) -> bool {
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
