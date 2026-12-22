// 下に少しのあいだ出すお知らせ（Android の Toast の代わり）
use std::time::{Duration, Instant};

pub const SHOW: Duration = Duration::from_millis(2500);

#[derive(Debug, Clone)]
pub struct Toast { pub text: String, pub until: Instant }

impl Toast {
    pub fn new(text: &str, now: Instant) -> Toast { Toast { text: text.to_string(), until: now + SHOW } }
    pub fn visible(&self, now: Instant) -> bool { now < self.until }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_expires() {
        let t0 = Instant::now();
        let t = Toast::new("x", t0);
        assert!(t.visible(t0));
        assert!(t.visible(t0 + Duration::from_millis(2400)));
        assert!(!t.visible(t0 + SHOW));
    }
}
