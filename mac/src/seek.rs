// シークのつまみ。ドラッグ中は表示だけ動かし、離したときに送る（Android の Player.kt と同じ）
use crate::bridge::PlayerState;

#[derive(Default)]
pub struct Seek { pub dragging: Option<f32> }

impl Seek {
    /// 出す位置（ms）。ドラッグ中はつまみの位置（0〜1）
    pub fn shown_ms(&self, s: &PlayerState) -> u64 {
        match self.dragging {
            Some(f) => (f.clamp(0.0, 1.0) as f64 * s.dur) as u64,
            None => s.position_now().max(0.0) as u64,
        }
    }
    /// キーで delta ms 動かす。つまみをつかんだのと同じ扱いにし、続けて押した分を足す
    pub fn nudge(&mut self, s: &PlayerState, delta: f64) {
        if s.dur <= 0.0 { return; }
        self.dragging = Some((((self.shown_ms(s) as f64 + delta) / s.dur) as f32).clamp(0.0, 1.0));
    }
    /// 離したときに送る ms（0〜dur に収める）
    pub fn release(&mut self, dur: u64) -> Option<u64> {
        self.dragging.take().map(|f| (f.clamp(0.0, 1.0) as f64 * dur as f64).round() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_release_clamps() {
        let mut s = Seek { dragging: Some(1.4) };
        assert_eq!(s.release(200_000), Some(200_000));
        assert!(s.dragging.is_none());
        assert_eq!(s.release(200_000), None);
        s.dragging = Some(-0.2);
        assert_eq!(s.release(200_000), Some(0));
        s.dragging = Some(0.25);
        assert_eq!(s.release(200_000), Some(50_000));
    }

    #[test]
    fn nudge_adds_up_and_clamps() {
        let st = PlayerState { dur: 100_000.0, pos: 10_000.0, ..PlayerState::default() };
        let mut s = Seek::default();
        s.nudge(&st, 5_000.0);
        s.nudge(&st, 5_000.0);
        assert_eq!(s.release(100_000), Some(20_000), "続けて押した分を足す");
        s.nudge(&st, -15_000.0);
        assert_eq!(s.release(100_000), Some(0));
        s.nudge(&st, 95_000.0);
        assert_eq!(s.release(100_000), Some(100_000));
        s.nudge(&PlayerState::default(), 5_000.0);
        assert_eq!(s.release(0), None, "長さが分からなければ動かさない");
    }

    #[test]
    fn shown_while_dragging() {
        let st = PlayerState { dur: 100_000.0, pos: 10_000.0, ..PlayerState::default() };
        let s = Seek { dragging: Some(0.5) };
        assert_eq!(s.shown_ms(&st), 50_000);
        assert_eq!(Seek::default().shown_ms(&st), 10_000);
    }
}
