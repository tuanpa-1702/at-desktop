//! The black island at the top edge of the main screen. At rest it tells the time and what plays;
//! pointed at, it opens into pages.
use super::bar::{degrees, sky_glyph};
use super::pages;
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::color::{rgb, Color, Palette};
use smooth_compose::ink::{Face, Line, RAGE};
use smooth_core::config::{Config, EyeInk, EyeShape, EyeSize, HelloInk, HelloPace, Notch, Rest, TouchShape};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, tr, weekday_short};
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;
use std::rc::Rc;

/// This much of it lies above the edge of the screen, so its upper corners are never seen.
pub const TOP: f32 = 40.0;
/// So far below the edge is it as a pill.
const GAP: f32 = 8.0;
pub const REST_H: f32 = 32.0;
/// As a pill it lies within the status bar, with so much of the bar above and below it.
const INSET: f32 = 2.0;
pub const W: f32 = 580.0;
/// While it says hello.
const HELLO_H: f32 = 118.0;
/// Every page is that large, so that nothing moves from one to the next.
const H: f32 = 272.0;
/// The row of tabs, and what is kept free at both of its ends.
const TABS: f32 = 48.0;
const SIDE: f32 = 38.0;
/// The dot under a tab.
pub const TAB: &str = "tab";
/// Where the scrolled lists and the right half of most pages begin.
const RIGHT: f32 = 206.0;
const RIGHT_W: f32 = 340.0;

pub const BASE: Color = rgb(0x0b0c10);
pub const SKY: Color = rgb(0x5bb8ff);
pub const BLUE: Color = rgb(0x3d9bff);
const DEEP: Color = rgb(0x1f6bff);
pub const ORANGE: Color = rgb(0xff9f0a);
pub const GREEN: Color = rgb(0x30d158);
pub const RED: Color = rgb(0xff6961);
pub const VIOLET: Color = rgb(0xa78bfa);
const COLD: Color = rgb(0x62d6b0);
const MILD: Color = rgb(0xb4d03c);
const WARM: Color = rgb(0xffc412);

/// Always dark, whatever the rest of the interface looks like.
pub fn palette(st: &State) -> Palette {
    let accent = if st.pal.dark { st.pal.accent } else { st.accent };
    Palette {
        card: Color::WHITE.alpha(0.09),
        raised: Color::WHITE.alpha(0.24),
        track: Color::WHITE.alpha(0.16),
        well: Color::WHITE.alpha(0.07),
        tint: (BASE, BASE),
        solid: BASE,
        rim: BASE.alpha(0.0),
        ..Palette::new(true, accent, 0.95)
    }
}

pub fn island(st: &State) -> bool {
    st.cfg.notch.shape == TouchShape::Island
}
/// How much of it is out of sight, and where its upper edge is on the screen.
fn hidden(st: &State) -> f32 {
    if island(st) { 0.0 } else { TOP }
}
pub fn upper(st: &State) -> f32 {
    match (island(st), st.cfg.bar.banded()) {
        (true, true) => INSET,
        (true, false) => GAP,
        _ => -TOP,
    }
}
/// How high it is at rest.
fn rest_h(st: &State) -> f32 {
    match (st.cfg.bar.banded(), island(st)) {
        (true, true) => super::band::height(st) - 2.0 * INSET,
        (true, false) => super::band::height(st),
        _ => REST_H,
    }
}
/// How large what it shows at rest is. On the status bar it goes with that.
fn zoom(st: &State) -> f32 {
    if st.cfg.bar.banded() { super::band::zoom(st) } else { 1.0 }
}
pub fn radius(st: &State, open: bool, h: f32) -> f32 {
    match (island(st), open) {
        (true, true) => 36.0,
        // A pill, until it has to say more.
        (true, false) => (h / 2.0).min(44.0),
        (false, true) => 30.0,
        (false, false) => ((h - TOP) * 0.4375).max(14.0).min((h - TOP) * 0.46).min(34.0),
    }
}
pub fn size(st: &State, page: Option<Nook>) -> (f32, f32) {
    let (w, h) = room(st, page);
    (w, h + hidden(st))
}
/// Its size as far as it can be seen.
fn room(st: &State, page: Option<Nook>) -> (f32, f32) {
    match page {
        None if st.greets() => {
            let k = st.cfg.notch.hello_size;
            ((if line_of(&st.cfg.notch.hello_text).is_some() { 296.0 } else { 340.0 } * k).round(), (HELLO_H * k).round())
        }
        None if music(st) || st.timer.is_some() => ((196.0 * zoom(st)).round(), rest_h(st)),
        // The eyes come and go in the place of the clock, so nothing changes its size for them.
        None => (clock_width(st), rest_h(st)),
        Some(_) => (W, H),
    }
}
/// Where its middle goes on a screen that wide, so that all of a page fits.
pub fn middle(st: &State, w: f32) -> f32 {
    let half = W / 2.0 + 16.0;
    if w < half * 2.0 || st.cfg.bar.banded() {
        w / 2.0
    } else {
        (w * st.cfg.notch.at).clamp(half, w - half).round()
    }
}

/// "hello" in one stroke, from the left to the right.
static HELLO: Line = Line {
    from: (4.0, 100.0),
    curves: &[
        [20.0, 92.0, 48.0, 58.0, 52.0, 28.0],
        [54.0, 10.0, 43.0, 3.0, 37.0, 18.0],
        [30.0, 38.0, 28.0, 76.0, 24.0, 104.0],
        [28.0, 84.0, 42.0, 60.0, 55.0, 60.0],
        [67.0, 61.0, 58.0, 84.0, 59.0, 95.0],
        [60.0, 106.0, 72.0, 105.0, 82.0, 97.0],
        [96.0, 88.0, 112.0, 74.0, 109.0, 64.0],
        [105.0, 55.0, 90.0, 60.0, 88.0, 80.0],
        [86.0, 99.0, 100.0, 107.0, 115.0, 101.0],
        [132.0, 94.0, 154.0, 56.0, 157.0, 28.0],
        [159.0, 10.0, 148.0, 4.0, 143.0, 19.0],
        [136.0, 40.0, 133.0, 74.0, 134.0, 90.0],
        [135.0, 106.0, 148.0, 106.0, 157.0, 99.0],
        [172.0, 90.0, 194.0, 56.0, 197.0, 28.0],
        [199.0, 10.0, 188.0, 4.0, 183.0, 19.0],
        [176.0, 40.0, 173.0, 74.0, 174.0, 90.0],
        [175.0, 105.0, 186.0, 106.0, 194.0, 99.0],
        // The last letter goes round once, and out over its top.
        [201.0, 93.0, 203.0, 88.0, 203.5, 82.0],
        [204.0, 70.0, 213.0, 61.0, 224.0, 61.0],
        [236.0, 61.0, 244.0, 71.0, 243.0, 83.0],
        [242.0, 95.0, 233.0, 102.0, 223.0, 102.0],
        [211.0, 102.0, 203.0, 93.0, 203.5, 82.0],
        [204.0, 70.0, 213.0, 60.0, 225.0, 62.0],
        [238.0, 65.0, 250.0, 72.0, 264.0, 64.0],
    ],
    size: (268.0, 110.0),
    pen: 6.6,
};
/// The words that are drawn with a pen. The others are set in a handwriting typeface.
pub fn line_of(words: &str) -> Option<&'static Line> {
    words.eq_ignore_ascii_case(Notch::HELLO).then_some(&HELLO)
}
fn ink(st: &State, i: HelloInk) -> Vec<Color> {
    let a = palette(st).accent;
    match i {
        HelloInk::White => vec![Color::WHITE, Color::WHITE],
        HelloInk::Accent => vec![a, a.mix(Color::WHITE, 0.45)],
        HelloInk::Rainbow => [0xff6b6b, 0xffb14d, 0x5be08a, 0x4db8ff, 0xb57bff].map(rgb).to_vec(),
    }
}
/// How long the pen takes.
pub fn writing(p: HelloPace) -> std::time::Duration {
    std::time::Duration::from_millis(match p {
        HelloPace::Slow => 3200,
        HelloPace::Normal => 2200,
        HelloPace::Fast => 1300,
    })
}
/// How wide it is with nothing but the time on it.
fn clock_width(st: &State) -> f32 {
    (if st.cfg.notch.date { 186.0 } else { 128.0 } * zoom(st)).round()
}
pub fn face(st: &State) -> Face {
    let n = &st.cfg.notch;
    let (eye, gap, pupil) = match n.eye_look {
        EyeShape::Angry => ((32.0, 32.0), 26.0, Some((20.6, 20.6))),
        EyeShape::Round => ((21.0, 21.0), 7.0, Some((11.0, 11.0))),
        EyeShape::Tall => ((16.0, 22.0), 7.0, Some((9.0, 12.0))),
        EyeShape::Dots => ((9.0, 20.0), 14.0, None),
    };
    let col = match n.eye_ink {
        EyeInk::White => rgb(0xf0f0f0),
        EyeInk::Red => RAGE,
        EyeInk::Accent => palette(st).accent,
    };
    let f = Face { eye, gap, pupil, angry: n.eye_look == EyeShape::Angry, turn: (0.0, 0.0), col, dark: BASE };
    // The largest are as high and wide as there is room beside the edges.
    let room = ((rest_h(st) - 6.0 * rest_h(st) / REST_H) / f.height()).min((clock_width(st) - 18.0) / f.width());
    let k = room
        * match n.eye_size {
            EyeSize::Normal => 0.75,
            EyeSize::Large => 0.9,
            EyeSize::Huge => 1.0,
        };
    let by = |(w, h): (f32, f32)| (w * k, h * k);
    let f = Face { eye: by(eye), gap: gap * k, pupil: pupil.map(by), ..f };
    if !n.eye_turn {
        return f;
    }
    // As far as there is room beside and below them. Eyes without pupils move by themselves as well.
    let beside = (clock_width(st) - f.width()) / 2.0 - if f.pupil.is_none() { f.reach() } else { 0.0 };
    Face { turn: ((beside - 7.0).clamp(2.0, 12.0), ((rest_h(st) - f.height()) / 2.0 - 1.5).clamp(0.0, 3.0)), ..f }
}

/// The eyes are there instead of the clock. Whatever happens on Touch comes first.
pub fn watches(st: &State) -> bool {
    st.eyes.is_some() && idle(st)
}
/// Nothing but the time could be seen.
pub fn idle(st: &State) -> bool {
    let n = &st.cfg.notch;
    n.on && n.rest != Rest::Clock && !st.nook_open && !st.greets() && !music(st) && st.timer.is_none()
}

pub fn music(st: &State) -> bool {
    st.track.as_ref().is_some_and(|t| t.playing)
}

pub fn name(p: Nook) -> &'static str {
    match p {
        Nook::Home => tr("Home"),
        Nook::Music => tr("Music"),
        Nook::Calendar => tr("Calendar"),
        Nook::Water => tr("Water"),
        Nook::Tasks => tr("To do"),
        Nook::Focus => tr("Focus"),
        Nook::Shelf => tr("Files"),
        Nook::Clips => tr("Clipboard"),
        Nook::System => tr("System"),
        Nook::Control => tr("Control Center"),
        Nook::Weather => tr("Weather"),
        Nook::Search => tr("Search"),
        Nook::Ai => "AI",
        Nook::Notes => tr("Notes"),
        Nook::Walls => tr("Wallpaper"),
        Nook::Screen => tr("Screen time"),
        Nook::Alerts => tr("Notifications"),
    }
}
pub fn set(f: impl Fn(&mut Config) + 'static) -> Act {
    Act::Set(Rc::new(f))
}

fn glyph(p: Nook) -> char {
    match p {
        Nook::Home => g::HOME,
        Nook::Music => g::MUSIC,
        Nook::Search => g::SEARCH,
        Nook::Ai => g::ROBOT,
        Nook::Calendar => g::CALENDAR,
        Nook::Tasks => g::TODO,
        Nook::Notes => g::NOTE,
        Nook::Weather => g::CLOUD,
        Nook::Focus => g::TIMER,
        Nook::Water => g::DROP,
        Nook::Walls => g::PICTURE,
        Nook::Shelf => g::BOX,
        Nook::System => g::PULSE,
        Nook::Screen => g::CLOCK,
        Nook::Clips => g::PASTE,
        Nook::Alerts => g::BELL,
        Nook::Control => g::SLIDERS,
    }
}

pub fn draw(ui: &mut Ui, page: Option<Nook>) {
    let mut a = ui.p.area();
    a.cut_top(hidden(ui.st));
    let Some(p) = page else { return rest(ui, a) };
    tabs(ui, p, a.y);
    let y = a.y + TABS;
    match p {
        Nook::Home => pages::home(ui, y),
        Nook::Music => pages::player(ui, y),
        Nook::Search => pages::search(ui, y),
        Nook::Ai => pages::ai(ui, y),
        Nook::Calendar => pages::calendar(ui, y),
        Nook::Tasks => pages::tasks(ui, y),
        Nook::Notes => pages::pads(ui, y),
        Nook::Walls => pages::walls(ui, y),
        Nook::Shelf => pages::shelf(ui, y),
        Nook::Clips => pages::clips(ui, y),
        Nook::System => pages::system(ui, y),
        Nook::Screen => pages::screen(ui, y),
        Nook::Alerts => pages::alerts(ui, y),
        Nook::Control => pages::control(ui, y),
        Nook::Water | Nook::Focus | Nook::Weather => {
            // One card for what is told, one for what can be done.
            let left = if p == Nook::Weather { 188.0 } else { 162.0 };
            pages::card(ui, rect(pages::L, y, left, pages::CH));
            pages::card(ui, rect(pages::L + left + 8.0, y, pages::CW - left - 8.0, pages::CH));
            match p {
                Nook::Water => water(ui, y + 29.0),
                Nook::Focus => focus(ui, y - 12.0),
                _ => weather(ui, y + 27.0),
            }
        }
    }
}

/// The row of pages, with a dot under the one on show that glides to the next. The pin and the settings
/// stand at its ends.
fn tabs(ui: &mut Ui, p: Nook, y: f32) {
    let c = ui.c;
    let all = ui.st.nooks();
    let step = ((W - 2.0 * SIDE) / all.len() as f32).min(36.0);
    let left = (W - step * all.len() as f32) / 2.0;
    for (i, k) in all.into_iter().enumerate() {
        let r = rect(left + i as f32 * step, y + 7.0, step, 30.0);
        let on = k == p;
        ui.p.icon(glyph(k), rect(r.x, r.y, r.w, 26.0), 15.0, if on { c.text } else { c.dim });
        let s = ui.spot(rect(r.x + 0.5, r.y, r.w - 1.0, 27.0), name(k), 9.0, Act::Nook(k));
        s.role = Role::Radio(on);
        s.tip = Some(name(k).into());
        if on {
            ui.out.sprites.push(Sprite { key: TAB.into(), r: rect(r.cx() - 7.0, y + 36.0, 14.0, 3.5), draw: Drawn::Dot(c.text), magnify: false });
        }
    }
    let pin = rect(8.0, y + 8.0, 26.0, 26.0);
    ui.p.icon(if ui.st.nook_pinned { g::PINNED } else { g::PIN }, pin, 12.0, if ui.st.nook_pinned { c.accent } else { c.faint });
    ui.spot(pin, tr("Keep open"), 13.0, Act::NookPin).role = Role::Toggle(ui.st.nook_pinned);
    let gear = rect(W - 34.0, y + 8.0, 26.0, 26.0);
    ui.p.icon(g::SETTINGS, gear, 12.0, c.faint);
    ui.spot(gear, tr("Settings"), 13.0, Act::Open(What::Settings(Page::Notch)));
}

/// Closed: the time, with the song or the timer beside it.
fn rest(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.greets() {
        let n = &st.cfg.notch;
        ui.out.hello = Some(Hello { r: rect(26.0 * n.hello_size, a.y + 12.0 * n.hello_size, a.w - 52.0 * n.hello_size, a.h - 26.0 * n.hello_size), words: n.hello_text.clone(), cols: ink(st, n.hello_ink), time: writing(n.hello_pace) });
        let s = ui.spot(rect(0.0, 0.0, a.w, a.bottom()), &n.hello_text, 0.0, Act::NookOpen);
        s.glow = None;
        return;
    }
    if let Some(show) = st.eyes.filter(|_| watches(st)) {
        let f = face(st);
        ui.out.eyes = Some(((a.x + a.w / 2.0, f.middle(a.y + a.h / 2.0)), f, show));
        let s = ui.spot(rect(0.0, 0.0, a.w, a.bottom()), tr("Open"), 0.0, Act::NookOpen);
        s.glow = None;
        s.detail = st.clock(minutes(st.now));
        return;
    }
    let time = match &st.timer {
        Some(t) => countdown(t.left().as_secs_f32().ceil() as i64),
        None => st.clock(minutes(st.now)),
    };
    let k = zoom(st);
    if st.cfg.notch.date && !music(st) && st.timer.is_none() {
        let d = st.today();
        let short: String = smooth_core::i18n::month(d.m).chars().take(3).collect();
        let day = format!("{} {} {short}", capital(weekday_short(d.weekday())), d.d);
        let (w, more) = (ui.p.measure(&time, 13.5 * k, 700), ui.p.measure(&day, 12.5 * k, 400));
        let x = (a.w - w - 9.0 * k - more) / 2.0;
        ui.text(&time, rect(x, a.y - 1.0, w + 2.0, a.h), 13.5 * k, 700, c.text);
        ui.text(&day, rect(x + w + 9.0 * k, a.y - 1.0, more + 4.0, a.h), 12.5 * k, 400, c.dim);
    } else {
        ui.center(&time, rect(a.x, a.y - 1.0, a.w, a.h), 13.5 * k, 700, if st.timer.is_some() { ORANGE } else { c.text });
    }
    let s = (20.0 * k).min(a.h - 6.0);
    let left = rect(12.0 * k, a.y + (a.h - s) / 2.0, s, s);
    if music(st) {
        match &st.cover {
            Some(k) => ui.p.image(&k.1, left, s / 4.0, 1.0),
            None => ui.p.icon(g::MUSIC, left, 14.0 * k, c.text),
        }
        ui.out.wave = Some((rect(a.w - 13.0 * k - 22.0, a.y + (a.h - 14.0 * k) / 2.0, 22.0, 14.0 * k), super::bar::music_color(st)));
    } else if st.timer.is_some() {
        ui.p.icon(g::TIMER, left, 14.0 * k, ORANGE);
    }
    let s = ui.spot(rect(0.0, 0.0, a.w, a.bottom()), tr("Open"), 0.0, Act::NookOpen);
    s.glow = None;
    s.detail = time;
}

/// Text at a point; it may be as wide as `w`.
pub fn put(ui: &Ui, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, col: Color) {
    ui.text(s, rect(x, y, w, (size * 1.4).ceil()), size, if bold { 700 } else { 400 }, col);
}
pub fn mid(ui: &Ui, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, col: Color) {
    ui.center(s, rect(x, y, w, (size * 1.4).ceil()), size, if bold { 700 } else { 400 }, col);
}
/// A small button as wide as its words. Returns where the next one goes.
pub fn pill(ui: &mut Ui, x: f32, y: f32, label: &str, act: Act, bg: Color, fg: Color) -> f32 {
    let r = rect(x, y, ui.p.measure(label, 12.0, 700).ceil() + 24.0, 27.0);
    ui.p.fill(r, 13.5, bg);
    ui.center(label, r, 12.0, 700, fg);
    ui.spot(r, label, 13.5, act);
    r.right() + 7.0
}
fn round(ui: &mut Ui, r: Rect, gl: char, size: f32, label: &str, act: Act, bg: Color) {
    ui.p.circle(r.cx(), r.cy(), r.h / 2.0, bg);
    ui.p.icon(gl, r, size, ui.c.text);
    ui.spot(r, label, r.h / 2.0, act);
}
/// A line that is full up to `v`.
pub fn level(ui: &Ui, r: Rect, v: f32, col: Color) {
    ui.p.fill(r, r.h / 2.0, ui.c.track);
    if v > 0.0 {
        ui.p.fill(rect(r.x, r.y, (r.w * v.min(1.0)).max(r.h), r.h), r.h / 2.0, col);
    }
}
/// Previous, play and next. `k` scales them.
pub fn transport(ui: &mut Ui, cx: f32, cy: f32, step: f32, k: f32) {
    let c = ui.c;
    let (some, playing, prev, next) = ui.st.track.as_ref().map_or((false, false, false, false), |t| (true, t.playing, t.can_prev, t.can_next));
    let on = |b: bool| if b { c.text } else { c.faint };
    for (x, gl, size, l, yes, cmd) in [
        (cx - step, g::PREV, 15.0, tr("Previous"), prev, Cmd::Prev),
        (cx, if playing { g::PAUSE } else { g::PLAY }, 19.0, if playing { tr("Pause") } else { tr("Play") }, some, Cmd::Toggle),
        (cx + step, g::NEXT, 15.0, tr("Next"), next, Cmd::Next),
    ] {
        let r = rect(x - 17.0 * k, cy - 17.0 * k, 34.0 * k, 34.0 * k);
        ui.p.icon(gl, r, size * k, on(yes));
        if yes {
            ui.spot(r, l, r.h / 2.0, Act::Media(cmd));
        }
    }
}
pub fn cover(ui: &Ui, r: Rect, radius: f32) {
    match &ui.st.cover {
        Some(k) if ui.st.track.is_some() => ui.p.image(&k.1, r, radius, 1.0),
        _ => {
            ui.p.fill(r, radius, ui.c.card);
            ui.p.icon(g::MUSIC, r, r.h * 0.36, ui.c.dim);
        }
    }
}

// ---- Water ----

fn litres(ml: u32) -> String {
    let s = format!("{:.2}", ml as f32 / 1000.0);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{} L", if smooth_core::i18n::decimal_comma() { s.replace('.', ",") } else { s.into() })
}

fn water(ui: &mut Ui, y: f32) {
    let (st, c, today) = (ui.st, ui.c, ui.st.today());
    let (sum, n) = (st.water.total(today), &st.cfg.notch);
    let v = sum as f32 / n.water_goal as f32;
    let (cx, cy) = (101.0, y + 75.0);
    ui.out.flow = Some(Flow { r: rect(cx - 53.0, cy - 53.0, 106.0, 106.0), shown: 106.0, kind: FlowKind::Water(v.min(1.0)) });
    ui.p.ring(cx, cy, 66.0, 9.0, v, SKY.mix(DEEP, 0.4), rgb(0x36424c));
    mid(ui, &litres(sum), cx - 53.0, cy - 21.0, 106.0, 20.0, true, c.text);
    mid(ui, &tr("of {}").replace("{}", &litres(n.water_goal)), cx - 53.0, cy + 5.0, 106.0, 11.5, true, rgb(0xd5e8fa));

    let big = format!("{}%", (v * 100.0) as u32);
    let w = ui.p.measure(&big, 26.0, 700);
    put(ui, &big, RIGHT, y - 3.0, w + 4.0, 26.0, true, SKY);
    put(ui, tr("of today’s goal"), RIGHT + w + 12.0, y + 8.0, 200.0, 14.0, true, c.dim);
    let left = if sum >= n.water_goal { tr("Goal reached").to_string() } else { tr("{} to go").replace("{}", &litres(n.water_goal - sum)) };
    put(ui, &left, RIGHT, y + 33.0, RIGHT_W, 12.5, false, c.dim);

    let y2 = y + 56.0;
    let days: Vec<(Date, u32)> = (0..8).map(|i| today.add(i - 7)).map(|d| (d, st.water.total(d))).collect();
    let most = days.iter().map(|d| d.1).max().unwrap_or(0).max(n.water_goal) as f32;
    for (i, (d, ml)) in days.iter().enumerate() {
        let x = RIGHT + i as f32 * 42.0;
        let h = if *ml == 0 { 3.0 } else { (32.0 * *ml as f32 / most).max(6.0) };
        let now = i == 7;
        ui.p.fill(rect(x, y2 + 36.0 - h, 37.0, h), 4.0, if *ml == 0 { c.track } else if now { SKY } else { DEEP });
        mid(ui, if now { tr("Today") } else { weekday_short(d.weekday()) }, x - 4.0, y2 + 38.0, 45.0, 9.0, false, if now { SKY } else { c.dim });
    }
    let y = y + 111.0;
    let r = rect(RIGHT, y, 106.0, 33.0);
    ui.p.fill(r, 16.5, rgb(0x1c4c8c));
    ui.p.icon(g::DROP, rect(r.x + 9.0, r.y, 20.0, r.h), 13.0, SKY);
    ui.text(&format!("+{} ml", n.glass), rect(r.x + 33.0, r.y, r.w - 36.0, r.h), 13.0, 700, c.text);
    ui.spot(r, tr("Water Drink"), 16.5, Act::Drink(n.glass));
    round(ui, rect(RIGHT + 113.0, y, 33.0, 33.0), g::SLIDERS, 14.0, tr("Goal and glass"), Act::Open(What::Settings(Page::Notch)), c.card);
    round(ui, rect(RIGHT + 153.0, y, 33.0, 33.0), g::BELL, 14.0, tr("Remind me every hour"), set(|c| c.notch.remind ^= true), if n.remind { BLUE } else { c.card });
    if let Some(s) = ui.out.spots.last_mut() {
        s.role = Role::Toggle(n.remind);
    }
    if sum > 0 {
        pill(ui, RIGHT + 194.0, y + 3.0, tr("Undo"), Act::DrinkUndo, c.card, c.text);
    }
}

// ---- Focus ----

/// The ring on the left with something large in it.
fn dial(ui: &Ui, y: f32, v: f32, big: &str, small: &str, col: Color) {
    ui.p.ring(101.0, y + 114.0, 61.0, 8.0, v, col, ui.c.track);
    mid(ui, big, 45.0, y + 92.0, 112.0, 27.0, true, ui.c.text);
    mid(ui, small, 51.0, y + 128.0, 100.0, 11.5, false, ui.c.dim);
}

/// Time left, how much of it, a word for the state, and what the button does.
pub fn clock_state(st: &State) -> (String, f32, &'static str, &'static str) {
    match &st.timer {
        Some(t) => {
            let left = t.left().as_secs_f32();
            let paused = t.paused.is_some();
            (countdown(left.ceil() as i64), left / t.total.max(1) as f32, if paused { tr("Paused") } else { tr("Running") }, if paused { tr("Resume") } else { tr("Pause") })
        }
        None => (countdown(st.cfg.home.focus_minutes * 60), 1.0, tr("Ready"), tr("Start")),
    }
}
fn focus(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let (left, v, state, label) = clock_state(st);
    dial(ui, y, v, &left, state, ORANGE);
    let head = if st.timer.as_ref().is_some_and(|t| t.focus) { tr("Focus: alerts are quiet") } else { tr("Pick a length, then start") };
    put(ui, head, RIGHT, y + 56.0, RIGHT_W, 16.0, true, c.text);
    let mut x = RIGHT;
    for m in [15, 25, 45, 60] {
        let on = st.cfg.home.focus_minutes == m;
        x = pill(ui, x, y + 98.0, &format!("{m} {}", tr("min")), set(move |c| c.home.focus_minutes = m), if on { c.raised } else { c.card }, c.text);
    }
    let x = pill(ui, RIGHT, y + 138.0, label, if st.timer.is_some() { Act::TimerPause } else { Act::Focus }, ORANGE, Color::BLACK);
    if st.timer.is_some() {
        pill(ui, x, y + 138.0, tr("End"), Act::TimerStop, c.card, c.text);
    }
}

// ---- Weather ----

pub fn sky_name(s: Sky) -> &'static str {
    super::widgets::sky_name(s)
}
/// Cold to warm, 0–1.
fn heat(v: f32) -> Color {
    if v < 0.5 {
        COLD.mix(MILD, v * 2.0)
    } else {
        MILD.mix(WARM, v * 2.0 - 1.0)
    }
}

fn weather(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let (cx, cy, q) = (114.0, y + 62.0, 57.0);
    /// The gauge is open at the bottom.
    const FROM: f32 = 222.0 / 360.0;
    const LONG: f32 = 276.0 / 360.0;
    let share = |t: f32, a: f32, b: f32| if b - a < 0.1 { 0.5 } else { ((t - a) / (b - a)).clamp(0.0, 1.0) };
    let typing = st.field == Some(Field::Town);
    let town = st.cfg.weather.town.as_ref().map(|t| t.name.as_str());
    match &st.weather {
        Some(w) => {
            const STEPS: usize = 46;
            for i in 0..STEPS {
                let at = |i: usize| FROM + LONG * i as f32 / STEPS as f32;
                ui.p.arc(cx, cy, q, 7.0, at(i), at(i + 1), heat(i as f32 / STEPS as f32));
            }
            let (lo, hi) = w.days.first().map_or((w.temp, w.temp), |d| (d.1, d.2));
            let (s, co) = ((FROM + LONG * share(w.temp, lo, hi)) * std::f32::consts::TAU).sin_cos();
            ui.p.circle(cx + q * s, cy - q * co, 6.5, c.text);
            ui.p.text(sky_glyph(w.sky, w.day), rect(cx - 30.0, y + 12.0, 60.0, 30.0), Ui::style(20.0, 400, c.text, Align::Center));
            mid(ui, &degrees(st, w.temp), cx - 60.0, y + 38.0, 126.0, 27.0, true, c.text);
            mid(ui, sky_name(w.sky), cx - 48.0, y + 73.0, 96.0, 12.0, true, c.text);
            mid(ui, &degrees(st, lo), cx - 60.0, y + 107.0, 40.0, 12.0, false, c.dim);
            mid(ui, &degrees(st, hi), cx + 20.0, y + 107.0, 40.0, 12.0, false, c.dim);
        }
        None => {
            ui.p.arc(cx, cy, q, 7.0, FROM, FROM + LONG, c.track);
            mid(ui, if town.is_some() { tr("Loading…") } else { tr("Which town?") }, cx - 50.0, y + 52.0, 100.0, 12.5, true, c.text);
        }
    }
    let place = rect(28.0, y + 125.0, 172.0, 24.0);
    if typing {
        ui.field(place, Field::Town, tr("Search for a town"), None, 12.0);
        for (i, t) in st.towns.iter().take(4).enumerate() {
            let r = rect(230.0, y + 4.0 + i as f32 * 34.0, 312.0, 31.0);
            ui.p.fill(r, 10.0, c.card);
            let w = (ui.p.measure(&t.name, 12.5, 700) + 8.0).min(150.0);
            ui.text(&t.name, rect(r.x + 12.0, r.y, w, r.h), 12.5, 700, c.text);
            ui.text(&t.region, rect(r.x + 12.0 + w, r.y, r.w - w - 20.0, r.h), 11.5, 400, c.dim);
            ui.spot(r, &format!("{}, {}", t.name, t.region), 10.0, Act::Town(t.clone()));
        }
        if st.towns.is_empty() {
            put(ui, tr("Weather comes from Open-Meteo once you choose one"), 232.0, y + 8.0, 310.0, 12.0, false, c.dim);
        }
        return;
    }
    let label = match (&st.weather, town) {
        (Some(w), Some(t)) => format!("{t} · {} {}", tr("feels"), degrees(st, w.feels)),
        (_, Some(t)) => t.to_string(),
        _ => tr("Choose a town").to_string(),
    };
    mid(ui, &label, place.x, place.y + 3.0, place.w, 12.0, true, c.dim);
    let s = ui.spot(place, tr("Search for a town"), 9.0, Act::Field(Field::Town));
    s.role = Role::Field;
    let Some(w) = &st.weather else { return };
    let days: Vec<_> = w.days.iter().take(4).collect();
    let (a, b) = days.iter().fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.1), m.1.max(d.2)));
    for (i, (d, lo, hi, sky)) in days.into_iter().enumerate() {
        let y = y + 7.0 + i as f32 * 34.0;
        let name = match i {
            0 => tr("Today").to_string(),
            1 => tr("Tomorrow").to_string(),
            _ => capital(weekday_short(d.weekday())),
        };
        put(ui, &name, 232.0, y, 72.0, 13.0, true, c.text);
        ui.p.text(sky_glyph(*sky, true), rect(304.0, y - 2.0, 28.0, 22.0), Ui::style(15.0, 400, c.text, Align::Center));
        ui.right(&degrees(st, *lo), rect(328.0, y, 34.0, 18.0), 13.0, 700, c.dim);
        let bar = rect(370.0, y + 6.5, 134.0, 5.0);
        ui.p.fill(bar, 2.5, c.track);
        let (from, to) = (share(*lo, a, b), share(*hi, a, b));
        let part = rect(bar.x + bar.w * from, bar.y, (bar.w * (to - from)).max(5.0), 5.0);
        ui.p.fill_gradient(part, 2.5, &[(0.0, COLD), (0.5, MILD), (1.0, WARM)], true);
        if i == 0 {
            ui.p.circle((bar.x + bar.w * share(w.temp, a, b)).clamp(part.x + 4.0, part.right().max(part.x + 5.0)), bar.cy(), 5.0, c.text);
        }
        ui.right(&degrees(st, *hi), rect(508.0, y, 36.0, 18.0), 13.0, 700, c.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::stash::StashKind;

    fn state() -> State {
        State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None })
    }
    #[test]
    fn it_grows_with_what_it_has_to_tell() {
        let mut st = state();
        let clock = size(&st, None);
        assert_eq!(clock.0, 128.0);
        // The eyes come instead of the clock, and never over anything else.
        st.eyes = Some(smooth_compose::ink::Show { n: 1, mirror: false, long: 1, rage: true });
        let eyes = size(&st, None);
        assert!(watches(&st) && eyes == clock);
        for look in [EyeShape::Round, EyeShape::Tall, EyeShape::Dots, EyeShape::Angry] {
            for k in [EyeSize::Normal, EyeSize::Large, EyeSize::Huge] {
                (st.cfg.notch.eye_look, st.cfg.notch.eye_size) = (look, k);
                assert_eq!(size(&st, None), clock);
                let (f, (side, down)) = (face(&st), face(&st).turn);
                let own = if f.pupil.is_none() { f.reach() } else { 0.0 };
                assert!(side >= 2.0 && f.width() / 2.0 + side + own <= clock.0 / 2.0 && f.height() / 2.0 + down <= REST_H / 2.0, "{look:?} {k:?}");
                assert!(face(&st).height() + 5.9 <= REST_H && face(&st).width() + 17.9 <= clock.0, "{look:?} {k:?}");
            }
        }
        st.nook_open = true;
        assert!(!watches(&st));
        st.nook_open = false;
        st.cfg.notch.rest = Rest::Clock;
        assert!(!watches(&st));
        assert_eq!(size(&st, None).0, 128.0);
        // It is large for the word, and as before when that is over.
        st.hello = Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
        assert!(size(&st, None).0 > 196.0 && size(&st, None).1 > eyes.1);
        let usual = size(&st, None);
        st.cfg.notch.hello_size = 1.5;
        assert!(size(&st, None).0 > usual.0 && size(&st, None).1 > usual.1);
        st.hello = Some(std::time::Instant::now());
        assert_eq!(size(&st, None).0, 128.0);
        st.timer = Some(Timer { total: 60, ends: std::time::Instant::now(), paused: None, focus: true });
        assert_eq!(size(&st, None).0, 196.0);
        assert!(Nook::ALL.iter().all(|p| size(&st, Some(*p)) == (W, TOP + H)));
        st.timer = None;
        // As a pill it is as large as before, and nothing of it is above the edge.
        let was = size(&st, None);
        st.cfg.notch.shape = TouchShape::Island;
        let now = size(&st, None);
        assert!(now == (was.0, was.1 - TOP) && upper(&st) > 0.0 && radius(&st, false, now.1) == now.1 / 2.0);
        st.cfg.notch.shape = TouchShape::Notch;
        assert_eq!(upper(&st) + was.1, REST_H);
        st.cfg.notch.date = true;
        assert!(size(&st, None).0 > 128.0);
    }
    #[test]
    fn it_stays_on_the_screen() {
        let mut st = state();
        for (at, w) in [(0.0, 1920.0), (0.5, 1536.0), (1.0, 1366.0), (0.2, 800.0), (0.7, 600.0)] {
            st.cfg.notch.at = at;
            let x = middle(&st, w);
            assert!(w < W + 32.0 && x == w / 2.0 || x - W / 2.0 >= 12.0 && x + W / 2.0 + 12.0 <= w, "{at} {w}: {x}");
        }
    }
    #[test]
    fn litres_are_short() {
        smooth_core::i18n::set_language("en");
        assert_eq!([0, 200, 1200, 1250, 2000].map(litres), ["0 L", "0.2 L", "1.2 L", "1.25 L", "2 L"]);
    }
    #[test]
    fn only_files_are_on_the_shelf() {
        let mut st = state();
        st.stash.push(StashKind::Text("a".into()), 1, None);
        st.stash.push(StashKind::Files(vec!["C:\\b".into()]), 2, None);
        assert_eq!(pages::kept(&st).count(), 1);
        assert_eq!(clock_state(&st).0, "25:00");
    }
}
