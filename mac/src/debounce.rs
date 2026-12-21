// 打つたびに番号を進め、返事が来たときにいまの番号でなければ捨てる（古い検索結果で上書きしない）
use std::time::Duration;

pub const WAIT: Duration = Duration::from_millis(220);

#[derive(Debug, Default)]
pub struct Debounce { seq: u64 }

impl Debounce {
    pub fn bump(&mut self) -> u64 { self.seq += 1; self.seq }
    pub fn is_current(&self, seq: u64) -> bool { seq == self.seq }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debounce_keeps_last() {
        let mut d = Debounce::default();
        let (a, b, c) = (d.bump(), d.bump(), d.bump());
        assert!(!d.is_current(a));
        assert!(!d.is_current(b));
        assert!(d.is_current(c));
    }

    #[test]
    fn stale_result_dropped() {
        let mut d = Debounce::default();
        let first = d.bump();
        let _typed_more = d.bump();
        assert!(!d.is_current(first), "前の検索の返事は捨てる");
    }
}
