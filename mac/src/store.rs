// 設定（settings.json）と、前回の結果を先に出すために覚えておく結果（cache.json）
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub struct Store {
    dir: PathBuf,
    settings: BTreeMap<String, String>,
    cache: BTreeMap<String, String>,
}

impl Store {
    pub fn open(dir: &Path) -> Store {
        Store { dir: dir.to_path_buf(), settings: load(&dir.join("settings.json")), cache: load(&dir.join("cache.json")) }
    }

    pub fn get(&self, name: &str, fallback: &str) -> String {
        self.settings.get(name).cloned().unwrap_or_else(|| fallback.to_string())
    }

    pub fn set(&mut self, name: &str, value: &str) -> io::Result<()> {
        self.settings.insert(name.to_string(), value.to_string());
        save(&self.dir, "settings.json", &self.settings)
    }

    /// ページに埋め込む設定（Android の getSetting と同じく、値はすべて文字列）
    pub fn settings_json(&self) -> String {
        serde_json::to_string(&self.settings).unwrap_or_else(|_| "{}".into())
    }

    pub fn cache_get(&self, key: &str) -> Option<String> {
        self.cache.get(key).cloned()
    }

    /// ログアウトしたとき：前のアカウントの覚えを全部消す（設定は残す）
    pub fn clear_cache(&mut self) -> io::Result<()> {
        self.cache.clear();
        save(&self.dir, "cache.json", &self.cache)
    }

    pub fn cache_set(&mut self, key: &str, json: &str) -> io::Result<()> {
        self.cache.insert(key.to_string(), json.to_string());
        save(&self.dir, "cache.json", &self.cache)
    }
}

// 読めないファイルは消さずに .bad として残し、初めの値で動く
fn load(path: &Path) -> BTreeMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path) else { return BTreeMap::new() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let _ = std::fs::rename(path, path.with_extension("json.bad"));
        BTreeMap::new()
    })
}

// 一時ファイルに書いてから置き換える（途中で落ちても壊れたファイルを残さない）
fn save(dir: &Path, name: &str, map: &BTreeMap<String, String>) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{name}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(map)?)?;
    std::fs::rename(tmp, dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_uses_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let s = Store::open(dir.path());
        assert_eq!(s.get("theme", "classic"), "classic");
    }

    #[test]
    fn set_persists() {
        let dir = tempfile::tempdir().unwrap();
        Store::open(dir.path()).set("accent", "blue").unwrap();
        assert_eq!(Store::open(dir.path()).get("accent", "green"), "blue");
    }

    #[test]
    fn broken_file_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), "{").unwrap();
        let s = Store::open(dir.path());
        assert_eq!(s.get("theme", "classic"), "classic");
        assert_eq!(std::fs::read_to_string(dir.path().join("settings.json.bad")).unwrap(), "{");
    }

    #[test]
    fn cache_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        Store::open(dir.path()).cache_set("home", "[1]").unwrap();
        assert_eq!(Store::open(dir.path()).cache_get("home").as_deref(), Some("[1]"));
    }

    #[test]
    fn settings_json_is_strings() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path());
        s.set("crossfade", "6").unwrap();
        let v: serde_json::Value = serde_json::from_str(&s.settings_json()).unwrap();
        assert_eq!(v["crossfade"], "6");
    }

    #[test]
    fn clear_cache_keeps_settings() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path());
        s.set("accent", "blue").unwrap();
        s.cache_set("user", "{}").unwrap();
        s.clear_cache().unwrap();
        assert_eq!(s.cache_get("user"), None);
        let s = Store::open(dir.path());
        assert_eq!(s.cache_get("user"), None);
        assert_eq!(s.get("accent", "green"), "blue");
    }
}
