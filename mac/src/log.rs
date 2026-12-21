// デバッグログ（~/Library/Logs/spotfy/debug-full.log）。Android の DebugLog と同じ 1 行の形。認証の値は書く前に伏せる
use regex::Regex;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use time::{OffsetDateTime, UtcOffset, macros::format_description};

/// Android と同じ（8 MB を超えたら .1 に回す）
const MAX_BYTES: u64 = 8 * 1024 * 1024;

pub struct Log {
    path: PathBuf,
    limit: u64,
    offset: UtcOffset,
    lock: Mutex<()>,
}

impl Log {
    pub fn offset(&self) -> time::UtcOffset { self.offset }
    pub fn path(&self) -> &std::path::Path { &self.path }

    pub fn open(dir: &Path) -> Log {
        Log::with_limit(dir, MAX_BYTES)
    }

    pub fn with_limit(dir: &Path, limit: u64) -> Log {
        // 時差は、スレッドが増える前（起動のすぐあと）にしか読めないので、ここで覚えておく
        let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
        Log { path: dir.join("debug-full.log"), limit, offset, lock: Mutex::new(()) }
    }

    /// ログアウトしたとき：前のアカウントの記録を消す（Android の debug.clear と同じ）
    pub fn clear(&self) {
        let _g = self.lock.lock().unwrap();
        let _ = std::fs::remove_file(self.path.with_extension("log.1"));
        let _ = std::fs::write(&self.path, "");
    }

    pub fn write(&self, event: &str, detail: &str) {
        let event: String = event.chars().filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).take(64).collect();
        let event = if event.is_empty() { "unknown".into() } else { event };
        let flat: String = detail.chars().map(|c| if matches!(c, '\r' | '\n' | '\t') { ' ' } else { c }).take(2000).collect();
        let stamp = OffsetDateTime::now_utc().to_offset(self.offset)
            .format(format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]"))
            .unwrap_or_default();
        let line = format!("{stamp} {event} {}\n", redact(&flat));
        let _g = self.lock.lock().unwrap();
        if let Some(dir) = self.path.parent() { let _ = std::fs::create_dir_all(dir); }
        if std::fs::metadata(&self.path).map(|m| m.len() > self.limit).unwrap_or(false) {
            let _ = std::fs::rename(&self.path, self.path.with_extension("log.1"));
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

static SECRETS: LazyLock<[(Regex, &str); 4]> = LazyLock::new(|| [
    (Regex::new(r"(?i)\b(bearer\s+)[A-Za-z0-9._~+/=-]+").unwrap(), "${1}***"),
    (Regex::new(r"(?i)\b(sp_[a-z_]+|access_token|refresh_token)=[^;&\s\x22]+").unwrap(), "${1}=***"),
    (Regex::new(r#"(?i)("(?:authorization|client-token|cookie)"\s*:\s*")[^"]*""#).unwrap(), "${1}***\""),
    (Regex::new(r"(?i)\b(authorization|client-token|cookie):\s*[^\s,;]+").unwrap(), "${1}: ***"),
]);

/// トークン・Cookie・authorization の値を *** にする
pub fn redact(s: &str) -> String {
    SECRETS.iter().fold(s.to_string(), |acc, (re, to)| re.replace_all(&acc, *to).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_secrets() {
        let s = redact(r#"a Bearer abc.def-1 b sp_dc=XYZ; c "authorization":"tok" d access_token=q&e=1 client-token: ct1"#);
        assert_eq!(s, r#"a Bearer *** b sp_dc=***; c "authorization":"***" d access_token=***&e=1 client-token: ***"#);
    }

    #[test]
    fn writes_one_line() {
        let dir = tempfile::tempdir().unwrap();
        let log = Log::open(dir.path());
        log.write("seam.phase\n<x>", "a\nb sp_dc=Q");
        let text = std::fs::read_to_string(dir.path().join("debug-full.log")).unwrap();
        let line = text.lines().next().unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(line.ends_with(" seam.phasex a b sp_dc=***"), "{line}");
        assert_eq!(&line[4..5], "-");
    }

    #[test]
    fn rotates_at_limit() {
        let dir = tempfile::tempdir().unwrap();
        let log = Log::with_limit(dir.path(), 200);
        for _ in 0..20 { log.write("e", &"x".repeat(30)); }
        assert!(dir.path().join("debug-full.log.1").exists());
        assert!(std::fs::metadata(dir.path().join("debug-full.log")).unwrap().len() <= 200 + 80);
    }

    #[test]
    fn clear_empties_the_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = Log::with_limit(dir.path(), 200);
        for _ in 0..20 { log.write("e", &"x".repeat(30)); }
        log.clear();
        assert!(!dir.path().join("debug-full.log.1").exists());
        assert_eq!(std::fs::read_to_string(dir.path().join("debug-full.log")).unwrap_or_default(), "");
    }
}
