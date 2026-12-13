use std::time::{Duration, Instant};

/// Snappy macOS-native ease-out cubic deceleration curve.
#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(3)
}

/// Lightweight time-based tween with smooth mid-flight interruption and zero idle cost.
#[derive(Debug, Clone)]
pub struct EaseTween {
    from: f32,
    to: f32,
    started_at: Instant,
    duration: Duration,
    active: bool,
}

impl EaseTween {
    pub fn settled(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            started_at: Instant::now(),
            duration: Duration::ZERO,
            active: false,
        }
    }

    pub fn starting(from: f32, to: f32, duration_ms: u64, instant: bool) -> Self {
        let mut tween = Self::settled(from);
        tween.animate_to(to, duration_ms, instant);
        tween
    }

    pub fn snap(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.duration = Duration::ZERO;
        self.active = false;
    }

    /// Animate smoothly from the current interpolated value toward `target`.
    /// When `instant` is true (e.g., Reduce Motion), snaps immediately with zero frames scheduled.
    pub fn animate_to(&mut self, target: f32, duration_ms: u64, instant: bool) {
        let now = Instant::now();
        let current = self.value_at(now);
        if instant || duration_ms == 0 || (current - target).abs() < 0.0005 {
            self.snap(target);
            return;
        }
        self.from = current;
        self.to = target;
        self.started_at = now;
        self.duration = Duration::from_millis(duration_ms);
        self.active = true;
    }

    pub fn value_at(&self, now: Instant) -> f32 {
        if !self.active || self.duration.is_zero() {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed >= self.duration {
            return self.to;
        }
        let raw = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        self.from + (self.to - self.from) * ease_out_cubic(raw)
    }

    pub fn value(&self) -> f32 {
        self.value_at(Instant::now())
    }

    /// Advance tween state at `now`; returns `true` while still animating.
    pub fn tick(&mut self, now: Instant) -> bool {
        if !self.active {
            return false;
        }
        if self.duration.is_zero() || now.saturating_duration_since(self.started_at) >= self.duration
        {
            self.from = self.to;
            self.active = false;
            return false;
        }
        true
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// Ghost tab snapshot kept mounted briefly while smoothly shrinking out on close.
#[derive(Debug, Clone)]
pub struct ClosingTabAnim {
    pub id: u64,
    pub title: String,
    pub insert_index: usize,
    pub tween: EaseTween,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_tween_interpolates_retargets_and_respects_instant() {
        let mut instant_tw = EaseTween::settled(0.0);
        instant_tw.animate_to(1.0, 200, true);
        assert!(!instant_tw.is_active());
        assert!((instant_tw.value() - 1.0).abs() < 0.0001);

        let mut tw = EaseTween::settled(0.0);
        tw.animate_to(1.0, 200, false);
        assert!(tw.is_active());

        let mid = tw.started_at + Duration::from_millis(100);
        let mid_val = tw.value_at(mid);
        assert!(mid_val > 0.7 && mid_val < 0.95, "ease-out midpoint={mid_val}");

        let end = tw.started_at + Duration::from_millis(210);
        assert!(!tw.tick(end));
        assert!((tw.value_at(end) - 1.0).abs() < 0.0001);
    }
}
