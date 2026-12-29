//! The pages of Touch. Their arrangement follows PixelPerch by Rover1218 (MIT): a row of tabs above cards
//! on glass. `y` is where a page begins, below the tabs.
use super::bar::{degrees, music_color, percent, sky_glyph, speed, volume_glyph};
use super::home::ago;
use super::notch::*;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::{Align, TextStyle};
use smooth_core::color::{rgb, Color};
use smooth_core::date::{countdown, minutes, span, Date};
use smooth_core::i18n::{capital, language_code, month, month_year, tr, weekday, weekday_short};
use smooth_core::lunar::{lunar, year_name};
use smooth_core::stash::{Sort, StashItem, StashKind};
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;

/// Where a page is, and how much of it there is.
pub const L: f32 = 20.0;
pub const CW: f32 = 540.0;
pub const CH: f32 = 208.0;

/// What a page writes with: a line of notes, and how high it is.
const PAD_SIZE: f32 = 13.0;
const PAD_LINE: f32 = 20.0;
const PAD_AREA: (f32, f32) = (352.0, 160.0);

/// Where the assistants live.
const ASSISTANTS: [(&str, &str, u32, u32); 14] = [
    ("ChatGPT", "https://chatgpt.com/", 0x19c39a, 0x0b7a5f),
    ("Claude", "https://claude.ai/new", 0xe08a63, 0xb7532f),
    ("Gemini", "https://gemini.google.com/app", 0x5b9bff, 0x8a5cf0),
    ("Perplexity", "https://www.perplexity.ai/", 0x35b6c0, 0x14606b),
    ("Copilot", "https://copilot.microsoft.com/", 0x3fb1f5, 0xc458d6),
    ("Grok", "https://grok.com/", 0x5d626b, 0x1d1f24),
    ("DeepSeek", "https://chat.deepseek.com/", 0x6b86ff, 0x3450d8),
    ("Meta AI", "https://www.meta.ai/", 0x4a8dff, 0x8a4df5),
    ("Mistral", "https://chat.mistral.ai/", 0xffb02e, 0xf0501e),
    ("Qwen", "https://chat.qwen.ai/", 0x7a78ff, 0x4a35d0),
    ("Kimi", "https://www.kimi.com/", 0x55606e, 0x1c222b),
    ("NotebookLM", "https://notebooklm.google.com/", 0x7d8794, 0x3b434e),
    ("Poe", "https://poe.com/", 0x9a72ff, 0x5b35c8),
    ("HuggingChat", "https://huggingface.co/chat/", 0xffd447, 0xf09a18),
];

pub fn card(ui: &Ui, r: Rect) {
    ui.p.fill(r, 16.0, ui.c.card);
}
/// A thin line with a knob.
fn thin(ui: &mut Ui, r: Rect, v: f32, label: &str, slide: Slide, col: Color) {
    let v = v.clamp(0.0, 1.0);
    let (x, y) = (r.x + r.w * v, r.cy());
    ui.p.fill(rect(r.x, y - 2.0, r.w, 4.0), 2.0, ui.c.track);
    ui.p.fill(rect(r.x, y - 2.0, (x - r.x).max(4.0), 4.0), 2.0, col);
    ui.p.circle(x, y, 7.0, ui.c.text);
    let s = ui.spot(r, label, 0.0, Act::Slide(slide));
    (s.role, s.glow, s.value) = (Role::Slider, None, v);
}
/// A small button with a picture and nothing behind it.
fn bare(ui: &mut Ui, x: f32, y: f32, gl: char, size: f32, label: &str, act: Act, col: Color) {
    let r = rect(x - 12.0, y - 12.0, 24.0, 24.0);
    ui.p.icon(gl, r, size, col);
    ui.spot(r, label, 12.0, act);
}
/// Buttons in a row of which one is on.
fn chips(ui: &mut Ui, mut x: f32, y: f32, items: &[(&str, bool, Act)]) -> f32 {
    for (l, on, act) in items {
        let r = rect(x, y, ui.p.measure(l, 12.0, 600).ceil() + 22.0, 28.0);
        if *on {
            ui.p.fill(r, 14.0, ui.c.raised);
        }
        ui.center(l, r, 12.0, 600, if *on { ui.c.text } else { ui.c.dim });
        ui.spot(r, l, 14.0, act.clone()).role = Role::Radio(*on);
        x = r.right() + 2.0;
    }
    x
}

// ---- Home ----

pub fn home(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let work = st.cfg.notch.work;
    let (a, b) = (rect(L, y, 262.0, 100.0), rect(290.0, y, 270.0, 100.0));
    card(ui, a);
    card(ui, b);
    if work {
        let (left, v, state, label) = clock_state(st);
        ui.p.ring(a.x + 50.0, a.cy(), 35.0, 6.0, v, ORANGE, c.track);
        mid(ui, &left, a.x + 8.0, a.cy() - 13.0, 84.0, 17.0, true, c.text);
        put(ui, tr("Focus"), a.x + 102.0, a.y + 13.0, 150.0, 14.0, true, c.text);
        put(ui, state, a.x + 102.0, a.y + 34.0, 150.0, 12.0, false, c.dim);
        pill(ui, a.x + 102.0, a.y + 61.0, label, if st.timer.is_some() { Act::TimerPause } else { Act::Focus }, ORANGE, Color::BLACK);
    } else {
        let (t, col) = (st.track.as_ref(), music_color(st));
        let art = rect(a.x + 10.0, a.y + 10.0, 80.0, 80.0);
        cover(ui, art, 12.0);
        ui.spot(art, tr("Music"), 12.0, Act::Nook(Nook::Music));
        put(ui, t.map_or(tr("No music"), |t| &t.title), a.x + 102.0, a.y + 11.0, 150.0, 14.0, true, c.text);
        put(ui, t.map_or(tr("Nothing playing"), |t| &t.artist), a.x + 102.0, a.y + 31.0, 150.0, 12.0, false, if t.is_some() { col } else { c.dim });
        let v = t.filter(|t| t.duration > 0.0).map_or(0.0, |t| (t.now() / t.duration) as f32);
        level(ui, rect(a.x + 102.0, a.y + 54.0, 148.0, 4.0), v, col);
        transport(ui, a.x + 176.0, a.y + 78.0, 42.0, 0.82);
    }

    // It can be moved by its date.
    let d = st.today();
    let s = ui.spot(rect(b.x + 4.0, b.y + 4.0, 200.0, 58.0), tr("Move"), 12.0, Act::NookMove);
    s.glow = None;
    let big = d.d.to_string();
    let w = ui.p.measure(&big, 42.0, 600) + 12.0;
    ui.text(&big, rect(b.x + 14.0, b.y + 6.0, w, 54.0), 42.0, 600, c.text);
    put(ui, &capital(weekday(d.weekday())), b.x + 14.0 + w, b.y + 11.0, 130.0, 13.0, true, c.accent);
    let short: String = month(d.m).chars().take(3).collect();
    let l = lunar(d);
    put(ui, &format!("{short} {}  ·  {} {}/{}", d.y, tr("Lunar"), l.d, l.m), b.x + 14.0 + w, b.y + 29.0, 190.0 - w + 56.0, 11.0, false, c.dim);
    put(ui, &st.clock(minutes(st.now)), b.x + 14.0 + w, b.y + 43.0, 90.0, 13.0, true, c.text);
    if let Some(q) = &st.battery {
        let v = q.percent as f32 / 100.0;
        let col = if q.plugged || v > 0.2 { GREEN } else { RED };
        ui.p.ring(b.right() - 24.0, b.y + 24.0, 11.0, 2.6, v, col, c.track);
        ui.center(&q.percent.to_string(), rect(b.right() - 40.0, b.y + 14.0, 32.0, 20.0), 8.5, 700, c.text);
    }
    next_up(ui, b.x + 10.0, b.y + 66.0, b.w - 20.0);

    let y = y + 108.0;
    if work {
        let r = rect(L, y, 262.0, 100.0);
        card(ui, r);
        todo_card(ui, r, 3);
        let r = rect(290.0, y, 270.0, 100.0);
        card(ui, r);
        let s = &st.stats;
        let bat = st.battery.as_ref().map(|b| b.percent as f32 / 100.0);
        for (n, (l, v, col)) in [(tr("Processor"), Some(s.cpu), GREEN), (tr("Memory"), Some(s.mem_used as f32 / s.mem_total.max(1) as f32), VIOLET), (tr("Battery"), bat, SKY)].into_iter().enumerate() {
            let y = r.y + 10.0 + n as f32 * 28.0;
            put(ui, l, r.x + 14.0, y, 120.0, 11.5, true, c.text);
            ui.right(&v.map_or("–".into(), percent), rect(r.right() - 74.0, y, 60.0, 16.0), 11.5, 400, c.dim);
            level(ui, rect(r.x + 14.0, y + 18.0, r.w - 28.0, 4.0), v.unwrap_or(0.0), col);
        }
        ui.spot(r, tr("System"), 16.0, Act::Nook(Nook::System));
        return;
    }
    let [a, b, q] = [rect(L, y, 174.0, 100.0), rect(202.0, y, 174.0, 100.0), rect(384.0, y, 176.0, 100.0)];
    for r in [a, b, q] {
        card(ui, r);
    }
    match (&st.weather, &st.cfg.weather.town) {
        (Some(w), town) => {
            ui.p.text(sky_glyph(w.sky, w.day), rect(a.x + 12.0, a.y + 9.0, 50.0, 44.0), Ui::style(32.0, 400, c.text, Align::Left));
            put(ui, &degrees(st, w.temp), a.x + 66.0, a.y + 9.0, 96.0, 28.0, true, c.text);
            put(ui, sky_name(w.sky), a.x + 14.0, a.y + 56.0, 150.0, 12.5, true, c.text);
            put(ui, town.as_ref().map_or("", |t| &t.name), a.x + 14.0, a.y + 74.0, 150.0, 11.0, false, c.dim);
            ui.spot(a, tr("Weather"), 16.0, Act::Nook(Nook::Weather));
        }
        (None, Some(_)) => mid(ui, tr("Loading…"), a.x, a.y + 40.0, a.w, 12.5, true, c.dim),
        (None, None) => {
            ui.p.icon(g::PLACE, rect(a.x, a.y + 22.0, a.w, 26.0), 20.0, c.dim);
            mid(ui, tr("Choose a town"), a.x, a.y + 56.0, a.w, 12.5, true, c.text);
            ui.spot(a, tr("Choose a town"), 16.0, Act::Nook(Nook::Weather));
        }
    }
    let (sum, goal, ml) = (st.water.total(st.today()), st.cfg.notch.water_goal, st.cfg.notch.glass);
    let v = sum as f32 / goal as f32;
    ui.p.ring(b.x + 44.0, b.cy(), 29.0, 6.0, v, SKY, c.track);
    mid(ui, &format!("{}%", (v * 100.0) as u32), b.x + 11.0, b.cy() - 10.0, 66.0, 13.0, true, c.text);
    ui.spot(rect(b.x, b.y, 84.0, b.h), tr("Water"), 16.0, Act::Nook(Nook::Water));
    put(ui, &format!("{sum} ml"), b.x + 88.0, b.y + 14.0, 80.0, 13.0, true, c.text);
    put(ui, &tr("of {}").replace("{}", &format!("{goal} ml")), b.x + 88.0, b.y + 32.0, 80.0, 11.0, false, c.dim);
    pill(ui, b.x + 86.0, b.y + 58.0, &format!("+{ml}"), Act::Drink(ml), rgb(0x2b4f73), SKY);
    todo_card(ui, q, 3);
}
/// The next appointment, or the first to-do, or a way to the calendar.
fn next_up(ui: &mut Ui, x: f32, y: f32, w: f32) {
    let (st, c, d) = (ui.st, ui.c, ui.st.today());
    let r = rect(x, y, w, 26.0);
    ui.p.fill(r, 10.0, c.well);
    ui.p.circle(x + 12.0, r.cy(), 3.0, c.accent);
    let next = st.agenda(d).into_iter().find(|e| e.0 >= st.now && e.1 - e.0 < 86400 && minutes(e.0) != 0);
    if let Some((start, _, title, ..)) = next {
        let time = st.clock(minutes(start));
        let tw = ui.p.measure(&time, 12.0, 700) + 8.0;
        ui.text(&time, rect(x + 22.0, r.y, tw, r.h), 12.0, 700, c.accent);
        ui.text(&title, rect(x + 22.0 + tw, r.y, w - 30.0 - tw, r.h), 12.0, 600, c.text);
        ui.spot(r, &title, 10.0, Act::Nook(Nook::Calendar));
    } else {
        ui.text(tr("Nothing planned"), rect(x + 22.0, r.y, w - 30.0, r.h), 12.0, 400, c.dim);
        ui.spot(r, tr("Open calendar"), 10.0, Act::Nook(Nook::Calendar));
    }
}
fn todo_card(ui: &mut Ui, r: Rect, most: usize) {
    let (st, c) = (ui.st, ui.c);
    let open: Vec<_> = st.todos.iter().enumerate().filter(|t| !t.1.done).collect();
    if open.is_empty() {
        ui.p.icon(g::CHECK, rect(r.x, r.y + 22.0, r.w, 26.0), 18.0, c.dim);
        mid(ui, if st.todos.is_empty() { tr("Add a to-do") } else { tr("All done") }, r.x, r.y + 56.0, r.w, 12.5, true, c.text);
        ui.spot(r, tr("Open to-dos"), 16.0, Act::Nook(Nook::Tasks));
        return;
    }
    let head = rect(r.x + 14.0, r.y + 7.0, r.w - 28.0, 18.0);
    ui.text(tr("To do"), head, 11.5, 600, c.dim);
    ui.right(&open.len().to_string(), head, 11.5, 700, c.accent);
    ui.spot(rect(r.x, r.y, r.w, 27.0), tr("Open to-dos"), 12.0, Act::Nook(Nook::Tasks));
    for (n, (i, t)) in open.into_iter().take(most).enumerate() {
        let q = rect(r.x + 6.0, r.y + 27.0 + n as f32 * 23.0, r.w - 12.0, 22.0);
        ui.spot(q, &t.text, 8.0, Act::TodoDone(i)).role = Role::Toggle(false);
        ui.p.stroke(rect(q.x + 8.0, q.cy() - 6.0, 12.0, 12.0), 3.5, 1.4, c.dim);
        ui.text(&t.text, rect(q.x + 28.0, q.y, q.w - 32.0, q.h), 12.0, 400, c.text);
    }
}

// ---- Music ----

pub fn player(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let (t, col) = (st.track.as_ref(), music_color(st));
    let art = rect(L, y + 2.0, 108.0, 108.0);
    if t.is_some() {
        // The cover shines on what is around it.
        ui.p.glow(rect(0.0, 0.0, 330.0, y + CH), (art.cx(), art.cy()), (170.0, 130.0), col.alpha(0.30));
    }
    cover(ui, art, 18.0);
    let badge = rect(art.right() - 22.0, art.bottom() - 22.0, 28.0, 28.0);
    ui.p.fill(badge.inset(-2.0, -2.0), 11.0, BASE);
    ui.p.fill(badge, 9.0, col);
    if music(st) {
        ui.out.wave = Some((badge.center(16.0, 13.0), BASE));
    } else {
        ui.p.icon(g::MUSIC, badge, 13.0, BASE);
    }
    put(ui, t.map_or(tr("Your music, right here."), |t| &t.title), 148.0, y + 24.0, 226.0, 18.0, true, c.text);
    put(ui, t.map_or(tr("Play a song on Spotify or in a browser"), |t| &t.artist), 148.0, y + 52.0, 226.0, 13.5, true, if t.is_some() { col } else { c.dim });

    let (some, playing, prev, next) = t.map_or((false, false, false, false), |t| (true, t.playing, t.can_prev, t.can_next));
    let on = |b: bool| if b { c.text } else { c.faint };
    for (x, gl, l, yes, cmd) in [(400.0, g::PREV, tr("Previous"), prev, Cmd::Prev), (532.0, g::NEXT, tr("Next"), next, Cmd::Next)] {
        let r = rect(x - 18.0, y + 20.0, 36.0, 36.0);
        ui.p.icon(gl, r, 19.0, on(yes));
        if yes {
            ui.spot(r, l, 18.0, Act::Media(cmd));
        }
    }
    let r = rect(442.0, y + 14.0, 48.0, 48.0);
    ui.p.circle(r.cx(), r.cy(), 24.0, if some { col } else { c.raised });
    ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, r, 21.0, if some { BASE } else { c.dim });
    if some {
        ui.spot(r, if playing { tr("Pause") } else { tr("Play") }, 24.0, Act::Media(Cmd::Toggle));
    }
    bare(ui, 398.0, y + 88.0, volume_glyph(st), 15.0, tr("Mute"), Act::Mute, if st.sound.muted { RED } else { c.text });
    thin(ui, rect(418.0, y + 78.0, 136.0, 20.0), if st.sound.muted { 0.0 } else { st.sound.volume }, tr("Volume"), Slide::Volume, col);

    let (now, long) = t.map_or((0.0, 0.0), |t| (t.now(), t.duration));
    let bar = rect(L + 4.0, y + 126.0, CW - 8.0, 22.0);
    let v = if long > 0.0 { (now / long).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let x = bar.x + bar.w * v;
    ui.p.fill(rect(x, bar.cy() - 2.0, bar.right() - x, 4.0), 2.0, c.track);
    if playing {
        ui.out.flow = Some(Flow { r: bar, shown: x - bar.x, kind: FlowKind::Line(col) });
    } else {
        ui.p.fill(rect(bar.x, bar.cy() - 2.0, (x - bar.x).max(4.0), 4.0), 2.0, col);
    }
    ui.p.fill(rect(x - 2.0, bar.cy() - 9.0, 4.0, 18.0), 2.0, c.text);
    if t.is_some_and(|t| t.can_seek && t.duration > 0.0) {
        let s = ui.spot(bar, tr("Position"), 0.0, Act::Slide(Slide::Seek));
        (s.role, s.glow, s.value) = (Role::Slider, None, v);
    }
    put(ui, &countdown(now as i64), bar.x, y + 151.0, 60.0, 12.0, true, c.dim);
    ui.right(&format!("-{}", countdown((long - now).max(0.0) as i64)), rect(bar.right() - 60.0, y + 151.0, 60.0, 17.0), 12.0, 700, c.dim);
    // Who plays it, and who else could.
    let Some(t) = t else { return };
    let name = st.app_name(&t.app);
    let more = t.sources > 1;
    let w = ui.p.measure(&name, 12.0, 600).min(180.0) + 44.0 + if more { 26.0 } else { 0.0 };
    let r = rect((W - w) / 2.0, y + 172.0, w, 30.0);
    ui.p.fill(r, 15.0, c.card);
    ui.picture(&IconRef::App(t.app.clone()), rect(r.x + 8.0, r.cy() - 9.0, 18.0, 18.0));
    ui.text(&name, rect(r.x + 32.0, r.y, w - 40.0 - if more { 26.0 } else { 0.0 }, r.h), 12.0, 600, c.text);
    if more {
        ui.p.icon(g::RIGHT, rect(r.right() - 28.0, r.y, 22.0, r.h), 9.0, c.dim);
        ui.spot(r, tr("Another player"), 15.0, Act::Media(Cmd::Other));
    }
}

// ---- Search ----

/// How many results there is room for.
pub const FOUND: usize = 8;

pub fn search(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    ui.field(rect(L, y, CW, 38.0), Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 14.0);
    let two = |i: usize| rect(L + (i % 2) as f32 * 273.0, y + 72.0 + (i / 2) as f32 * 34.0, 267.0, 32.0);
    if st.draft(Field::Search).trim().is_empty() {
        put(ui, tr("Recent"), L + 8.0, y + 48.0, 200.0, 12.0, true, c.dim);
        for (i, (name, path)) in st.recent.iter().take(FOUND).enumerate() {
            let r = two(i);
            ui.spot(r, name, 10.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
            ui.picture(&IconRef::File(path.clone()), rect(r.x + 8.0, r.cy() - 10.0, 20.0, 20.0));
            ui.text(name, rect(r.x + 38.0, r.y, r.w - 46.0, r.h), 12.5, 400, c.text);
        }
        if st.recent.is_empty() {
            ui.empty(rect(L, y + 70.0, CW, 120.0), g::SEARCH, tr("Nothing here yet"), "");
        }
        return;
    }
    if st.results.is_empty() {
        return ui.empty(rect(L, y + 60.0, CW, 130.0), g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
    }
    for (i, h) in st.results.iter().take(FOUND).enumerate() {
        let r = rect(two(i).x, y + 48.0 + (i / 2) as f32 * 40.0, 267.0, 38.0);
        if i == st.selected {
            ui.p.fill(r, 12.0, c.card);
            ui.p.stroke(r, 12.0, 1.5, c.accent);
        }
        ui.spot(r, &format!("{}. {}", h.title, h.kind), 12.0, Act::Result(i)).role = Role::Radio(i == st.selected);
        ui.picture(&h.icon, rect(r.x + 9.0, r.cy() - 12.0, 24.0, 24.0));
        ui.text(&h.title, rect(r.x + 42.0, r.y + 3.0, r.w - 50.0, 18.0), 12.5, 600, c.text);
        ui.text(if h.sub.is_empty() { h.kind } else { &h.sub }, rect(r.x + 42.0, r.y + 19.0, r.w - 50.0, 15.0), 10.5, 400, c.dim);
    }
}

// ---- Assistants ----

pub fn ai(ui: &mut Ui, y: f32) {
    let c = ui.c;
    for (i, (name, url, one, two)) in ASSISTANTS.into_iter().enumerate() {
        let r = rect(L + (i % 7) as f32 * 77.7, y + (i / 7) as f32 * 106.0, 73.8, 100.0);
        card(ui, r);
        let b = rect(r.cx() - 20.0, r.y + 18.0, 40.0, 40.0);
        ui.p.fill_gradient(b, 12.0, &[(0.0, rgb(one)), (1.0, rgb(two))], false);
        ui.center(&name[..1], b, 20.0, 700, Color::WHITE);
        ui.center(name, rect(r.x + 2.0, r.y + 68.0, r.w - 4.0, 18.0), 11.0, 600, c.text);
        ui.spot(r, name, 16.0, Act::Url(url.into()));
    }
}

// ---- Calendar ----

pub fn calendar(ui: &mut Ui, y: f32) {
    let (st, c, day) = (ui.st, ui.c, ui.st.day);
    let l = lunar(day);
    let big = day.d.to_string();
    let w = ui.p.measure(&big, 46.0, 600) + 14.0;
    ui.text(&big, rect(L + 2.0, y - 4.0, w, 58.0), 46.0, 600, c.text);
    let x = L + w + 2.0;
    put(ui, &capital(weekday(day.weekday())), x, y + 1.0, 130.0, 13.5, true, c.accent);
    let leap = if l.leap { format!(" {}", tr("leap")) } else { String::new() };
    put(ui, &format!("{} {}/{}{leap}", tr("Lunar"), l.d, l.m), x, y + 20.0, 140.0, 11.5, false, c.dim);
    put(ui, &year_name(l.y, language_code()), x, y + 36.0, 140.0, 11.5, false, c.dim);
    let all = st.agenda(day);
    for (n, (start, end, title, _, own)) in all.iter().take(4).enumerate() {
        let r = rect(L, y + 62.0 + n as f32 * 27.0, 216.0, 25.0);
        ui.p.icon(g::BELL, rect(r.x, r.y, 20.0, r.h), 12.0, c.accent);
        let when = if end - start >= 86400 || minutes(*start) == 0 { tr("All day").to_string() } else { st.clock(minutes(*start)) };
        let w = ui.p.measure(&when, 12.0, 700) + 8.0;
        ui.text(&when, rect(r.x + 24.0, r.y, w, r.h), 12.0, 700, c.text);
        ui.text(title, rect(r.x + 24.0 + w, r.y, r.w - 48.0 - w, r.h), 12.0, 400, c.text);
        if let Some(i) = own {
            bare(ui, r.right() - 10.0, r.cy(), g::CLOSE, 9.0, tr("Delete"), Act::EventDelete(*i), c.dim);
        }
    }
    if all.is_empty() {
        put(ui, tr("Nothing planned"), L + 4.0, y + 68.0, 200.0, 12.5, false, c.dim);
    }
    let hint = if day == st.today() { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(rect(L, y + 176.0, 216.0, 32.0), Field::Agenda, hint, None, 12.0);

    let (right, wide) = (258.0, 302.0);
    put(ui, &month_year(day), right + 10.0, y, 200.0, 14.0, true, c.text);
    for (x, gl, l, to) in [(228.0, g::LEFT, tr("Earlier"), day.add_months(-1)), (256.0, g::CALENDAR, tr("Today"), st.today()), (284.0, g::RIGHT, tr("Later"), day.add_months(1))] {
        bare(ui, right + x, y + 10.0, gl, 11.0, l, Act::Day(to), c.dim);
    }
    let first = Date::new(day.y, day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    let cell = wide / 7.0;
    for i in 0..7 {
        let d = start.add(i);
        mid(ui, weekday_short(d.weekday()).trim_end_matches('.'), right + i as f32 * cell, y + 26.0, cell, 10.5, true, if d.weekday() == 6 { RED } else { c.dim });
    }
    // Six rows at all times, so that nothing moves from month to month.
    let h = 162.0 / 6.0;
    for i in 0..42i64 {
        let d = start.add(i);
        let (row, col) = ((i / 7) as f32, (i % 7) as f32);
        let r = rect(right + col * cell + 2.0, y + 46.0 + row * h, cell - 4.0, h - 2.0);
        let (here, today, on) = (d.m == day.m, d == st.today(), d == day);
        if today || on {
            ui.p.fill(r.center(38.0, r.h), r.h / 2.0, if today { c.accent } else { c.raised });
        }
        let u = lunar(d);
        let small = if u.d == 1 { format!("{}/{}", u.d, u.m) } else { u.d.to_string() };
        let n = d.d.to_string();
        let w = ui.p.measure(&n, 12.0, 600);
        let x = r.cx() - (w + 2.0 + ui.p.measure(&small, 7.5, 400)) / 2.0;
        let fg = if today { c.on_accent } else if !here { c.faint } else if d.weekday() == 6 { RED } else { c.text };
        ui.text(&n, rect(x, r.y, w + 2.0, r.h), 12.0, 600, fg);
        let faint = if today { c.on_accent.alpha(0.7) } else if here && matches!(u.d, 1 | 15) { ORANGE } else { c.faint };
        ui.text(&small, rect(x + w + 2.0, r.y + 3.0, 22.0, r.h), 7.5, 400, faint);
        if here && !st.agenda(d).is_empty() {
            ui.p.circle(r.cx(), r.bottom() - 2.5, 1.7, if today { c.on_accent } else { c.accent });
        }
        ui.spot(r, &smooth_core::i18n::long_date(d), 9.0, Act::Day(d)).role = Role::Radio(on);
    }
}

// ---- To do ----

pub fn tasks(ui: &mut Ui, y: f32) {
    let st = ui.st;
    ui.field(rect(L, y, CW, 36.0), Field::Todo, tr("Add a to-do"), None, 13.0);
    let list = rect(L, y + 44.0, CW, CH - 44.0);
    if st.todos.is_empty() {
        ui.empty(list, g::TODO, tr("Nothing here yet"), tr("Write down what you must not forget"));
    } else {
        ui.out.body = Some((list, st.todos.len() as f32 * 32.0));
    }
}
fn tasks_body(ui: &mut Ui) {
    let (st, c, today) = (ui.st, ui.c, ui.st.today());
    let mut a = ui.p.area();
    // What is done sinks to the end, but keeps its number.
    let mut all: Vec<_> = st.todos.iter().enumerate().collect();
    all.sort_by_key(|t| t.1.done);
    for (i, t) in all {
        let r = a.cut_top(32.0);
        ui.spot(r.inset(0.0, 1.0), &t.text, 9.0, Act::TodoDone(i)).role = Role::Toggle(t.done);
        let b = rect(r.x + 9.0, r.cy() - 8.0, 16.0, 16.0);
        if t.done {
            ui.p.fill(b, 4.5, c.accent);
            ui.p.icon(g::CHECK, b, 10.0, c.on_accent);
        } else {
            ui.p.stroke(b, 4.5, 1.5, c.dim);
        }
        let mut right = r.right() - 34.0;
        if t.day != today && !t.done {
            let short: String = month(t.day.m).chars().take(3).collect();
            let day = format!("{} {} {short}", capital(weekday_short(t.day.weekday())), t.day.d);
            ui.right(&day, rect(right - 110.0, r.y, 110.0, r.h), 11.5, 400, if t.day < today { RED } else { c.dim });
            right -= 116.0;
        }
        ui.text(&t.text, rect(r.x + 36.0, r.y, right - r.x - 40.0, r.h), 13.0, 400, if t.done { c.faint } else { c.text });
        bare(ui, r.right() - 16.0, r.cy(), g::CLOSE, 9.0, tr("Delete"), Act::TodoDelete(i), c.dim);
    }
}

// ---- Notes ----

/// The lines a text falls into, as parts of its characters.
fn wrap(sh: &Shared, text: &str) -> Vec<(usize, usize)> {
    let wide = PAD_AREA.0;
    let long = |s: &str| sh.measure(s, PAD_SIZE, 400, None).0;
    let (mut out, mut at) = (vec![], 0);
    for line in text.split('\n') {
        let (mut from, mut x) = (at, 0.0);
        for word in line.split_inclusive(' ') {
            let mut n = word.chars().count();
            let mut rest = word.to_string();
            let mut w = long(&rest);
            if x > 0.0 && x + long(rest.trim_end()) > wide {
                out.push((from, at));
                (from, x) = (at, 0.0);
            }
            // A word wider than the page is cut.
            while w > wide && n > 1 {
                let k = sh.char_at(&rest, PAD_SIZE, 400, wide - 8.0).clamp(1, n - 1);
                (at, n) = (at + k, n - k);
                out.push((from, at));
                (from, x) = (at, 0.0);
                rest = rest.chars().skip(k).collect();
                w = long(&rest);
            }
            at += n;
            x += w;
        }
        out.push((from, at));
        at += 1;
    }
    out
}
fn part(text: &str, (a, b): (usize, usize)) -> String {
    text.chars().skip(a).take(b - a).collect()
}
/// The lines, the one with the caret, and the first one that shows.
fn view(sh: &Shared, text: &str, caret: usize) -> (Vec<(usize, usize)>, usize, usize) {
    let lines = wrap(sh, text);
    let on = lines.iter().rposition(|l| l.0 <= caret).unwrap_or(0);
    let rows = (PAD_AREA.1 / PAD_LINE) as usize;
    (lines, on, (on + 1).saturating_sub(rows))
}
/// Which character of a note is at a point, from the corner of its text.
pub fn pad_at(sh: &Shared, text: &str, caret: usize, x: f32, y: f32) -> usize {
    let (lines, _, first) = view(sh, text, caret);
    let n = (first as f32 + (y / PAD_LINE).floor()).clamp(0.0, lines.len() as f32 - 1.0) as usize;
    let l = lines[n];
    l.0 + sh.char_at(&part(text, l), PAD_SIZE, 400, x).min(l.1 - l.0)
}
/// The same place one line higher or lower.
pub fn pad_step(sh: &Shared, text: &str, caret: usize, by: i32) -> usize {
    let (lines, on, _) = view(sh, text, caret);
    let x = sh.measure(&part(text, (lines[on].0, caret)), PAD_SIZE, 400, None).0;
    let to = on as i32 + by;
    if to < 0 {
        return 0;
    }
    let Some(l) = lines.get(to as usize) else { return text.chars().count() };
    l.0 + sh.char_at(&part(text, *l), PAD_SIZE, 400, x).min(l.1 - l.0)
}
fn pad_title(t: &str) -> &str {
    t.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or(tr("New note"))
}

pub fn pads(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let r = rect(L, y, 156.0, 34.0);
    ui.p.fill(r, 17.0, c.card);
    ui.p.icon(g::ADD, rect(r.x + 10.0, r.y, 18.0, r.h), 12.0, c.accent);
    ui.text(tr("New note"), rect(r.x + 36.0, r.y, r.w - 44.0, r.h), 12.5, 600, c.text);
    ui.spot(r, tr("New note"), 17.0, Act::PadNew);
    if !st.pads.is_empty() {
        ui.out.body = Some((rect(L, y + 42.0, 156.0, CH - 42.0), st.pads.len() as f32 * 34.0));
    }
    let r = rect(184.0, y, 376.0, CH);
    card(ui, r);
    let at = rect(r.x + 12.0, r.y + 10.0, PAD_AREA.0, PAD_AREA.1);
    let s = ui.spot(rect(r.x, r.y, r.w, 174.0), tr("Notes"), 0.0, Act::Field(Field::Pad));
    (s.role, s.glow) = (Role::Field, None);
    ui.out.edits.push((Field::Pad, at, PAD_SIZE));
    let empty = Default::default();
    let t = st.drafts.get(&Field::Pad).unwrap_or(&empty);
    let on = st.field == Some(Field::Pad);
    let (text, caret) = if on { (t.display_text(), t.display_caret()) } else { (t.text.clone(), 0) };
    if text.is_empty() {
        put(ui, tr("Write something down"), at.x, at.y, at.w, PAD_SIZE, false, c.faint);
    }
    let sh = ui.p.shared();
    let (lines, row, first) = view(sh, &text, caret);
    let marked = Some(t.selection()).filter(|m| on && m.0 != m.1 && !t.composing());
    let wide = |s: &str| sh.measure(s, PAD_SIZE, 400, None).0;
    for (n, l) in lines.iter().enumerate().skip(first).take((PAD_AREA.1 / PAD_LINE) as usize) {
        let q = rect(at.x, at.y + (n - first) as f32 * PAD_LINE, at.w + 10.0, PAD_LINE);
        if let Some((a, b)) = marked.map(|m| (m.0.max(l.0), m.1.min(l.1))).filter(|m| m.0 < m.1) {
            let x = wide(&part(&text, (l.0, a)));
            ui.p.fill(rect(q.x + x, q.y + 1.0, wide(&part(&text, (a, b))), q.h - 2.0), 3.0, c.accent.alpha(0.35));
        }
        ui.text(&part(&text, *l), q, PAD_SIZE, 400, c.text);
    }
    if on {
        let x = wide(&part(&text, (lines[row].0, caret.max(lines[row].0))));
        ui.out.caret = Some(rect(at.x + x, at.y + (row - first) as f32 * PAD_LINE + 1.0, 1.6, PAD_LINE - 2.0));
    }
    let Some(p) = st.pads.get(st.pad) else { return };
    put(ui, &format!("{} · {}", tr("Saved by itself"), ago(st, p.at)), r.x + 14.0, r.bottom() - 26.0, 260.0, 11.0, false, c.dim);
    bare(ui, r.right() - 22.0, r.bottom() - 19.0, g::DELETE, 14.0, tr("Delete"), Act::PadDelete(st.pad), c.dim);
}
fn pads_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for (i, p) in st.pads.iter().enumerate() {
        let r = a.cut_top(34.0).inset(0.0, 1.0);
        let on = i == st.pad;
        if on {
            ui.p.fill(r, 11.0, c.card);
        }
        let t = pad_title(&p.text);
        ui.text(t, rect(r.x + 14.0, r.y, r.w - 22.0, r.h), 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        ui.spot(r, t, 11.0, Act::PadOpen(i)).role = Role::Radio(on);
    }
}

// ---- Pictures for the desktop ----

pub fn walls(ui: &mut Ui, y: f32) {
    let r = rect(L, y, CW, CH);
    if ui.st.wallpapers.is_empty() {
        return ui.empty(r, g::PICTURE, tr("Nothing here yet"), "");
    }
    ui.out.body = Some((r, ui.st.wallpapers.len().div_ceil(4) as f32 * 86.0));
}
fn walls_body(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area();
    for row in st.wallpapers.chunks(4) {
        for (p, r) in row.iter().zip(a.cut_top(86.0).columns(4, 8.0)) {
            let r = rect(r.x, r.y, r.w, 78.0);
            if ui.p.sees(r) {
                match st.icon(&format!("wall:{p}")) {
                    Some(b) => ui.p.image(&b, r, 12.0, 1.0),
                    None => ui.p.fill(r, 12.0, ui.c.card),
                }
            }
            ui.spot(r, &smooth_platform::util::file_stem(p), 12.0, Act::Wallpaper(p.clone()));
        }
    }
}

// ---- Files and what was copied ----

/// Files and pictures lie on the shelf. What was copied has a page with everything.
pub fn kept(st: &State) -> impl Iterator<Item = &StashItem> {
    st.stash.items.iter().filter(|i| matches!(i.kind, StashKind::Files(_) | StashKind::Image(_)))
}

pub fn shelf(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let n = kept(st).count();
    if n == 0 {
        let r = rect(L, y, CW, CH);
        ui.p.fill(r, 18.0, c.well);
        ui.p.stroke(r.inset(6.0, 6.0), 14.0, 1.2, c.faint);
        return ui.empty(r, g::DOWNLOAD, tr("Drop files here"), tr("Drag files here, and out again where you need them"));
    }
    put(ui, &format!("{} · {n}", tr("Files and pictures")), L + 2.0, y + 4.0, 260.0, 13.5, true, c.text);
    let all = tr("Show everything");
    let w = ui.p.measure(all, 12.0, 700).ceil() + 24.0;
    pill(ui, L + CW - w, y, all, Act::Open(What::Clips), c.card, c.text);
    ui.out.body = Some((rect(L, y + 36.0, CW, CH - 36.0), n.div_ceil(5) as f32 * 98.0));
}
fn shelf_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let all: Vec<_> = kept(st).collect();
    for row in all.chunks(5) {
        for (i, r) in row.iter().zip(a.cut_top(98.0).columns(5, 8.0)) {
            let r = rect(r.x, r.y, r.w, 90.0);
            if ui.p.sees(r) {
                card(ui, r);
            }
            let title = super::clips::title(i);
            let s = ui.spot(r, &format!("{}: {title}", tr("Copy")), 16.0, Act::StashCopy(i.id));
            s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
            s.take = Some(i.id);
            super::clips::tile(ui, i, rect(r.cx() - 22.0, r.y + 12.0, 44.0, 44.0), 11.0);
            ui.center(&title, rect(r.x + 6.0, r.y + 64.0, r.w - 12.0, 18.0), 11.5, 400, c.text);
            bare(ui, r.right() - 13.0, r.y + 13.0, g::CLOSE, 8.0, tr("Delete"), Act::StashDelete(i.id), c.dim);
        }
    }
}

pub fn clips(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let items: Vec<_> = [(Sort::All, tr("All")), (Sort::Texts, tr("Texts")), (Sort::Pictures, tr("Pictures")), (Sort::Files, tr("Files"))].map(|(s, l)| (l, st.sort == s, Act::Sort(s))).into();
    let x = chips(ui, L, y + 1.0, &items);
    let right = L + CW - 34.0;
    let from = (x + 8.0).max(right - 190.0);
    ui.field(rect(from, y, right - from, 30.0), Field::Clips, tr("Search"), None, 12.0);
    bare(ui, L + CW - 14.0, y + 15.0, g::DELETE, 14.0, tr("Clear everything"), Act::StashClear, c.dim);
    let r = rect(L, y + 38.0, CW, CH - 38.0);
    if st.clips.is_empty() {
        let (t, s) = if !st.draft(Field::Clips).trim().is_empty() {
            (tr("Nothing found"), "")
        } else if !st.cfg.feeds.clipboard {
            (tr("What you copy is not remembered"), tr("You decide that in the settings, under Privacy"))
        } else {
            (tr("Nothing here yet"), tr("What you copy waits here for you"))
        };
        return ui.empty(r, g::PASTE, t, s);
    }
    ui.out.body = Some((r, st.clips.len().div_ceil(3) as f32 * 104.0));
}
fn clips_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for row in st.clips.chunks(3) {
        for (id, r) in row.iter().zip(a.cut_top(104.0).columns(3, 8.0)) {
            let Some(i) = st.stash.get(*id) else { continue };
            let r = rect(r.x, r.y, r.w, 96.0);
            let title = super::clips::title(i);
            let s = ui.spot(r, &format!("{}: {title}", tr("Copy")), 16.0, Act::StashCopy(i.id));
            s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
            s.take = Some(i.id);
            if ui.p.sees(r) {
                card(ui, r);
                if matches!(i.kind, StashKind::Text(_) | StashKind::Code { .. }) {
                    let link = i.link().is_some();
                    let style = TextStyle { size: 12.0, weight: 400, align: Align::Left, color: if link { c.accent } else { c.text }, wrap: true };
                    ui.p.text(&i.line(), rect(r.x + 12.0, r.y + 9.0, r.w - 24.0, 51.0), style);
                } else {
                    super::clips::tile(ui, i, rect(r.x + 12.0, r.y + 11.0, 46.0, 46.0), 10.0);
                    let style = TextStyle { size: 12.0, weight: 600, align: Align::Left, color: c.text, wrap: true };
                    ui.p.text(&title, rect(r.x + 68.0, r.y + 14.0, r.w - 78.0, 38.0), style);
                }
            }
            put(ui, &ago(st, i.at), r.x + 12.0, r.bottom() - 23.0, 70.0, 11.0, true, c.dim);
            bare(ui, r.right() - 42.0, r.bottom() - 15.0, if i.pinned { g::PINNED } else { g::PIN }, 12.0, if i.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(i.id), if i.pinned { c.accent } else { c.dim });
            bare(ui, r.right() - 17.0, r.bottom() - 15.0, g::DELETE, 12.0, tr("Delete"), Act::StashDelete(i.id), c.dim);
        }
    }
}

// ---- What the computer is doing ----

pub fn system(ui: &mut Ui, y: f32) {
    let (st, c, s) = (ui.st, ui.c, &ui.st.stats);
    let mem = s.mem_used as f32 / s.mem_total.max(1) as f32;
    let busy = s.disks.iter().map(|d| d.busy).fold(0.0, f32::max);
    // The fastest there was in the last minute is the top.
    let top = st.traffic.iter().map(|t| t.0 + t.1).fold(1.0, f32::max);
    let tiles: [(&str, String, Vec<f32>, Color); 4] = [
        ("CPU", percent(s.cpu), st.cpu.iter().copied().collect(), c.accent),
        ("RAM", percent(mem), st.past.iter().map(|p| p.0).collect(), VIOLET),
        (tr("Disk"), percent(busy), st.past.iter().map(|p| p.1).collect(), ORANGE),
        (tr("Network"), speed(s.down + s.up), st.traffic.iter().map(|t| (t.0 + t.1) / top * 0.9).collect(), BLUE),
    ];
    for (i, (l, v, line, col)) in tiles.into_iter().enumerate() {
        let r = rect(L + i as f32 * 137.0, y, 129.0, 68.0);
        card(ui, r);
        put(ui, l, r.x + 12.0, r.y + 8.0, 60.0, 11.0, true, c.dim);
        ui.right(&v, rect(r.x + 40.0, r.y + 7.0, r.w - 52.0, 18.0), 13.0, 700, c.text);
        // The last half minute is enough.
        let line = &line[line.len().saturating_sub(30)..];
        let q = rect(r.x + 12.0, r.y + 32.0, r.w - 28.0, 26.0);
        ui.p.chart(q, line, 1.8, col, true);
        if let Some(v) = line.last().filter(|_| line.len() > 1) {
            ui.p.circle(q.right(), q.bottom() - v.clamp(0.0, 1.0) * q.h, 3.0, col);
        }
    }
    let row = y + 75.0;
    let sum = format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total));
    let free = s.disks.first().map_or(String::new(), |d| format!("   {}: {}", d.letter, tr("{} free").replace("{}", &bytes(d.free))));
    put(ui, &format!("{sum}{free}"), L + 4.0, row + 7.0, 260.0, 11.5, false, c.dim);
    let items = [(tr("Processor"), !st.top_mem, Act::TopBy(false)), (tr("Memory"), st.top_mem, Act::TopBy(true))];
    let w: f32 = items.iter().map(|i| ui.p.measure(i.0, 12.0, 600).ceil() + 24.0).sum();
    chips(ui, L + CW - w - 28.0, row, &items);
    bare(ui, L + CW - 13.0, row + 14.0, g::WINDOW, 13.0, tr("Task Manager"), Act::Url("taskmgr.exe".into()), c.dim);
    if st.top.is_empty() {
        put(ui, tr("Loading…"), L + 4.0, row + 40.0, 200.0, 12.0, false, c.faint);
    } else {
        ui.out.body = Some((rect(L, row + 32.0, CW, CH - 107.0), st.top.len() as f32 * 27.0));
    }
}
fn system_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for p in &st.top {
        let r = a.cut_top(27.0);
        ui.picture(&IconRef::App(p.exe.clone()), rect(r.x + 4.0, r.cy() - 9.0, 18.0, 18.0));
        ui.text(&st.app_name(&p.exe), rect(r.x + 32.0, r.y, 290.0, r.h), 12.5, 400, c.text);
        let cpu = format!("{:.1}", p.cpu * 100.0);
        let cpu = smooth_core::i18n::percent(if smooth_core::i18n::decimal_comma() { cpu.replace('.', ",") } else { cpu });
        ui.right(&cpu, rect(r.right() - 200.0, r.y, 70.0, r.h), 12.0, if st.top_mem { 400 } else { 700 }, if st.top_mem { c.dim } else { c.text });
        ui.right(&bytes(p.memory), rect(r.right() - 120.0, r.y, 80.0, r.h), 12.0, if st.top_mem { 700 } else { 400 }, if st.top_mem { c.text } else { c.dim });
        // Only what has a window can be asked to close.
        let id = st.wins.iter().find(|w| w.exe.eq_ignore_ascii_case(&p.exe)).and_then(|w| st.owner.get(&w.hwnd));
        if let Some(id) = id {
            bare(ui, r.right() - 14.0, r.cy(), g::CLOSE, 9.0, tr("Close all windows"), Act::CloseApp(id.clone()), c.dim);
        }
    }
}

// ---- Screen time ----

/// The first day and how many there are.
fn period(st: &State) -> (Date, i64) {
    let day = st.today().add(st.screen_day);
    match st.screen_span {
        0 => (day, 1),
        1 => (day.add(-6), 7),
        _ => (Date::new(day.y, day.m, 1), Date::new(day.y, day.m, 1).month_len() as i64),
    }
}
pub fn screen(ui: &mut Ui, y: f32) {
    let (st, c, today) = (ui.st, ui.c, ui.st.today());
    let day = today.add(st.screen_day);
    chips(ui, L, y, &[(tr("Today"), st.screen_span == 0, Act::ScreenSpan(0)), (tr("7 days"), st.screen_span == 1, Act::ScreenSpan(1)), (tr("Month"), st.screen_span == 2, Act::ScreenSpan(2))]);
    let (from, n) = period(st);
    let sum = st.screen.sum(from, n);
    ui.text(&span(sum), rect(L + 2.0, y + 32.0, 150.0, 36.0), 25.0, 600, c.text);
    let name = match (st.screen_span, st.screen_day) {
        (0, 0) => tr("Today").to_string(),
        (0, -1) => tr("Yesterday").to_string(),
        (0, _) => smooth_core::i18n::long_date(day),
        (1, _) => format!("{}/{} – {}/{}", from.d, from.m, day.d, day.m),
        _ => month_year(day),
    };
    put(ui, &name, L + 2.0, y + 68.0, 200.0, 11.5, false, c.dim);
    // Days without use say nothing about the others.
    let used = (0..n).filter(|i| st.screen.total(from.add(*i)) > 0).count() as i64;
    if st.screen_span > 0 && used > 0 {
        ui.right(&tr("{} a day").replace("{}", &span(sum / used)), rect(L + 90.0, y + 68.0, 120.0, 16.0), 11.5, 600, c.dim);
    }
    let step = |to: Date| Act::ScreenDay((to.days() - today.days()).min(0));
    let (back, on) = match st.screen_span {
        0 => (day.add(-1), day.add(1)),
        1 => (day.add(-7), day.add(7)),
        _ => (from.add(-1), from.add_months(1)),
    };
    bare(ui, L + 176.0, y + 50.0, g::LEFT, 11.0, tr("Previous day"), step(back), c.dim);
    if st.screen_day < 0 {
        bare(ui, L + 202.0, y + 50.0, g::RIGHT, 11.0, tr("Next day"), step(on), c.dim);
    }
    let monday = st.cfg.general.week_starts_monday;
    if st.screen_span == 2 {
        let start = from.week_start(monday);
        let most = (0..n).map(|i| st.screen.total(from.add(i))).max().unwrap_or(0).max(3600) as f32;
        let cell = 214.0 / 7.0;
        for i in 0..n {
            let d = from.add(i);
            let at = d.days() - start.days();
            let r = rect(L + (at % 7) as f32 * cell, y + 90.0 + (at / 7) as f32 * 19.8, cell - 2.0, 18.0);
            let v = st.screen.total(d) as f32 / most;
            ui.p.fill(r, 5.0, if v > 0.0 { c.accent.alpha(0.25 + 0.75 * v) } else { c.well });
            ui.center(&d.d.to_string(), r, 9.5, 600, if v > 0.55 { c.on_accent } else if d > today { c.faint } else { c.text });
        }
    } else {
        let first = if st.screen_span == 1 { from } else { day.week_start(monday) };
        let most = (0..7).map(|i| st.screen.total(first.add(i))).max().unwrap_or(0).max(3600) as f32;
        for i in 0..7 {
            let d = first.add(i);
            let r = rect(L + i as f32 * 30.6, y + 92.0, 28.0, 96.0);
            let v = st.screen.total(d) as f32 / most;
            ui.p.fill(r, 8.0, c.well);
            if v > 0.0 {
                let h = (r.h * v).max(8.0);
                ui.p.fill(rect(r.x, r.bottom() - h, r.w, h), 8.0, if d == day || st.screen_span == 1 { c.accent } else { c.accent.alpha(0.4) });
            }
            mid(ui, weekday_short(d.weekday()).trim_end_matches('.'), r.x - 4.0, r.bottom() + 3.0, r.w + 8.0, 10.5, d == day, if d == day { c.text } else { c.dim });
            if d <= today && st.screen_span == 0 {
                ui.spot(r, &smooth_core::i18n::long_date(d), 8.0, step(d)).role = Role::Radio(d == day);
            }
        }
    }
    let top = st.screen.most(from, n, 12);
    let r = rect(256.0, y, 304.0, CH);
    if top.is_empty() {
        return ui.empty(r, g::SCREEN, tr("Nothing recorded that day"), "");
    }
    ui.out.body = Some((r, top.len() as f32 * 38.0));
}
fn screen_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let (from, n) = period(st);
    let top = st.screen.most(from, n, 12);
    let most = top.first().map_or(1, |t| t.1.max(1)) as f32;
    for (id, s) in top {
        let r = a.cut_top(38.0);
        ui.picture(&IconRef::App(id.clone()), rect(r.x, r.y + 6.0, 24.0, 24.0));
        let q = rect(r.x + 36.0, r.y + 3.0, r.w - 36.0, 18.0);
        ui.text(&st.app_name(&id), rect(q.x, q.y, q.w - 80.0, q.h), 12.5, 600, c.text);
        ui.right(&span(s), q, 12.0, 400, c.dim);
        level(ui, rect(q.x, r.y + 25.0, q.w, 4.0), s as f32 / most, c.accent);
    }
}

// ---- Notifications ----

pub fn alerts(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let t = tr("Notifications");
    put(ui, t, L + 2.0, y + 4.0, 200.0, 14.0, true, c.text);
    if !st.notes.is_empty() {
        put(ui, &st.notes.len().to_string(), L + 12.0 + ui.p.measure(t, 14.0, 700), y + 4.0, 40.0, 14.0, false, c.dim);
    }
    let (quiet, all) = (tr("Do not disturb"), tr("Clear everything"));
    let sh = ui.p.shared();
    let long = |s: &str| sh.measure(s, 12.0, 700, None).0.ceil() + 24.0;
    let (w1, w2) = (long(quiet), long(all));
    let on = st.cfg.alerts.do_not_disturb;
    let x = L + CW - if st.notes.is_empty() { w1 } else { w1 + w2 + 7.0 };
    let x = pill(ui, x, y, quiet, set(|c| c.alerts.do_not_disturb ^= true), if on { c.accent } else { c.card }, if on { c.on_accent } else { c.text });
    ui.out.spots.last_mut().expect("the pill").role = Role::Toggle(on);
    if !st.notes.is_empty() {
        pill(ui, x, y, all, Act::NotesClear, c.card, c.text);
    }
    let r = rect(L, y + 36.0, CW, CH - 36.0);
    if st.notes_denied {
        ui.empty(rect(r.x, r.y, r.w, r.h - 36.0), g::BELL, tr("Windows is not sharing notifications"), "");
        let l = tr("Allow access in Windows settings");
        let w = long(l);
        pill(ui, r.cx() - w / 2.0, r.bottom() - 44.0, l, Act::Url("ms-settings:privacy-notifications".into()), c.accent, c.on_accent);
    } else if st.notes.is_empty() {
        ui.empty(r, g::BELL, tr("No notifications"), tr("Enjoy the quiet"));
    } else {
        ui.out.body = Some((r, st.notes.len() as f32 * 60.0));
    }
}
fn alerts_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for n in &st.notes {
        let r = a.cut_top(60.0);
        let r = rect(r.x, r.y, r.w, 54.0);
        if ui.p.sees(r) {
            card(ui, r);
        }
        ui.spot(r, &format!("{}: {}. {}", n.app, n.title, n.body), 16.0, Act::NoteOpen(n.id));
        ui.sender(n, rect(r.x + 14.0, r.cy() - 15.0, 30.0, 30.0));
        ui.text(&n.title, rect(r.x + 58.0, r.y + 7.0, r.w - 150.0, 20.0), 13.0, 700, c.text);
        let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " ") };
        ui.text(&body, rect(r.x + 58.0, r.y + 27.0, r.w - 100.0, 18.0), 12.0, 400, c.dim);
        ui.right(&ago(st, n.at), rect(r.right() - 100.0, r.y + 8.0, 62.0, 17.0), 11.5, 400, c.dim);
        bare(ui, r.right() - 20.0, r.y + 17.0, g::CLOSE, 9.0, tr("Dismiss"), Act::NoteDismiss(n.id), c.dim);
    }
}

// ---- Control Center ----

pub fn control(ui: &mut Ui, y: f32) {
    let (st, c) = (ui.st, ui.c);
    let wide = 226.0;
    let head = |ui: &mut Ui, r: Rect, gl: char, name: &str, v: Option<f32>| {
        ui.p.circle(r.x + 24.0, r.y + 23.0, 14.0, c.card);
        ui.p.icon(gl, rect(r.x + 10.0, r.y + 9.0, 28.0, 28.0), 14.0, c.text);
        put(ui, name, r.x + 48.0, r.y + 13.0, 110.0, 13.0, true, c.text);
        ui.right(&v.map_or("–".into(), percent), rect(r.right() - 70.0, r.y + 13.0, 56.0, 18.0), 11.5, 600, c.dim);
    };
    let r = rect(L, y, wide, 98.0);
    card(ui, r);
    let v = if st.sound.muted { 0.0 } else { st.sound.volume };
    head(ui, r, volume_glyph(st), tr("Volume"), Some(v));
    ui.spot(rect(r.x + 10.0, r.y + 9.0, 28.0, 28.0), tr("Mute"), 14.0, Act::Mute).role = Role::Toggle(st.sound.muted);
    thin(ui, rect(r.x + 16.0, r.y + 40.0, wide - 32.0, 20.0), v, tr("Volume"), Slide::Volume, c.accent);
    let out = st.sound.devices.iter().find(|d| d.id == st.sound.device).map_or(tr("No output"), |d| d.name.as_str());
    let q = rect(r.x + 10.0, r.y + 65.0, wide - 20.0, 25.0);
    ui.p.fill(q, 12.5, c.well);
    ui.text(out, rect(q.x + 12.0, q.y, q.w - 36.0, q.h), 11.5, 400, c.dim);
    ui.p.icon(g::RIGHT, rect(q.right() - 24.0, q.y, 18.0, q.h), 9.0, c.dim);
    ui.spot(q, tr("Volume mixer"), 12.5, Act::Open(What::Quick(Quick::Sound)));

    let light = st.screens.iter().find(|s| s.monitor == ui.ctx.monitor).or(st.screens.first());
    let r = rect(L, y + 106.0, wide, 68.0);
    card(ui, r);
    head(ui, r, g::SUN, tr("Brightness"), light.map(|s| s.level));
    let line = rect(r.x + 16.0, r.y + 40.0, wide - 32.0, 20.0);
    match light {
        Some(s) => thin(ui, line, s.level, tr("Brightness"), Slide::Brightness(s.monitor), c.accent),
        None => ui.p.fill(rect(line.x, line.cy() - 2.0, line.w, 4.0), 2.0, c.track),
    }
    if let Some(b) = &st.battery {
        let set = if b.plugged { g::CHARGING } else { g::BATTERY };
        ui.p.icon(set[(b.percent as usize / 10).min(10)], rect(L + 8.0, y + 180.0, 26.0, 26.0), 17.0, if b.plugged || b.percent > 20 { c.text } else { RED });
        let t = percent(b.percent as f32 / 100.0);
        put(ui, &if b.plugged { format!("{t} · {}", tr("plugged in")) } else { t }, L + 40.0, y + 185.0, 170.0, 12.0, true, c.text);
    }

    let n = &st.net;
    let air = (n.wifi.is_some() || n.bluetooth.is_some()).then(|| n.wifi != Some(true) && n.bluetooth != Some(true));
    let wifi = if n.wireless && n.online && !n.name.is_empty() { n.name.as_str() } else { "Wi-Fi" };
    type Tile<'a> = (char, &'a str, Option<bool>, Act, Option<Act>);
    let go = |a| Some(Act::Open(What::Quick(a)));
    let mut tiles: Vec<Tile> = vec![
        (g::WIFI[4], wifi, n.wifi, Act::Wifi(n.wifi != Some(true)), go(Quick::Wifi)),
        (g::BLUETOOTH, "Bluetooth", n.bluetooth, Act::Bluetooth(n.bluetooth != Some(true)), go(Quick::Bluetooth)),
        (g::PLANE, tr("Airplane"), air, Act::Airplane(air != Some(true)), None),
        (g::MOON, tr("Quiet"), Some(st.cfg.alerts.do_not_disturb), set(|c| c.alerts.do_not_disturb ^= true), None),
        (g::CROP, tr("Screenshot"), Some(false), Act::Url("ms-screenclip:".into()), None),
        (g::PICKER, tr("Colour picker"), Some(false), Act::ColorPicker, None),
    ];
    // Nothing is switched off by a single click.
    if st.nook_power {
        tiles[5] = (g::CLOSE, tr("Cancel"), Some(false), Act::NookPower(false), None);
        if st.hibernates {
            tiles[4] = (g::FROZEN, tr("Hibernate"), Some(false), Act::Session(Session::Hibernate), None);
        }
    }
    tiles.extend(if st.nook_power {
        [(g::MOON, tr("Sleep"), Some(false), Act::Session(Session::Sleep), None), (g::RESTART, tr("Restart"), Some(false), Act::Session(Session::Restart), None), (g::POWER, tr("Shut down"), Some(false), Act::Session(Session::ShutDown), None)]
    } else {
        [(g::NIGHT, tr("Night light"), Some(false), Act::Url("ms-settings:nightlight".into()), None), (g::LOCK, tr("Lock"), Some(false), Act::Session(Session::Lock), None), (g::POWER, tr("Power"), Some(false), Act::NookPower(true), None)]
    });
    for (i, (gl, name, on, act, more)) in tiles.into_iter().enumerate() {
        let r = rect(256.0 + (i % 3) as f32 * 103.0, y + (i / 3) as f32 * 70.0, 98.0, 46.0);
        let yes = on == Some(true);
        let fg = if yes { c.on_accent } else if on.is_none() { c.faint } else if i == 8 && st.nook_power { RED } else { c.text };
        ui.p.fill(r, 14.0, if yes { c.accent } else { c.card });
        let split = more.is_some() && on.is_some();
        let main = if split { rect(r.x, r.y, 56.0, r.h) } else { r };
        ui.p.icon(gl, main, 17.0, fg);
        if on.is_some() {
            // Only some of them are switches.
            let s = ui.spot(main, name, 14.0, act);
            if i < 4 {
                s.role = Role::Toggle(yes);
            }
        }
        if let Some(more) = more.filter(|_| split) {
            ui.p.fill(rect(main.right(), r.y + 9.0, 1.0, r.h - 18.0), 0.0, fg.alpha(0.3));
            let q = rect(main.right() + 1.0, r.y, r.right() - main.right() - 1.0, r.h);
            ui.p.icon(g::RIGHT, q, 10.0, fg);
            ui.spot(q, &format!("{name}: {}", tr("more")), 14.0, more);
        }
        ui.center(name, rect(r.x, r.bottom() + 3.0, r.w, 16.0), 11.0, 600, if on.is_none() { c.faint } else { c.text });
    }
}

pub fn body(ui: &mut Ui, p: Nook) {
    match p {
        Nook::Tasks => tasks_body(ui),
        Nook::Notes => pads_body(ui),
        Nook::Walls => walls_body(ui),
        Nook::Shelf => shelf_body(ui),
        Nook::Clips => clips_body(ui),
        Nook::System => system_body(ui),
        Nook::Screen => screen_body(ui),
        Nook::Alerts => alerts_body(ui),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;

    /// Drawing needs what the compositor needs.
    fn shared<T>(f: impl FnOnce(&Shared) -> T) -> T {
        use windows::Win32::System::WinRT::*;
        let how = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(how) }.unwrap();
        f(&Gfx::new().unwrap().shared)
    }
    #[test]
    #[ignore = "needs the compositor of Windows"]
    fn notes_wrap_and_the_caret_goes_through_them() {
        shared(|sh| {
            let long = format!("Danh sách đi chợ\n\n{}\n{}", "cà chua ".repeat(30), "x".repeat(200));
            let lines = wrap(sh, &long);
            // Nothing is lost or shown twice, and no line is too wide.
            let n = long.chars().count();
            assert_eq!((lines[0], lines[1]), ((0, 16), (17, 17)));
            assert_eq!(lines.last().unwrap().1, n);
            for w in lines.windows(2) {
                assert!(w[1].0 == w[0].1 || w[1].0 == w[0].1 + 1, "{w:?}");
            }
            assert!(lines.iter().all(|l| sh.measure(part(&long, *l).trim_end(), PAD_SIZE, 400, None).0 <= PAD_AREA.0 + 1.0));
            // Down to the end and up again.
            let mut at = 0;
            for _ in 0..lines.len() {
                at = pad_step(sh, &long, at, 1);
            }
            assert_eq!(at, n);
            for _ in 0..lines.len() {
                at = pad_step(sh, &long, at, -1);
            }
            assert_eq!(at, 0);
            assert_eq!(pad_at(sh, "ab\ncd", 0, 0.0, PAD_LINE * 1.5), 3);
            assert_eq!(pad_at(sh, "ab\ncd", 0, 900.0, 900.0), 5);
        });
    }
}
