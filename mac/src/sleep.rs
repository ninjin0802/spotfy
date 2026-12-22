// おやすみタイマー（アプリ全体で 1 つ）
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct SleepTimer { pub ends_at: Option<Instant> }

impl SleepTimer {
    /// 残りの分（切り上げ）。過ぎていたら・掛けていなければ 0
    pub fn minutes_left(&self, now: Instant) -> u64 {
        let ms = self.ends_at.map_or(Duration::ZERO, |e| e.saturating_duration_since(now)).as_millis() as u64;
        ms.div_ceil(60_000)
    }
}

/// 「5分」「1時間」
pub fn duration_label(min: u64) -> String {
    let ja = crate::i18n::is_ja();
    if min >= 60 { if ja { format!("{}時間", min / 60) } else { format!("{} hr", min / 60) } } else if ja { format!("{min}分") } else { format!("{min} min") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_minutes_left() {
        let now = Instant::now();
        let at = |d: Duration| SleepTimer { ends_at: Some(now + d) };
        assert_eq!(at(Duration::from_secs(300)).minutes_left(now), 5);
        assert_eq!(at(Duration::from_secs(241)).minutes_left(now), 5);
        assert_eq!(SleepTimer { ends_at: Some(now) }.minutes_left(now + Duration::from_secs(1)), 0);
        assert_eq!(SleepTimer::default().minutes_left(now), 0);
    }
}
