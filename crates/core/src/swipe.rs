//! Two fingers on a touchpad. Windows reports them as a wheel with many small steps, which go on for a while after the
//! fingers are gone. One swipe is to count once, however long that takes.
use std::time::{Duration, Instant};

/// So far the fingers have to go. A notch of a wheel is 120.
const FAR: i32 = 50;
/// After this long without a step the next one belongs to another swipe.
const REST: Duration = Duration::from_millis(130);

#[derive(Clone, Copy, Debug, Default)]
pub struct Swipe {
    sum: i32,
    last: Option<Instant>,
    /// The way this swipe has already counted.
    done: i32,
}

impl Swipe {
    /// The way of a swipe, 1 or -1, once it has gone far enough. Turning back is a swipe of its own.
    pub fn step(&mut self, delta: i32, now: Instant) -> Option<i32> {
        let way = delta.signum();
        if self.last.is_none_or(|t| now.saturating_duration_since(t) > REST) || way != 0 && way == -self.done {
            *self = Swipe::default();
        }
        self.last = Some(now);
        if self.done != 0 {
            return None;
        }
        self.sum += delta;
        if self.sum.abs() < FAR {
            return None;
        }
        self.done = self.sum.signum();
        Some(self.done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: &mut Swipe, at: &mut Instant, gap: u64, steps: &[i32]) -> Vec<i32> {
        steps
            .iter()
            .filter_map(|d| {
                *at += Duration::from_millis(gap);
                s.step(*d, *at)
            })
            .collect()
    }
    #[test]
    fn one_swipe_is_one_page() {
        let (mut s, mut t) = (Swipe::default(), Instant::now());
        // It runs out slowly after the fingers are gone.
        assert_eq!(run(&mut s, &mut t, 10, &[4, 12, 30, 44, 60, 40, 25, 14, 8, 4, 2, 1]), [1]);
        t += Duration::from_millis(200);
        assert_eq!(run(&mut s, &mut t, 10, &[20, 40, 60, 30]), [1]);
        t += Duration::from_millis(200);
        assert_eq!(run(&mut s, &mut t, 10, &[-20, -40, -60, -5]), [-1]);
    }
    #[test]
    fn turning_back_counts_and_a_touch_does_not() {
        let (mut s, mut t) = (Swipe::default(), Instant::now());
        assert_eq!(run(&mut s, &mut t, 10, &[40, 40, 40, -10, -30, -30]), [1, -1]);
        t += Duration::from_millis(200);
        assert!(run(&mut s, &mut t, 10, &[3, -2, 5, 4]).is_empty());
    }
    #[test]
    fn a_wheel_that_tilts_counts_every_notch() {
        let (mut s, mut t) = (Swipe::default(), Instant::now());
        assert_eq!(run(&mut s, &mut t, 250, &[120, 120, -120]), [1, 1, -1]);
    }
}
