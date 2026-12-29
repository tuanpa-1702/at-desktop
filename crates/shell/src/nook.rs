//! What opens and closes the notch, and what is done on it. Its pages are in `views/notch.rs`.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::input::Grab;
use crate::jobs;
use crate::overlay::Slot;
use crate::state::*;
use crate::views::topic;
use crate::win;
use smooth_core::config::{Edge, Rest};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::stash::Sort;
use smooth_core::store::Pad;
use smooth_core::Rect;
use smooth_platform::{net, power, util, wins};
use std::time::{Duration, Instant};

/// Long enough for a pointer that only passes by.
const IN: u64 = 140;
const OUT: u64 = 420;
/// The next page may be narrower and leave the pointer beside it.
const TURNED: u64 = 1700;
/// How often the eyes look for the pointer: about as often as a screen shows something new.
const GAZE: u64 = 10;
/// And how often while it rests.
const DOZE: u64 = 30;
/// How long they keep looking at a pointer that has stopped.
const RESTS: Duration = Duration::from_millis(900);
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
        // Notes are kept, but nobody wants to look for them again in the middle of a word.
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
            Nook::Search => {
                self.st.drafts.insert(Field::Search, TextBox::default());
                (self.st.results, self.st.selected) = (vec![], 0);
                self.refresh_apps();
                jobs::recent(&self.link);
            }
            Nook::Clips => {
                self.st.drafts.insert(Field::Clips, TextBox::default());
                self.sort_clips(Sort::All);
            }
            Nook::Walls => jobs::wallpapers(&self.link),
            Nook::Screen => {
                self.st.screen_day = 0;
                self.screen_time();
            }
            Nook::Notes => self.open_pad(self.st.pad),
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
        if self.st.eyes.take().is_some() && self.st.cfg.notch.rest != Rest::Eyes {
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
            _ if n.rest == Rest::Eyes => 2,
            EyeStay::Short => 0,
            EyeStay::Normal => 1,
            EyeStay::Long => 2,
        };
        let show = smooth_compose::ink::Show { n: (dice >> 32) as u32, mirror: dice & 1 == 1, long, rage: n.eye_rage };
        self.st.eyes = Some(show);
        self.later(Tick::Eyes, show.time().as_millis() as u64 + 40);
        self.gazed = (util::cursor(), None);
        self.later(Tick::Gaze, GAZE);
    }
    /// They look after the pointer while it moves, and around by themselves while it rests. Only while they are there.
    pub fn gaze(&mut self) {
        if self.st.eyes.is_none() || !self.st.cfg.notch.eye_follow {
            return;
        }
        let at = util::cursor();
        let to = if at != self.gazed.0 {
            self.gazed = (at, Some(Instant::now()));
            Some(Some(at))
        } else if self.gazed.1.is_some_and(|t| t.elapsed() > RESTS) {
            self.gazed.1 = None;
            Some(None)
        } else {
            None
        };
        if let Some(to) = to {
            for s in &self.screens {
                let _ = s.look_at(to, self.motion);
            }
        }
        self.after(Tick::Gaze, if self.gazed.1.is_some() { GAZE } else { DOZE });
    }
    /// How long the clock is there. Alone, the eyes do not wait for it.
    pub fn next_glance(&mut self) {
        use smooth_core::config::EyePace;
        self.later(
            Tick::Eyes,
            match self.st.cfg.notch.eye_pace {
                _ if self.st.cfg.notch.rest == Rest::Eyes => 0,
                EyePace::Calm => 30_000,
                EyePace::Normal => 10_000,
                EyePace::Lively => 5_000,
            },
        );
    }

    // It has the keyboard only while something is being written on it.

    pub fn nook_typing(&self) -> bool {
        self.st.nook_open && self.shown.panel.is_none() && self.st.field.is_some_and(Field::on_nook)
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
        if !self.nook_typing() && !(self.shown.panel.is_none() && self.st.field.is_some_and(Field::on_nook)) {
            return;
        }
        self.set_field(None);
        let mine = wins::foreground();
        if self.before != 0 && self.screens.iter().any(|s| s.input == mine) && wins::exists(self.before) {
            wins::activate(self.before);
        }
        self.before = 0;
    }

    fn open_pad(&mut self, n: usize) {
        self.st.pad = n.min(self.st.pads.len().saturating_sub(1));
        let t = self.st.pads.get(self.st.pad).map_or("", |p| p.text.as_str());
        let mut t = TextBox::new(t);
        t.place(0, false);
        self.st.drafts.insert(Field::Pad, t);
        self.dirty |= topic::VIEW | topic::EDIT;
    }
    /// What is written is kept while it is being written.
    pub fn pad_changed(&mut self) {
        if self.st.pads.is_empty() {
            self.st.pads.push(Pad::default());
            self.st.pad = 0;
        }
        let text = self.st.draft(Field::Pad).to_string();
        if let Some(p) = self.st.pads.get_mut(self.st.pad) {
            *p = Pad { text, at: util::now() };
        }
        self.unsaved.pads = true;
        self.after(Tick::Save, 800);
        self.dirty |= topic::LISTS;
    }

    /// What is only asked for on the notch. Anything else is given back.
    pub fn nook_act(&mut self, a: Act, at: At) -> Option<Act> {
        match a {
            Act::NookOpen => self.open_nook(),
            Act::Nook(p) => self.turn_to(p),
            Act::NookPin => {
                self.st.nook_pinned ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::NookPower(on) => {
                self.st.nook_power = on;
                self.st.hibernates = util::session::can_hibernate();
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
            Act::PadNew => {
                self.stop_typing();
                // An empty one is as good as a new one.
                if self.st.pads.first().is_none_or(|p| !p.text.trim().is_empty()) {
                    self.st.pads.insert(0, Pad { text: String::new(), at: util::now() });
                }
                self.open_pad(0);
                self.set_field(Some(Field::Pad));
                if let Some(h) = self.screens.iter().find(|s| s.m.id == self.st.main).map(|s| s.input) {
                    self.nook_type(h);
                }
            }
            Act::PadOpen(n) => {
                self.stop_typing();
                self.open_pad(n);
            }
            Act::PadDelete(n) => {
                self.stop_typing();
                if n < self.st.pads.len() {
                    self.st.pads.remove(n);
                }
                self.unsaved.pads = true;
                self.after(Tick::Save, 500);
                self.open_pad(n);
            }
            Act::ScreenSpan(n) => {
                (self.st.screen_span, self.st.screen_day) = (n, 0);
                self.dirty |= topic::VIEW;
            }
            Act::TopBy(memory) => {
                self.st.top_mem = memory;
                self.st.top.clear();
                self.later(Tick::Stats, 0);
                self.dirty |= topic::VIEW;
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
            a @ (Act::Open(_) | Act::Url(_) | Act::Session(_) | Act::Result(_) | Act::Launch(_) | Act::NoteOpen(_) | Act::ColorPicker) if at.slot == Slot::Nook => {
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
        assert!(st.nooks().len() == Nook::ALL.len() - 2 && !st.nooks().contains(&Nook::Water));
        // A link still leads there, and back.
        st.nook = Nook::Water;
        assert!(st.nooks().contains(&Nook::Water));
        st.cfg.notch.hidden = Nook::ALL.map(Nook::key).to_vec();
        assert_eq!((st.nooks(), st.first_nook()), (vec![Nook::Home], Nook::Home));
        st.cfg.notch.hidden = vec!["home".into()];
        assert_eq!(st.first_nook(), Nook::Music);
    }
}
