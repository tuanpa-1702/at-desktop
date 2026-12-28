//! Which windows want the user. A window that flashes is heard of twice each second, lit and dark in
//! turns, and stays lit in the end. One that has stopped, as the message was read elsewhere, goes
//! dark and nothing follows. A new title or icon sounds the same as going dark.
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Longer than a flash is dark.
const DARK: Duration = Duration::from_millis(2000);
/// Going dark this soon after lighting up is no part of flashing: the program has changed its icon with it.
const SOON: Duration = Duration::from_millis(300);

struct Call {
    title: String,
    lit: Instant,
    /// Since when, if it is.
    dark: Option<Instant>,
    /// The user knows, though it may flash on.
    seen: bool,
}
#[derive(Default)]
pub struct Calls(HashMap<isize, Call>);

impl Calls {
    /// It lights up. `true` if that is news.
    pub fn lit(&mut self, h: isize, title: &str, now: Instant) -> bool {
        let old = self.0.get(&h);
        let flashing = old.is_some_and(|c| now.duration_since(c.lit) < DARK);
        let news = old.is_none_or(|c| c.seen && !flashing);
        let seen = old.is_some_and(|c| c.seen) && !news;
        self.0.insert(h, Call { title: title.into(), lit: now, dark: None, seen });
        news
    }
    /// It goes dark, or has changed. `true`: ask `settle` in a while.
    pub fn dark(&mut self, h: isize, title: &str, now: Instant) -> bool {
        let Some(c) = self.0.get_mut(&h) else { return false };
        if c.title != title {
            c.title = title.into();
            return false;
        }
        if now.duration_since(c.lit) < SOON {
            return false;
        }
        c.dark.get_or_insert(now);
        true
    }
    /// Forget those that stayed dark. Whether there were any, and when to ask again.
    pub fn settle(&mut self, now: Instant) -> (bool, Option<Duration>) {
        let had = self.0.len();
        self.0.retain(|_, c| c.dark.is_none_or(|d| now.duration_since(d) < DARK));
        (self.0.len() != had, self.0.values().filter_map(|c| Some(DARK.saturating_sub(now.duration_since(c.dark?)))).min())
    }
    pub fn contains(&self, h: &isize) -> bool {
        self.0.get(h).is_some_and(|c| !c.seen)
    }
    /// The user has said so, without looking at the window.
    pub fn seen(&mut self, h: isize) {
        if let Some(c) = self.0.get_mut(&h) {
            c.seen = true;
        }
    }
    pub fn remove(&mut self, h: &isize) {
        self.0.remove(h);
    }
    pub fn retain(&mut self, f: impl Fn(&isize) -> bool) {
        self.0.retain(|h, _| f(h));
    }
}

/// How long to wait before the first `settle`.
pub const WAIT: Duration = Duration::from_millis(2050);

#[cfg(test)]
mod tests {
    use super::*;
    fn clock() -> impl Fn(u64) -> Instant {
        let t = Instant::now();
        move |ms| t + Duration::from_millis(ms)
    }
    /// What Windows was heard to say of a window that flashes three times.
    fn three(c: &mut Calls, at: &impl Fn(u64) -> Instant, from: u64) {
        for n in 0..4 {
            c.lit(1, "Chat", at(from + n * 1070));
            if n < 3 {
                assert!(c.dark(1, "Chat", at(from + n * 1070 + 540)));
                assert_eq!(c.settle(at(from + n * 1070 + 1000)).0, false);
            }
        }
    }
    #[test]
    fn stays_until_the_program_says_so() {
        let (at, mut c) = (clock(), Calls::default());
        assert!(c.lit(1, "Chat", at(0)));
        three(&mut c, &at, 0);
        assert_eq!(c.settle(at(600_000)), (false, None));
        assert!(c.contains(&1), "it is lit in the end");
        // Read on the phone.
        assert!(c.dark(1, "Chat", at(600_000)));
        let (gone, again) = c.settle(at(600_500));
        assert!(!gone && c.contains(&1) && again == Some(Duration::from_millis(1500)));
        assert_eq!(c.settle(at(602_050)), (true, None));
        assert!(!c.contains(&1));
        assert!(c.lit(1, "Chat", at(603_000)), "the next message is news");
    }
    #[test]
    fn a_new_title_or_icon_is_not_the_end() {
        let (at, mut c) = (clock(), Calls::default());
        c.lit(1, "Chat", at(0));
        assert!(!c.dark(1, "Chat", at(20)), "the icon, with the call");
        assert!(!c.dark(1, "(1) Chat", at(5000)));
        assert_eq!(c.settle(at(9000)), (false, None));
        // Both at once: the title, then the end.
        assert!(!c.dark(1, "Chat", at(10_000)));
        assert!(c.dark(1, "Chat", at(10_001)));
        assert!(c.settle(at(12_050)).0);
    }
    #[test]
    fn seen_stays_seen_while_it_flashes_on() {
        let (at, mut c) = (clock(), Calls::default());
        c.lit(1, "Chat", at(0));
        c.dark(1, "Chat", at(540));
        c.seen(1);
        for n in 1..6 {
            assert!(!c.lit(1, "Chat", at(n * 1070)));
            c.dark(1, "Chat", at(n * 1070 + 540));
            assert!(!c.contains(&1));
        }
        c.lit(1, "Chat", at(6420));
        assert!(c.lit(1, "Chat", at(60_000)) && c.contains(&1), "a new message calls again");
    }
    #[test]
    fn others_do_not_matter() {
        let (at, mut c) = (clock(), Calls::default());
        assert!(!c.dark(7, "Notes", at(0)));
        c.lit(1, "Chat", at(0));
        c.lit(2, "Mail", at(0));
        c.dark(2, "Mail", at(1000));
        c.settle(at(4000));
        assert!(c.contains(&1) && !c.contains(&2));
        c.retain(|h| *h != 1);
        assert!(!c.contains(&1));
    }
}
