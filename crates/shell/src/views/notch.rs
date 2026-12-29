//! The black island at the top edge of the main screen. At rest it tells the time and what plays;
//! pointed at, it opens into pages.
use super::bar::{degrees, load_color, percent, sky_glyph, speed, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::color::{rgb, Color, Palette};
use smooth_compose::ink::{Face, Line, RAGE};
use smooth_core::config::{Config, EyeInk, EyeShape, EyeSize, HelloInk, HelloPace, Notch};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, language_code, month, month_year, tr, weekday, weekday_short};
use smooth_core::lunar::{lunar, year_name};
use smooth_core::stash::{StashItem, StashKind};
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;
use std::rc::Rc;

/// This much of it lies above the edge of the screen, so its upper corners are never seen.
pub const TOP: f32 = 40.0;
/// The hollow corners beside it.
pub const EAR: f32 = 12.0;
pub const REST_H: f32 = 32.0;
const W: f32 = 580.0;
/// While it says hello.
const HELLO_H: f32 = 118.0;
/// The first page has room for more.
pub const WIDE: f32 = 840.0;
const H: f32 = 212.0;
/// Where the scrolled lists and the right half of most pages begin.
const RIGHT: f32 = 206.0;
const RIGHT_W: f32 = 340.0;

pub const BASE: Color = rgb(0x0b0c10);
const SKY: Color = rgb(0x5bb8ff);
const BLUE: Color = rgb(0x3d9bff);
const DEEP: Color = rgb(0x1f6bff);
const ORANGE: Color = rgb(0xff9f0a);
const GREEN: Color = rgb(0x30d158);
const RED: Color = rgb(0xff6961);
const VIOLET: Color = rgb(0xa78bfa);
const PINK: Color = rgb(0xf29ac0);
const TILE: Color = rgb(0x2d527c);
const COLD: Color = rgb(0x62d6b0);
const MILD: Color = rgb(0xb4d03c);
const WARM: Color = rgb(0xffc412);

/// Always dark, whatever the rest of the interface looks like.
pub fn palette(st: &State) -> Palette {
    let accent = if st.pal.dark { st.pal.accent } else { st.accent };
    Palette {
        card: Color::WHITE.alpha(0.13),
        raised: Color::WHITE.alpha(0.24),
        track: Color::WHITE.alpha(0.16),
        well: Color::WHITE.alpha(0.11),
        tint: (BASE, BASE),
        solid: BASE,
        rim: BASE.alpha(0.0),
        ..Palette::new(true, accent, 0.95)
    }
}

pub fn size(st: &State, page: Option<Nook>) -> (f32, f32) {
    match page {
        None if st.greets() => {
            let k = st.cfg.notch.hello_size;
            ((if line_of(&st.cfg.notch.hello_text).is_some() { 296.0 } else { 340.0 } * k).round(), TOP + (HELLO_H * k).round())
        }
        None if music(st) || st.timer.is_some() => (196.0, TOP + REST_H),
        None if watches(st) => {
            let f = face(st);
            ((f.width() + 52.0).max(128.0).round(), TOP + (f.height() + 13.0).max(REST_H).round())
        }
        None => (128.0, TOP + REST_H),
        Some(Nook::Home) => (WIDE, TOP + H),
        Some(_) => (W, TOP + H),
    }
}
/// Where its middle goes on a screen that wide, so that even the widest page fits.
pub fn middle(st: &State, w: f32) -> f32 {
    let half = WIDE / 2.0 + EAR + 4.0;
    if w < half * 2.0 {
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
pub fn face(st: &State) -> Face {
    let n = &st.cfg.notch;
    let k = match n.eye_size {
        EyeSize::Normal => 1.0,
        EyeSize::Large => 1.6,
        EyeSize::Huge => 2.3,
    };
    let (eye, gap, pupil) = match n.eye_look {
        EyeShape::Angry => ((32.0, 32.0), 26.0, Some((20.6, 20.6))),
        EyeShape::Round => ((21.0, 21.0), 7.0, Some((11.0, 11.0))),
        EyeShape::Tall => ((16.0, 22.0), 7.0, Some((9.0, 12.0))),
        EyeShape::Dots => ((9.0, 20.0), 14.0, None),
    };
    let by = |(w, h): (f32, f32)| (w * k, h * k);
    let col = match n.eye_ink {
        EyeInk::White => rgb(0xf0f0f0),
        EyeInk::Red => RAGE,
        EyeInk::Accent => palette(st).accent,
    };
    Face { eye: by(eye), gap: gap * k, pupil: pupil.map(by), angry: n.eye_look == EyeShape::Angry, col, dark: BASE }
}

/// The eyes are there instead of the clock. Whatever happens on Touch comes first.
pub fn watches(st: &State) -> bool {
    st.eyes.is_some() && idle(st)
}
/// Nothing but the time could be seen.
pub fn idle(st: &State) -> bool {
    let n = &st.cfg.notch;
    n.on && n.eyes && !st.nook_open && !st.greets() && !music(st) && st.timer.is_none()
}

fn music(st: &State) -> bool {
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
    }
}
/// The heading in two colours.
fn heading(p: Nook) -> (&'static str, &'static str, Color) {
    let (words, col) = match p {
        Nook::Water => (tr("Water Drink"), SKY),
        Nook::Focus => (tr("Focus Timer"), ORANGE),
        Nook::Shelf => (tr("File Shelf"), VIOLET),
        Nook::Control => (tr("Control Center"), VIOLET),
        p => return (name(p), "", VIOLET),
    };
    let (one, two) = words.split_once(' ').unwrap_or((words, ""));
    (one, two, col)
}

fn set(f: impl Fn(&mut Config) + 'static) -> Act {
    Act::Set(Rc::new(f))
}

pub fn draw(ui: &mut Ui, page: Option<Nook>) {
    let mut a = ui.p.area();
    a.cut_top(TOP);
    let Some(p) = page else { return rest(ui, a) };
    let y = a.y;
    ui.p.glow(rect(0.0, 0.0, a.w, TOP + H), (a.w * 0.4, y - 20.0), (a.w * 0.62, H * 0.95), rgb(0x2d3039));
    header(ui, p, a);
    match p {
        Nook::Home => home(ui, y + 42.0),
        Nook::Music => player(ui, y),
        Nook::Calendar => calendar(ui, y),
        Nook::Water => water(ui, y + 42.0),
        Nook::Tasks => tasks(ui, y),
        Nook::Focus => focus(ui, y),
        Nook::Shelf | Nook::Clips => stash(ui, y, p),
        Nook::System => system(ui, y),
        Nook::Control => control(ui, y + 42.0),
        Nook::Weather => weather(ui, y + 42.0),
    }
    // Above whatever a page has there.
    for (x, gl, l, by) in [(18.0, g::LEFT, tr("Back"), -1), (a.w - 18.0, g::RIGHT, tr("Next"), 1)] {
        let r = rect(x - 11.0, y + 90.0, 22.0, 22.0);
        ui.p.circle(r.cx(), r.cy(), 11.0, ui.c.card);
        ui.p.icon(gl, r, 9.0, ui.c.text);
        ui.spot(r, l, 11.0, Act::NookStep(by));
    }
    let all = ui.st.nooks();
    let n = all.len() as f32;
    let mut x = a.w / 2.0 - (n * 13.0 + 20.0) / 2.0;
    for k in all {
        let w = if k == p { 33.0 } else { 13.0 };
        let r = rect(x, y + H - 20.0, w, 15.0);
        ui.p.fill(r.center(w - 7.0, 6.0), 3.0, if k == p { ui.c.text } else { ui.c.faint });
        ui.spot(r, name(k), 5.0, Act::Nook(k)).role = Role::Radio(k == p);
        x += w;
    }
}

/// Closed: the time, with the song or the timer beside it.
fn rest(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.greets() {
        let n = &st.cfg.notch;
        ui.out.hello = Some(Hello { r: rect(26.0 * n.hello_size, a.y + 12.0 * n.hello_size, a.w - 52.0 * n.hello_size, a.h - 26.0 * n.hello_size), words: n.hello_text.clone(), cols: ink(st, n.hello_ink), time: writing(n.hello_pace) });
        let s = ui.spot(rect(0.0, 0.0, a.w, TOP + a.h), &n.hello_text, 0.0, Act::NookOpen);
        s.glow = None;
        return;
    }
    if let Some(show) = st.eyes.filter(|_| watches(st)) {
        let f = face(st);
        ui.out.eyes = Some(((a.x + a.w / 2.0, f.middle(a.y + a.h / 2.0)), f, show));
        let s = ui.spot(rect(0.0, 0.0, a.w, TOP + a.h), tr("Open"), 0.0, Act::NookOpen);
        s.glow = None;
        s.detail = st.clock(minutes(st.now));
        return;
    }
    let time = match &st.timer {
        Some(t) => countdown(t.left().as_secs_f32().ceil() as i64),
        None => st.clock(minutes(st.now)),
    };
    ui.center(&time, rect(a.x, a.y - 1.0, a.w, a.h), 13.5, 700, if st.timer.is_some() { ORANGE } else { c.text });
    let left = rect(12.0, a.y + 6.0, 20.0, 20.0);
    if music(st) {
        match &st.cover {
            Some(k) => ui.p.image(&k.1, left, 5.0, 1.0),
            None => ui.p.icon(g::MUSIC, left, 14.0, c.text),
        }
        ui.out.wave = Some((rect(a.w - 35.0, a.y + 9.0, 22.0, 14.0), super::bar::music_color(st)));
    } else if st.timer.is_some() {
        ui.p.icon(g::TIMER, left, 14.0, ORANGE);
    }
    let s = ui.spot(rect(0.0, 0.0, a.w, TOP + a.h), tr("Open"), 0.0, Act::NookOpen);
    s.glow = None;
    s.detail = time;
}

fn header(ui: &mut Ui, p: Nook, a: Rect) {
    let (st, c, y) = (ui.st, ui.c, a.y);
    let (hero, wide) = (p == Nook::Music, p == Nook::Home);
    let x = if hero { RIGHT } else if wide { a.w - 336.0 } else { 176.0 };
    // It can be moved by its date.
    let s = ui.spot(rect(x, y + 9.0, 250.0, 28.0), tr("Move"), 9.0, Act::NookMove);
    s.glow = None;
    let mut x = x;
    if let Some(b) = &st.battery {
        let v = b.percent as f32 / 100.0;
        let col = if b.plugged || v > 0.2 { GREEN } else { RED };
        ui.p.ring(x + 9.0, y + 23.0, 7.8, 2.4, v, col, c.track);
        if b.plugged {
            ui.p.icon(g::BOLT, rect(x, y + 14.0, 18.0, 18.0), 8.5, col);
        }
        x += 26.0;
    }
    let d = st.today();
    let short: String = month(d.m).chars().take(3).collect();
    let day = format!("{} {} {short} {}", weekday_short(d.weekday()), d.d, d.y);
    let w = ui.p.measure(&day, 14.0, 700) + 2.0;
    ui.text(&day, rect(x, y + 11.0, w, 24.0), 14.0, 700, c.text);
    ui.text(&st.clock(minutes(st.now)), rect(x + w + 24.0, y + 11.0, 76.0, 24.0), 14.5, 700, c.text);

    let pin = rect(a.w - 86.0, y + 10.0, 26.0, 26.0);
    ui.p.icon(if st.nook_pinned { g::PINNED } else { g::PIN }, pin, 13.0, if st.nook_pinned { GREEN } else { c.dim });
    ui.spot(pin, tr("Keep open"), 13.0, Act::NookPin).role = Role::Toggle(st.nook_pinned);
    let gear = rect(a.w - 60.0, y + 10.0, 26.0, 26.0);
    ui.p.icon(g::SETTINGS, gear, 13.0, c.dim);
    ui.spot(gear, tr("Settings"), 13.0, Act::Open(What::Settings(Page::Notch)));
    if hero {
        return;
    }
    let (one, two, col) = heading(p);
    let w = ui.p.measure(one, 14.0, 700);
    let (mut x, r) = (36.0, |x: f32, w: f32| rect(x, y + 11.0, w, 24.0));
    if wide {
        ui.p.fill(rect(34.0, y + 10.0, w + 50.0, 26.0), 13.0, c.card);
        ui.p.icon(g::HOME, rect(43.0, y + 10.0, 20.0, 26.0), 13.0, ORANGE);
        x = 69.0;
    }
    ui.text(one, r(x, w + 2.0), 14.0, 700, c.text);
    if !two.is_empty() {
        ui.text(two, r(x + w + 5.0, 170.0 - x - w), 14.0, 700, col);
    }
}

/// Text at a point; it may be as wide as `w`.
fn put(ui: &Ui, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, col: Color) {
    ui.text(s, rect(x, y, w, (size * 1.4).ceil()), size, if bold { 700 } else { 400 }, col);
}
fn mid(ui: &Ui, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, col: Color) {
    ui.center(s, rect(x, y, w, (size * 1.4).ceil()), size, if bold { 700 } else { 400 }, col);
}
/// A small button as wide as its words. Returns where the next one goes.
fn pill(ui: &mut Ui, x: f32, y: f32, label: &str, act: Act, bg: Color, fg: Color) -> f32 {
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
fn level(ui: &Ui, r: Rect, v: f32, col: Color) {
    ui.p.fill(r, r.h / 2.0, ui.c.track);
    if v > 0.0 {
        ui.p.fill(rect(r.x, r.y, (r.w * v.min(1.0)).max(r.h), r.h), r.h / 2.0, col);
    }
}
fn link(ui: &mut Ui, x: f32, y: f32, label: &str, act: Act) {
    let w = ui.p.measure(label, 12.0, 700) + 2.0;
    put(ui, label, x, y, w, 12.0, true, SKY);
    ui.spot(rect(x - 5.0, y - 4.0, w + 10.0, 24.0), label, 8.0, act);
}
/// Previous, play and next. `k` scales them.
fn transport(ui: &mut Ui, cx: f32, cy: f32, step: f32, k: f32) {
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
fn cover(ui: &Ui, r: Rect, radius: f32) {
    match &ui.st.cover {
        Some(k) if ui.st.track.is_some() => ui.p.image(&k.1, r, radius, 1.0),
        _ => {
            ui.p.fill(r, radius, ui.c.card);
            ui.p.icon(g::MUSIC, r, r.h * 0.36, ui.c.dim);
        }
    }
}

// ---- The first page ----

fn home(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    for x in [244.0, 446.0, 646.0] {
        ui.p.fill(rect(x, y + 12.0, 1.0, 112.0), 0.0, c.line);
    }
    let work = st.cfg.notch.work;
    if work {
        work_side(ui, y);
    } else {
        day_side(ui, y);
    }
    strip(ui, 260.0, y);
    let x = pill(ui, 34.0, y + 134.0, tr("Daily"), set(|c| c.notch.work = false), if work { c.card } else { TILE }, c.text);
    pill(ui, x + 3.0, y + 134.0, tr("Work"), set(|c| c.notch.work = true), if work { TILE } else { c.card }, c.text);
}

/// Five days around today, and what comes next: an appointment, a to-do, or the lunar date.
fn strip(ui: &mut Ui, x: f32, y: f32) {
    let (st, c, d) = (ui.st, ui.c, ui.st.today());
    let short: String = month(d.m).chars().take(3).collect();
    put(ui, &short, x, y + 26.0, 44.0, 17.0, true, c.text);
    for i in -2..=2i64 {
        let at = x + 44.0 + (i + 2) as f32 * 26.0;
        let day = d.add(i).d.to_string();
        if i == 0 {
            mid(ui, &day, at - 3.0, y + 26.0, 32.0, 16.0, true, BLUE);
            mid(ui, &weekday_short(d.weekday()).to_uppercase(), at - 8.0, y + 11.0, 42.0, 9.5, true, BLUE);
            ui.p.circle(at + 13.0, y + 52.0, 2.0, BLUE);
        } else {
            mid(ui, &day, at, y + 28.0, 26.0, 13.0, false, if i.abs() == 1 { c.text } else { c.faint });
        }
    }
    ui.p.fill(rect(x, y + 65.0, 174.0, 1.0), 0.0, c.line);
    ui.p.circle(x + 4.0, y + 86.0, 2.5, BLUE);
    let next = st.agenda(d).into_iter().find(|e| e.0 >= st.now && e.1 - e.0 < 86400 && minutes(e.0) != 0);
    let todo = st.todos.iter().find(|t| !t.done);
    if let Some((start, _, title, ..)) = next {
        let time = st.clock(minutes(start));
        let w = ui.p.measure(&time, 12.5, 700) + 8.0;
        put(ui, &time, x + 13.0, y + 77.0, w, 12.5, true, BLUE);
        put(ui, &title, x + 13.0 + w, y + 77.0, 161.0 - w, 12.5, true, c.text);
        link(ui, x, y + 101.0, &format!("{} →", tr("Open calendar")), Act::Nook(Nook::Calendar));
    } else if let Some(t) = todo {
        put(ui, &t.text, x + 13.0, y + 77.0, 161.0, 12.5, true, c.text);
        link(ui, x, y + 101.0, &format!("{} →", tr("Open to-dos")), Act::Nook(Nook::Tasks));
    } else {
        let l = lunar(d);
        put(ui, &format!("{} {}/{}", tr("Lunar"), l.d, l.m), x + 13.0, y + 77.0, 161.0, 12.5, true, c.text);
        link(ui, x, y + 101.0, &format!("{} →", tr("Open calendar")), Act::Nook(Nook::Calendar));
    }
}

fn day_side(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let art = rect(38.0, y + 20.0, 92.0, 92.0);
    cover(ui, art, 14.0);
    ui.spot(art, tr("Music"), 14.0, Act::Nook(Nook::Music));
    let t = st.track.as_ref();
    put(ui, t.map_or(tr("No music"), |t| &t.title), 142.0, y + 24.0, 94.0, 13.5, true, c.text);
    put(ui, t.map_or(tr("Nothing playing"), |t| &t.artist), 142.0, y + 44.0, 94.0, 11.5, false, c.dim);
    let v = t.filter(|t| t.duration > 0.0).map_or(0.0, |t| (t.now() / t.duration) as f32);
    level(ui, rect(142.0, y + 68.0, 92.0, 5.0), v, PINK);
    transport(ui, 188.0, y + 97.0, 34.0, 0.82);

    put(ui, tr("Weather"), 462.0, y + 8.0, 170.0, 12.0, false, c.dim);
    match (&st.weather, &st.cfg.weather.town) {
        (Some(w), town) => {
            ui.p.text(sky_glyph(w.sky, w.day), rect(460.0, y + 28.0, 60.0, 50.0), Ui::style(36.0, 400, c.text, Align::Left));
            put(ui, &degrees(st, w.temp), 524.0, y + 31.0, 110.0, 30.0, true, c.text);
            put(ui, sky_name(w.sky), 462.0, y + 82.0, 176.0, 13.0, true, c.text);
            put(ui, town.as_ref().map_or("", |t| &t.name), 462.0, y + 101.0, 176.0, 11.5, false, c.dim);
            ui.spot(rect(456.0, y + 26.0, 182.0, 98.0), tr("Weather"), 12.0, Act::Nook(Nook::Weather));
        }
        (None, Some(_)) => put(ui, tr("Loading…"), 462.0, y + 40.0, 170.0, 13.0, true, c.text),
        (None, None) => link(ui, 462.0, y + 40.0, &format!("{} →", tr("Choose a town")), Act::Nook(Nook::Weather)),
    }

    let (sum, goal) = (st.water.total(st.today()), st.cfg.notch.water_goal);
    put(ui, tr("Water"), 662.0, y + 8.0, 140.0, 12.0, false, c.dim);
    let v = sum as f32 / goal as f32;
    ui.p.ring(695.0, y + 67.0, 30.0, 6.0, v, SKY, c.track);
    mid(ui, &format!("{}%", (v * 100.0) as u32), 662.0, y + 57.0, 66.0, 14.0, true, c.text);
    put(ui, &format!("{sum} ml"), 738.0, y + 36.0, 70.0, 13.0, true, c.text);
    put(ui, &tr("of {}").replace("{}", &format!("{goal} ml")), 738.0, y + 55.0, 70.0, 11.5, false, c.dim);
    let ml = st.cfg.notch.glass;
    pill(ui, 736.0, y + 82.0, &format!("+{ml} ml"), Act::Drink(ml), rgb(0x243f5c), SKY);
}

fn work_side(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let (left, v, state, label) = clock_state(st);
    ui.p.ring(82.0, y + 66.0, 40.0, 7.0, v, ORANGE, c.track);
    mid(ui, &left, 38.0, y + 52.0, 88.0, 19.0, true, c.text);
    put(ui, tr("Focus"), 142.0, y + 28.0, 94.0, 13.5, true, c.text);
    put(ui, state, 142.0, y + 47.0, 94.0, 11.5, false, c.dim);
    pill(ui, 142.0, y + 76.0, label, if st.timer.is_some() { Act::TimerPause } else { Act::Focus }, ORANGE, Color::BLACK);

    let open: Vec<_> = st.todos.iter().enumerate().filter(|t| !t.1.done).collect();
    let head = if open.is_empty() { tr("To do").to_string() } else { format!("{} · {}", tr("To do"), open.len()) };
    put(ui, &head, 462.0, y + 8.0, 170.0, 12.0, false, c.dim);
    for (n, (i, t)) in open.iter().take(3).enumerate() {
        let r = rect(456.0, y + 30.0 + n as f32 * 26.0, 184.0, 26.0);
        ui.spot(r, &t.text, 8.0, Act::TodoDone(*i)).role = Role::Toggle(false);
        ui.p.ring(r.x + 13.0, r.cy(), 6.0, 1.4, 1.0, c.dim, c.dim);
        ui.text(&t.text, rect(r.x + 27.0, r.y, r.w - 31.0, r.h), 12.5, 400, c.text);
    }
    if open.len() < 3 {
        let l = if open.is_empty() { tr("Add a to-do") } else { tr("Open to-dos") };
        link(ui, 462.0, y + 35.0 + open.len() as f32 * 26.0, &format!("{l} →"), Act::Nook(Nook::Tasks));
    }

    put(ui, tr("System"), 662.0, y + 8.0, 140.0, 12.0, false, c.dim);
    let s = &st.stats;
    let mem = s.mem_used as f32 / s.mem_total.max(1) as f32;
    let bat = st.battery.as_ref().map(|b| b.percent as f32 / 100.0);
    for (n, (l, v, col)) in [(tr("Processor"), Some(s.cpu), GREEN), (tr("Memory"), Some(mem), VIOLET), (tr("Battery"), bat, SKY)].into_iter().enumerate() {
        let y = y + 32.0 + n as f32 * 31.0;
        put(ui, l, 662.0, y, 90.0, 11.5, true, c.text);
        ui.right(&v.map_or("–".into(), percent), rect(740.0, y, 62.0, 16.0), 11.5, 400, c.dim);
        level(ui, rect(662.0, y + 19.0, 140.0, 5.0), v.unwrap_or(0.0), col);
    }
}

// ---- Music ----

fn player(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let t = st.track.as_ref();
    ui.out.sprites.push(Sprite {
        key: "disc".into(),
        r: rect(34.0, y + 20.0, 156.0, 156.0),
        draw: Drawn::Disc(st.cover.as_ref().filter(|_| t.is_some()).map(|k| k.1.clone()), music(st)),
        magnify: false,
    });
    let y = y + 40.0;
    put(ui, t.map_or(tr("Your music, right here."), |t| &t.title), RIGHT, y + 1.0, RIGHT_W, 20.0, true, c.text);
    put(ui, t.map_or(tr("Play a song on Spotify or in a browser"), |t| &t.artist), RIGHT, y + 31.0, RIGHT_W, 14.0, false, c.dim);
    let (now, long) = t.map_or((0.0, 0.0), |t| (t.now(), t.duration));
    put(ui, &countdown(now as i64), RIGHT, y + 62.0, 44.0, 12.0, true, c.text);
    ui.right(&format!("-{}", countdown((long - now).max(0.0) as i64)), rect(RIGHT + RIGHT_W - 50.0, y + 62.0, 50.0, 17.0), 12.0, 700, c.text);
    let bar = rect(RIGHT + 46.0, y + 60.0, RIGHT_W - 100.0, 20.0);
    let v = if long > 0.0 { (now / long).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let x = bar.x + bar.w * v;
    ui.p.fill(rect(x, bar.cy() - 2.0, bar.right() - x, 4.0), 2.0, c.track);
    if music(st) {
        ui.out.flow = Some(Flow { r: bar, shown: x - bar.x, kind: FlowKind::Line(c.text) });
    } else {
        ui.p.fill(rect(bar.x, bar.cy() - 2.0, (x - bar.x).max(4.0), 4.0), 2.0, c.text);
    }
    ui.p.circle(x, bar.cy(), 6.0, c.text);
    if t.is_some_and(|t| t.can_seek && t.duration > 0.0) {
        let s = ui.spot(bar, tr("Position"), 0.0, Act::Slide(Slide::Seek));
        (s.role, s.glow, s.value) = (Role::Slider, None, v);
    }
    transport(ui, RIGHT + RIGHT_W / 2.0, y + 111.0, 57.0, 1.0);
    let mute = rect(RIGHT + RIGHT_W - 26.0, y + 98.0, 26.0, 26.0);
    ui.p.icon(volume_glyph(st), mute, 16.0, if st.sound.muted { RED } else { c.text });
    ui.spot(mute, tr("Mute"), 13.0, Act::Mute).role = Role::Toggle(st.sound.muted);
    if t.is_some_and(|t| t.sources > 1) {
        let r = rect(RIGHT - 4.0, y + 98.0, 26.0, 26.0);
        ui.p.icon(g::CAST, r, 15.0, c.dim);
        ui.spot(r, tr("Another player"), 13.0, Act::Media(Cmd::Other));
    }
}

// ---- Calendar ----

fn calendar(ui: &mut Ui, y: f32) {
    let (st, c, day) = (ui.st, ui.c, ui.st.day);
    let l = lunar(day);
    let card = rect(38.0, y + 48.0, 136.0, 132.0);
    ui.p.fill(card, 22.0, c.card);
    mid(ui, &capital(weekday(day.weekday())), card.x, y + 58.0, card.w, 12.5, true, RED);
    mid(ui, &day.d.to_string(), card.x, y + 72.0, card.w, 48.0, true, c.text);
    mid(ui, &format!("{} {}/{}{}", tr("Lunar"), l.d, l.m, if l.leap { format!(" {}", tr("leap")) } else { String::new() }), card.x, y + 141.0, card.w, 11.0, false, c.dim);
    mid(ui, &year_name(l.y, language_code()), card.x, y + 156.0, card.w, 11.0, false, c.dim);

    let y = y + 40.0;
    put(ui, &month_year(day), RIGHT, y + 1.0, 200.0, 13.5, true, c.text);
    for (x, gl, l, to) in [(280.0, g::LEFT, tr("Earlier"), day.add_months(-1)), (302.0, g::CALENDAR, tr("Today"), st.today()), (324.0, g::RIGHT, tr("Later"), day.add_months(1))] {
        let r = rect(RIGHT + x - 8.0, y, 22.0, 22.0);
        ui.p.icon(gl, r, 10.0, c.dim);
        ui.spot(r, l, 11.0, Act::Day(to));
    }
    let monday = st.cfg.general.week_starts_monday;
    let first = Date::new(day.y, day.m, 1);
    let start = first.week_start(monday);
    let cell = RIGHT_W / 7.0;
    for i in 0..7 {
        let d = start.add(i);
        mid(ui, weekday_short(d.weekday()).trim_end_matches('.'), RIGHT + i as f32 * cell, y + 23.0, cell, 10.0, false, if d.weekday() == 6 { RED } else { c.dim });
    }
    let lead = first.days() - start.days();
    let rows = (lead + first.month_len() as i64 + 6) / 7;
    let h = 104.0 / rows as f32;
    for i in 0..first.month_len() as i64 {
        let d = first.add(i);
        let at = lead + i;
        let r = rect(RIGHT + (at % 7) as f32 * cell + 2.0, y + 39.0 + (at / 7) as f32 * h, cell - 4.0, h - 1.5);
        let (today, on) = (d == st.today(), d == day);
        if today || on {
            ui.p.fill(r, 7.0, if today { c.text } else { c.raised });
        }
        let u = lunar(d);
        let small = if u.d == 1 { format!("{}/{}", u.d, u.m) } else { u.d.to_string() };
        let (big, w) = (d.d.to_string(), ui.p.measure(&d.d.to_string(), 11.5, 700));
        let x = r.cx() - (w + 3.0 + ui.p.measure(&small, 8.0, 400)) / 2.0;
        ui.text(&big, rect(x, r.y, w + 2.0, r.h), 11.5, if today || on { 700 } else { 400 }, if today { Color::BLACK } else if d.weekday() == 6 { RED } else { c.text });
        let faint = if today { Color::BLACK.alpha(0.6) } else if matches!(u.d, 1 | 15) { ORANGE } else { c.faint };
        ui.text(&small, rect(x + w + 3.0, r.y + 2.0, 24.0, r.h), 8.0, 400, faint);
        if !st.agenda(d).is_empty() {
            ui.p.circle(r.right() - 3.5, r.y + 3.5, 1.7, if today { DEEP } else { SKY });
        }
        ui.spot(r, &smooth_core::i18n::long_date(d), 7.0, Act::Day(d)).role = Role::Radio(on);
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
    let (cx, cy) = (111.0, y + 75.0);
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

// ---- To do, focus, files, clipboard ----

/// The ring on the left with something large in it.
fn dial(ui: &Ui, y: f32, v: f32, big: &str, small: &str, col: Color) {
    ui.p.ring(106.0, y + 114.0, 61.0, 8.0, v, col, ui.c.track);
    mid(ui, big, 50.0, y + 92.0, 112.0, 27.0, true, ui.c.text);
    mid(ui, small, 56.0, y + 128.0, 100.0, 11.5, false, ui.c.dim);
}

fn tasks(ui: &mut Ui, y: f32) {
    let st = ui.st;
    let (all, left) = (st.todos.len(), st.todos.iter().filter(|t| !t.done).count());
    let done = if all == 0 { 0.0 } else { 1.0 - left as f32 / all as f32 };
    dial(ui, y, done, &left.to_string(), if all > 0 && left == 0 { tr("All done") } else { tr("left") }, BLUE);
    ui.field(rect(RIGHT, y + 43.0, RIGHT_W, 29.0), Field::Todo, tr("Add a to-do"), None, 12.5);
    let list = rect(RIGHT, y + 77.0, RIGHT_W, 108.0);
    if all == 0 {
        put(ui, tr("Write down what you must not forget"), RIGHT + 4.0, y + 84.0, RIGHT_W, 12.5, false, ui.c.dim);
    } else {
        ui.out.body = Some((list, (all as f32 * 27.0).max(1.0)));
    }
}

/// Time left, how much of it, a word for the state, and what the button does.
fn clock_state(st: &State) -> (String, f32, &'static str, &'static str) {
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

/// Files and pictures are on the shelf, words on the clipboard. Both are the stash.
fn kept(st: &State, p: Nook) -> impl Iterator<Item = &StashItem> {
    st.stash.items.iter().filter(move |i| matches!(i.kind, StashKind::Files(_) | StashKind::Image(_)) == (p == Nook::Shelf))
}
fn stash(ui: &mut Ui, y: f32, p: Nook) {
    let (st, c) = (ui.st, ui.c);
    let n = kept(st, p).count();
    let card = rect(38.0, y + 48.0, 136.0, 132.0);
    let shelf = p == Nook::Shelf;
    ui.p.fill(card, 22.0, c.card);
    ui.p.icon(if shelf { g::DOWNLOAD } else { g::PASTE }, rect(card.x, card.y + 26.0, card.w, 44.0), 32.0, if shelf { VIOLET } else { GREEN });
    mid(ui, &if n == 0 && shelf { tr("Drop files here").to_string() } else { n.to_string() }, card.x, card.y + 84.0, card.w, 12.0, false, c.dim);
    put(ui, if shelf { tr("Files and pictures") } else { tr("What you copied") }, RIGHT, y + 44.0, 220.0, 14.5, true, c.text);
    if n == 0 {
        let hint = if !shelf && !st.cfg.feeds.clipboard { tr("Needs “Remember what I copy”, under Privacy") } else if shelf { tr("Drag files here, and out again where you need them") } else { tr("What you copy waits here for you") };
        ui.para(hint, rect(RIGHT, y + 76.0, RIGHT_W - 20.0, 60.0), 12.5, c.dim);
        return;
    }
    let all = tr("Show everything");
    let w = ui.p.measure(all, 12.0, 700) + 24.0;
    pill(ui, RIGHT + RIGHT_W - w, y + 42.0, all, Act::Open(What::Clips), c.card, c.text);
    ui.out.body = Some((rect(RIGHT, y + 75.0, RIGHT_W, 110.0), n as f32 * 34.0));
}

pub fn body(ui: &mut Ui, p: Nook) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if p == Nook::Tasks {
        // What is done sinks to the end, but keeps its number.
        let mut all: Vec<_> = st.todos.iter().enumerate().collect();
        all.sort_by_key(|t| t.1.done);
        for (i, t) in all {
            let mut r = a.cut_top(27.0);
            ui.spot(r.inset(0.0, 0.5), &t.text, 8.0, Act::TodoDone(i)).role = Role::Toggle(t.done);
            let b = r.cut_left(26.0).center(14.0, 14.0);
            if t.done {
                ui.p.circle(b.cx(), b.cy(), 7.0, BLUE);
                ui.p.icon(g::CHECK, b, 9.0, c.text);
            } else {
                ui.p.ring(b.cx(), b.cy(), 6.3, 1.4, 1.0, c.dim, c.dim);
            }
            let x = r.cut_right(26.0).center(22.0, 22.0);
            ui.p.icon(g::CLOSE, x, 9.0, c.faint);
            ui.spot(x, tr("Delete"), 11.0, Act::TodoDelete(i));
            ui.text(&t.text, r, 12.5, 400, if t.done { c.faint } else { c.text });
        }
        return;
    }
    for i in kept(st, p) {
        let r = a.cut_top(34.0);
        let mut r = rect(r.x, r.y, r.w, 30.0);
        if ui.p.sees(r) {
            ui.p.fill(r, 9.0, c.card);
        }
        let title = super::clips::title(i);
        let s = ui.spot(r, &format!("{}: {title}", tr("Copy")), 9.0, Act::StashCopy(i.id));
        s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
        s.take = Some(i.id);
        r.cut_left(5.0);
        super::clips::tile(ui, i, r.cut_left(22.0).center(22.0, 22.0), 6.0);
        r.cut_left(9.0);
        let x = r.cut_right(26.0).center(22.0, 22.0);
        ui.p.icon(g::CLOSE, x, 9.0, c.faint);
        ui.spot(x, tr("Delete"), 11.0, Act::StashDelete(i.id));
        ui.text(&title, r, 12.0, 400, c.text);
    }
}

// ---- System ----

fn system(ui: &mut Ui, y: f32) {
    let (st, c, s) = (ui.st, ui.c, &ui.st.stats);
    dial(ui, y, s.cpu, &percent(s.cpu), tr("Processor"), if s.cpu > 0.8 { load_color(&c, s.cpu) } else { GREEN });
    let mem = s.mem_used as f32 / s.mem_total.max(1) as f32;
    let disk = s.disks.first();
    let bat = st.battery.as_ref();
    let rows = [
        (tr("Memory").to_string(), format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)), mem, VIOLET),
        (
            disk.map_or(tr("Disks").into(), |d| format!("{} {}:", tr("Disk"), d.letter)),
            disk.map_or("–".into(), |d| tr("{} free").replace("{}", &bytes(d.free))),
            disk.map_or(0.0, |d| 1.0 - d.free as f32 / d.total.max(1) as f32),
            BLUE,
        ),
        (
            tr("Battery").into(),
            bat.map_or("–".into(), |b| if b.plugged { format!("{} · {}", percent(b.percent as f32 / 100.0), tr("plugged in")) } else { percent(b.percent as f32 / 100.0) }),
            bat.map_or(0.0, |b| b.percent as f32 / 100.0),
            GREEN,
        ),
    ];
    for (n, (l, right, v, col)) in rows.into_iter().enumerate() {
        let y = y + 44.0 + n as f32 * 34.0;
        put(ui, &l, RIGHT, y, 130.0, 12.0, false, c.dim);
        ui.right(&right, rect(RIGHT + 130.0, y, RIGHT_W - 130.0, 17.0), 12.0, 700, c.text);
        level(ui, rect(RIGHT, y + 21.0, RIGHT_W, 6.0), v, col);
    }
    put(ui, &format!("{}   ↓ {}   ↑ {}", tr("Network"), speed(s.down), speed(s.up)), RIGHT, y + 152.0, RIGHT_W, 12.0, false, c.text);
}

// ---- Control Center ----

/// A slider that stands. Its lower end is a button of its own.
fn upright(ui: &mut Ui, r: Rect, v: Option<f32>, gl: char, label: &str, slide: Slide) {
    let c = ui.c;
    let v = v.map(|v| v.clamp(0.0, 1.0));
    ui.p.fill(r, 18.0, c.raised);
    if let Some(v) = v.filter(|v| *v > 0.0) {
        ui.p.clip(rect(r.x, r.bottom() - r.h * v, r.w, r.h * v));
        ui.p.fill(r, 18.0, Color::WHITE);
        ui.p.unclip();
    }
    let dark = v.is_some_and(|v| r.h * v > 26.0);
    ui.p.icon(gl, rect(r.x, r.bottom() - 38.0, r.w, 34.0), 19.0, if dark { rgb(0x55555c) } else { c.text });
    let Some(v) = v else { return };
    let s = ui.spot(r, label, 0.0, Act::Slide(slide));
    (s.role, s.glow, s.value) = (Role::Slider, None, v);
}
fn tile(ui: &mut Ui, r: Rect, gl: char, name: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let yes = on == Some(true);
    ui.p.fill(r, 18.0, if yes { TILE } else { c.card });
    ui.p.circle(r.x + 24.0, r.cy(), 16.0, if yes { BLUE } else { c.raised });
    ui.p.icon(gl, rect(r.x + 8.0, r.cy() - 16.0, 32.0, 32.0), 15.0, c.text);
    put(ui, name, r.x + 47.0, r.cy() - 17.0, r.w - 50.0, 12.5, true, c.text);
    let state = match on {
        Some(true) => tr("On"),
        Some(false) => tr("Off"),
        None => "–",
    };
    put(ui, state, r.x + 47.0, r.cy() + 1.0, r.w - 50.0, 11.0, true, if yes { c.text } else { c.dim });
    if let Some(on) = on {
        ui.spot(r, name, 18.0, act).role = Role::Toggle(on);
    }
}

fn control(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let light = st.screens.iter().find(|s| s.monitor == ui.ctx.monitor).or(st.screens.first());
    let bright = light.map_or(Slide::Brightness(0), |s| Slide::Brightness(s.monitor));
    upright(ui, rect(38.0, y + 3.0, 54.0, 138.0), light.map(|s| s.level), g::SUN, tr("Brightness"), bright);
    let vol = rect(99.0, y + 3.0, 54.0, 138.0);
    let v = if st.sound.muted { 0.0 } else { st.sound.volume };
    upright(ui, vol, Some(v), volume_glyph(st), tr("Volume"), Slide::Volume);
    ui.spot(rect(vol.x, vol.bottom() - 36.0, vol.w, 36.0), tr("Mute"), 18.0, Act::Mute).role = Role::Toggle(st.sound.muted);

    let n = &st.net;
    let air = (n.wifi.is_some() || n.bluetooth.is_some()).then(|| n.wifi != Some(true) && n.bluetooth != Some(true));
    let quiet = st.cfg.alerts.do_not_disturb;
    tile(ui, rect(164.0, y + 3.0, 114.0, 65.0), g::PLANE, tr("Airplane"), air, Act::Airplane(air != Some(true)));
    tile(ui, rect(285.0, y + 3.0, 128.0, 65.0), g::WIFI[4], "Wi-Fi", n.wifi, Act::Wifi(n.wifi != Some(true)));
    tile(ui, rect(420.0, y + 3.0, 126.0, 65.0), g::BLUETOOTH, "Bluetooth", n.bluetooth, Act::Bluetooth(n.bluetooth != Some(true)));
    tile(ui, rect(164.0, y + 76.0, 114.0, 65.0), g::MOON, tr("Quiet"), Some(quiet), set(|c| c.alerts.do_not_disturb ^= true));

    let y = y + 76.0;
    if st.nook_power {
        // Nothing is switched off by a single click.
        for (i, (gl, l, act)) in [
            (g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            (g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            (g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
            (g::CLOSE, tr("Cancel"), Act::NookPower(false)),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(285.0 + i as f32 * 66.0, y, 63.0, 65.0);
            ui.p.fill(r, 16.0, c.card);
            ui.p.icon(gl, rect(r.x, r.y + 10.0, r.w, 24.0), 16.0, if i == 2 { RED } else { c.text });
            mid(ui, l, r.x + 2.0, r.y + 39.0, r.w - 4.0, 10.5, false, c.text);
            ui.spot(r, l, 16.0, act);
        }
        return;
    }
    let r = rect(285.0, y, 128.0, 65.0);
    ui.p.fill(r, 18.0, c.card);
    cover(ui, rect(r.x + 8.0, r.cy() - 17.0, 34.0, 34.0), 8.0);
    let t = st.track.as_ref();
    put(ui, t.map_or(tr("No music"), |t| &t.title), r.x + 49.0, r.cy() - 17.0, 50.0, 12.0, true, c.text);
    put(ui, t.map_or("", |t| &t.artist), r.x + 49.0, r.cy() + 1.0, 50.0, 10.5, false, c.dim);
    let play = rect(r.right() - 30.0, r.cy() - 14.0, 28.0, 28.0);
    ui.p.icon(if music(st) { g::PAUSE } else { g::PLAY }, play, 15.0, if t.is_some() { c.text } else { c.faint });
    ui.spot(r, if music(st) { tr("Pause") } else { tr("Play") }, 18.0, if t.is_some() { Act::Media(Cmd::Toggle) } else { Act::None });
    for (i, (gl, l, act)) in [
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::CROP, tr("Screenshot"), Act::Url("ms-screenclip:".into())),
        (g::POWER, tr("Power"), Act::NookPower(true)),
    ]
    .into_iter()
    .enumerate()
    {
        let r = rect(420.0 + i as f32 * 43.5, y, 39.0, 65.0);
        ui.p.fill(r, 18.0, c.card);
        ui.p.icon(gl, r, 16.0, c.text);
        ui.spot(r, l, 18.0, act);
    }
}

// ---- Weather ----

fn sky_name(s: Sky) -> &'static str {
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
    let (cx, cy, q) = (120.0, y + 62.0, 57.0);
    /// The gauge is open at the bottom.
    const FROM: f32 = 222.0 / 360.0;
    const LONG: f32 = 276.0 / 360.0;
    let share = |t: f32, a: f32, b: f32| if b - a < 0.1 { 0.5 } else { ((t - a) / (b - a)).clamp(0.0, 1.0) };
    ui.p.fill(rect(216.0, y + 6.0, 1.0, 134.0), 0.0, c.line);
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
    let place = rect(34.0, y + 125.0, 174.0, 24.0);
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
    use smooth_core::store::Todo;

    fn state() -> State {
        State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None })
    }
    #[test]
    fn it_grows_with_what_it_has_to_tell() {
        let mut st = state();
        assert_eq!(size(&st, None).0, 128.0);
        // The eyes come instead of the clock, and never over anything else.
        st.eyes = Some(smooth_compose::ink::Show { n: 1, mirror: false, long: 1, rage: true });
        let eyes = size(&st, None);
        assert!(watches(&st) && eyes.0 > 150.0 && eyes.1 >= TOP + REST_H);
        for look in [EyeShape::Round, EyeShape::Tall, EyeShape::Dots, EyeShape::Angry] {
            for k in [EyeSize::Normal, EyeSize::Large, EyeSize::Huge] {
                (st.cfg.notch.eye_look, st.cfg.notch.eye_size) = (look, k);
                assert!(face(&st).height() + 8.0 <= size(&st, None).1 - TOP && face(&st).width() + 20.0 <= size(&st, None).0);
            }
        }
        st.nook_open = true;
        assert!(!watches(&st));
        st.nook_open = false;
        st.cfg.notch.eyes = false;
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
        assert!(size(&st, Some(Nook::Home)).0 > size(&st, Some(Nook::Music)).0);
    }
    #[test]
    fn it_stays_on_the_screen() {
        let mut st = state();
        for (at, w) in [(0.0, 1920.0), (0.5, 1536.0), (1.0, 1366.0), (0.2, 800.0)] {
            st.cfg.notch.at = at;
            let x = middle(&st, w);
            assert!(w < WIDE + 32.0 && x == w / 2.0 || x - WIDE / 2.0 >= EAR && x + WIDE / 2.0 + EAR <= w, "{at} {w}: {x}");
        }
    }
    #[test]
    fn litres_are_short() {
        smooth_core::i18n::set_language("en");
        assert_eq!([0, 200, 1200, 1250, 2000].map(litres), ["0 L", "0.2 L", "1.2 L", "1.25 L", "2 L"]);
    }
    #[test]
    fn files_and_words_are_apart() {
        let mut st = state();
        st.stash.push(StashKind::Text("a".into()), 1, None);
        st.stash.push(StashKind::Files(vec!["C:\\b".into()]), 2, None);
        assert_eq!((kept(&st, Nook::Shelf).count(), kept(&st, Nook::Clips).count()), (1, 1));
        st.todos = vec![Todo { text: "x".into(), done: false, day: st.today() }];
        assert_eq!(clock_state(&st).0, "25:00");
    }
}
