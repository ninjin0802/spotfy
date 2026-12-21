// 日本語と英語。Mac の言語が日本語なら日本語、ほかは英語（Android の I18n.kt と同じ決め方）
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 = まだ読んでいない、1 = 日本語、2 = 英語
static LANG: AtomicU8 = AtomicU8::new(0);

pub fn is_ja() -> bool {
    #[cfg(test)]
    if let Some(ja) = TEST_LANG.with(|l| l.get()) { return ja; }
    if LANG.load(Ordering::Relaxed) == 0 {
        let first = objc2_foundation::NSLocale::preferredLanguages().firstObject().map(|s| s.to_string()).unwrap_or_default();
        LANG.store(if first.starts_with("ja") { 1 } else { 2 }, Ordering::Relaxed);
    }
    LANG.load(Ordering::Relaxed) == 1
}

#[cfg(test)]
thread_local! { static TEST_LANG: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) }; }

/// テストのスレッドだけ言語を決める（テストは並んで走るので、全体の値は変えない）
#[cfg(test)]
pub fn set_lang_for_test(ja: bool) { TEST_LANG.with(|l| l.set(Some(ja))); }

pub fn tr(ja: &'static str, en: &'static str) -> &'static str { if is_ja() { ja } else { en } }

/// 「5曲」「1 song」「5 songs」
pub fn songs(n: usize) -> String {
    if is_ja() { format!("{n}曲") } else if n == 1 { "1 song".into() } else { format!("{n} songs") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_ja_en() {
        set_lang_for_test(true);
        assert_eq!(songs(5), "5曲");
        set_lang_for_test(false);
        assert_eq!(songs(1), "1 song");
        assert_eq!(songs(5), "5 songs");
        set_lang_for_test(true);
    }
}
