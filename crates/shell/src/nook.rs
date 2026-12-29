//! What opens and closes the notch, and what is done on it. Its pages are in `views/notch.rs`.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::input::Grab;
use crate::jobs;
use crate::overlay::Slot;
use crate::state::*;
use crate::views::topic;
use crate::win;
use smooth_core::config::Edge;
use smooth_core::i18n::tr;
use smooth_core::Rect;
use smooth_platform::{net, power, util, wins};
use std::time::{Duration, Instant};

/// Long enough for a pointer that only passes by.
const IN: u64 = 140;
const OUT: u64 = 420;
/// The next page may be narrower and leave the pointer beside it.
const TURNED: u64 = 1700;
const THIRSTY: Duration = Duration::from_secs(60 * 60);

impl State {
    /// A bar at the top is already where the notch would be.
    pub fn has_nook(&self, monitor: isize) -> bool {
        self.cfg.notch.on && self.cfg.bar.edge == Edge::Bottom && monitor == self.main
    }
    /// The pages to turn, never none. One that was opened by a link is among them while it is on show.
    pub fn nooks(&self) -> Vec<Nook> {
        let hidden = |p: &Nook| self.cfg.notch.hidden.contains(&p.key());
        let all: Vec<_> = Nook::ALL.into_iter().filter(|p| !hidden(p) || *p == self.nook).collect();
        if Nook::ALL.iter().all(hidden) {
            return vec![Nook::Home];
        }
        all
    }
    /// Where it opens, whatever was looked at before: Home, or the first page that is not left out.
    pub fn first_nook(&self) -> Nook {
        Nook::ALL.into_iter().find(|p| !self.cfg.notch.hidden.contains(&p.key())).unwrap_or_default()
    }
    pub fn nook_shows(&self, p: Nook) -> bool {
        self.nook_open && self.nook == p
    }
}

impl App {
    /// The pointer is on the notch, or no longer.
    pub fn nook_pointed(&mut self, on: bool) {
        if on {
            self.cancel(Tick::NookOut);
            if !self.st.nook_open && self.st.cfg.notch.hover && matches!(self.grab, Grab::None) {
                self.after(Tick::NookIn, IN);
            }
        } else {
            self.cancel(Tick::NookIn);
            if self.st.nook_open {
                let turned = self.nook_turned.is_some_and(|t| t.elapsed() < Duration::from_millis(700));
                self.after(Tick::NookOut, if turned { TURNED } else { OUT });
            }
        }
    }
    fn on_nook(&self) -> bool {
        matches!(self.hover, Some((_, Slot::Nook, _)))
    }
    pub fn nook_in(&mut self) {
        if self.on_nook() && matches!(self.grab, Grab::None) {
            self.open_nook();
        }
    }
    /// The pointer has been elsewhere for a while.
    pub fn nook_out(&mut self) {
        if self.st.nook_pinned || self.on_nook() {
            return;
        }
        let busy = !matches!(self.grab, Grab::None) || self.shown.menu.is_some() || self.taking.is_some();
        // Nobody wants to lose what they are writing.
        let writing = self.nook_typing() && self.st.field.is_some_and(|f| !self.st.draft(f).is_empty());
        if busy || writing {
            return self.after(Tick::NookOut, OUT);
        }
        self.close_nook();
    }
    pub fn open_nook(&mut self) {
        if self.st.nook_open {
            return;
        }
        self.st.nook_open = true;
        self.st.hello = None;
        self.st.now = util::local_now();
        self.st.day = self.st.today();
        self.turn_to(self.st.first_nook());
        self.nook_turned = None;
    }
    pub fn close_nook(&mut self) {
        self.cancel(Tick::NookOut);
        self.cancel(Tick::NookIn);
        if !std::mem::take(&mut self.st.nook_open) {
            return;
        }
        self.stop_typing();
        self.st.nook_pinned = false;
        self.st.nook_power = false;
        self.dirty |= topic::VIEW;
        self.later(Tick::Trim, 5000);
    }

    /// Show a page, and have ready what is on it.
    fn turn_to(&mut self, p: Nook) {
        if self.nook_typing() {
            self.stop_typing();
        }
        self.st.nook = p;
        self.st.nook_power = false;
        self.nook_turned = Some(Instant::now());
        match p {
            Nook::Control => {
                let _ = self.to.net.send(net::Cmd::Refresh);
                let _ = self.to.light.send(power::Cmd::Refresh);
            }
            Nook::Home | Nook::System => self.later(Tick::Stats, 0),
            _ => {}
        }
        self.dirty |= topic::VIEW;
    }
    pub fn step_nook(&mut self, by: i32) {
        let all = self.st.nooks();
        let at = all.iter().position(|p| *p == self.st.nook).unwrap_or(0) as i32;
        let next = all[(at + by).rem_euclid(all.len() as i32) as usize];
        if next != self.st.nook {
            self.turn_to(next);
        }
    }

    /// Touch grows for a moment and writes its word, unless it is open or somebody is watching something.
    pub fn say_hello(&mut self) {
        if self.st.nook_open || !self.st.cfg.notch.on || self.game || self.covered.contains(&self.st.main) {
            return;
        }
        let long = crate::views::notch::writing(self.st.cfg.notch.hello_pace) + Duration::from_millis(1500);
        self.st.hello = Some(Instant::now() + long);
        self.cancel(Tick::Hello);
        self.after(Tick::Hello, long.as_millis() as u64 + 20);
        self.dirty |= topic::VIEW;
    }
    /// The eyes come instead of the clock, or go. Between that nothing runs.
    pub fn glance(&mut self) {
        if self.st.eyes.take().is_some() {
            self.next_glance();
        } else {
            self.show_eyes();
        }
        self.dirty |= topic::VIEW;
    }
    fn show_eyes(&mut self) {
        use smooth_core::config::EyeStay;
        use std::hash::{BuildHasher, Hasher};
        // No better dice are needed.
        let dice = std::collections::hash_map::RandomState::new().build_hasher().finish();
        let n = &self.st.cfg.notch;
        let long = match n.eye_stay {
            EyeStay::Short => 0,
            EyeStay::Normal => 1,
            EyeStay::Long => 2,
        };
        let show = smooth_compose::ink::Show { n: (dice >> 32) as u32, mirror: dice & 1 == 1, long, rage: n.eye_rage };
        self.st.eyes = Some(show);
        self.later(Tick::Eyes, show.time().as_millis() as u64 + 40);
    }
    pub fn next_glance(&mut self) {
        use smooth_core::config::EyePace;
        self.later(
            Tick::Eyes,
            match self.st.cfg.notch.eye_pace {
                EyePace::Calm => 60_000,
                EyePace::Normal => 20_000,
                EyePace::Lively => 8_000,
            },
        );
    }

    // It has the keyboard only while something is being written on it.

    pub fn nook_typing(&self) -> bool {
        self.st.nook_open && self.shown.panel.is_none() && matches!(self.st.field, Some(Field::Todo | Field::Town))
    }
    pub fn nook_type(&mut self, input: isize) {
        if self.run.hands_off || self.shown.panel.is_some() {
            return;
        }
        let front = wins::foreground();
        if front != input {
            self.before = front;
            win::focus(input);
        }
    }
    /// Give the keyboard back to whoever had it.
    pub fn stop_typing(&mut self) {
        if !self.nook_typing() && !matches!(self.st.field, Some(Field::Todo | Field::Town) if self.shown.panel.is_none()) {
            return;
        }
        self.set_field(None);
        let mine = wins::foreground();
        if self.before != 0 && self.screens.iter().any(|s| s.input == mine) && wins::exists(self.before) {
            wins::activate(self.before);
        }
        self.before = 0;
    }

    /// What is only asked for on the notch. Anything else is given back.
    pub fn nook_act(&mut self, a: Act, at: At) -> Option<Act> {
        match a {
            Act::NookOpen => self.open_nook(),
            Act::Nook(p) => self.turn_to(p),
            Act::NookStep(by) => self.step_nook(by),
            Act::NookPin => {
                self.st.nook_pinned ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::NookPower(on) => {
                self.st.nook_power = on;
                self.dirty |= topic::VIEW;
            }
            Act::NookMove => {}
            Act::Eyes => {
                self.st.hello = None;
                self.show_eyes();
                self.dirty |= topic::VIEW;
            }
            Act::Hello => {
                self.commit_field();
                self.st.hello = None;
                self.say_hello();
            }
            Act::Drink(ml) => {
                self.st.water.drink(self.st.today(), ml);
                self.drank = Instant::now();
                self.water_changed();
            }
            Act::DrinkUndo => {
                self.st.water.undo(self.st.today());
                self.water_changed();
            }
            Act::Airplane(on) => self.airplane(on),
            // These lead away from here.
            a @ (Act::Open(_) | Act::Url(_) | Act::Session(_)) if at.slot == Slot::Nook => {
                if !matches!(a, Act::Open(What::Menu(_))) && !self.st.nook_pinned {
                    self.close_nook();
                }
                return Some(a);
            }
            a => return Some(a),
        }
        None
    }
    fn water_changed(&mut self) {
        self.unsaved.water = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    /// Everything that sends, off. Later the same things come back on.
    fn airplane(&mut self, on: bool) {
        let n = &self.st.net;
        let (wifi, bluetooth) = if on {
            self.grounded = Some((n.wifi == Some(true), n.bluetooth == Some(true)));
            (n.wifi == Some(true), n.bluetooth == Some(true))
        } else {
            let (w, b) = self.grounded.take().unwrap_or((true, true));
            (w && n.wifi.is_some(), b && n.bluetooth.is_some())
        };
        if wifi {
            self.st.net.wifi = Some(!on);
            let _ = self.to.net.send(net::Cmd::WifiPower(!on));
        }
        if bluetooth {
            self.st.net.bluetooth = Some(!on);
            let _ = self.to.net.send(net::Cmd::BluetoothPower(!on));
        }
        self.dirty |= topic::NET;
    }
    /// Once a minute: has it been long since the last glass?
    pub fn thirst(&mut self) {
        let hour = self.st.now.rem_euclid(86400) / 3600;
        if !self.st.cfg.notch.remind || self.drank.elapsed() < THIRSTY {
            return;
        }
        self.drank = Instant::now();
        if (8..21).contains(&hour) && self.st.water.total(self.st.today()) < self.st.cfg.notch.water_goal && !self.quiet() {
            self.say(tr("Time for a glass of water"), "");
        }
    }

    /// Where the pointer took hold of it: how far from its middle, as a share of the screen.
    pub fn grip_nook(&self, n: usize, x: f32) -> f32 {
        let w = self.screens[n].ctx.w;
        (x - crate::views::notch::middle(&self.st, w)) / w
    }
    pub fn drag_nook(&mut self, n: usize, x: f32, grip: f32) {
        let w = self.screens[n].ctx.w;
        self.st.nook_held = true;
        self.set(|c| c.notch.at = (x / w - grip).clamp(0.0, 1.0));
    }
    /// A file from another program is over it.
    pub fn nook_dragged(&mut self) {
        self.cancel(Tick::NookOut);
        if !self.st.nook_shows(Nook::Shelf) {
            self.open_nook();
            self.turn_to(Nook::Shelf);
        }
    }
    /// The towns that go with what was typed.
    pub fn look_for_towns(&mut self) {
        let q = self.st.draft(Field::Town).trim().to_string();
        if q.chars().count() >= 2 {
            jobs::towns(&self.link, &q);
        } else if !self.st.towns.is_empty() {
            self.st.towns.clear();
            self.dirty |= topic::VIEW;
        }
    }
    /// How far a point is up on something that stands, 0–1.
    pub fn upright(r: Rect, y: f32) -> f32 {
        1.0 - ((y - r.y) / r.h.max(1.0)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_can_be_left_out_but_not_all_of_them() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        assert_eq!(st.nooks(), Nook::ALL);
        st.cfg.notch.hidden = vec!["water".into(), "clips".into(), "something else".into()];
        assert!(st.nooks().len() == 9 && !st.nooks().contains(&Nook::Water));
        // A link still leads there, and back.
        st.nook = Nook::Water;
        assert!(st.nooks().contains(&Nook::Water));
        st.cfg.notch.hidden = Nook::ALL.map(Nook::key).to_vec();
        assert_eq!((st.nooks(), st.first_nook()), (vec![Nook::Home], Nook::Home));
        st.cfg.notch.hidden = vec!["home".into()];
        assert_eq!(st.first_nook(), Nook::Music);
    }
}
