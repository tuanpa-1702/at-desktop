//! The status bar at the top, as on a Mac: whose window is in front at the left, the status at the
//! right, and Touch in the middle: a notch as high as the bar, or a pill within it.
use super::bar::{degrees, percent, pinned_tray};
use super::notch;
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{Color, Palette};
use smooth_core::config::Rest;
use smooth_core::date::minutes;
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, long_date, tr, weekday_short};
use smooth_core::{rect, Rect};

pub fn height(st: &State) -> f32 {
    st.cfg.bar.band_size.height()
}
/// How large what lies on it is. A little less than the bar shrinks, so that it can still be read.
pub fn zoom(st: &State) -> f32 {
    (height(st) / notch::REST_H).sqrt()
}
/// So much of it lies beyond the edges of the screen, where its rim does not show.
pub const PAD: f32 = 4.0;
const SIDE: f32 = 13.0;
const GAP: f32 = 15.0;
/// Half of what the notch needs, with some air beside it.
const NOTCH: f32 = 116.0;
const TEXT: f32 = 13.0;

pub fn palette(st: &State) -> Palette {
    Palette::new(st.pal.dark, st.pal.accent, st.cfg.bar.band_tint)
}
pub fn place(st: &State, ctx: Ctx) -> Rect {
    rect(-PAD, -PAD, ctx.w + 2.0 * PAD, height(st) + PAD)
}
/// Does something that was opened from there belong to this bar?
pub fn holds(st: &State, from: Rect) -> bool {
    st.cfg.bar.banded() && from.h > 0.0 && from.bottom() <= height(st) + 1.0
}

/// What tells something at the right, from the left to the right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bit {
    Tray(usize),
    Microphone,
    Camera,
    Weather,
    Keyboard,
    Sound,
    Battery,
    Network,
    Search,
    Control,
    Date,
}

/// Those there is room for. What matters least goes first.
fn bits(ui: &Ui) -> Vec<(Bit, f32)> {
    let (st, b) = (ui.st, &ui.st.cfg.bar);
    let mut v: Vec<Bit> = pinned_tray(st).map(Bit::Tray).collect();
    let mut add = |on: bool, bit| v.extend(on.then_some(bit));
    add(!st.in_use.microphone.is_empty(), Bit::Microphone);
    add(!st.in_use.camera.is_empty(), Bit::Camera);
    add(b.on_band("weather") && st.weather.is_some(), Bit::Weather);
    add(b.on_band("keyboard") && !st.keyboard.is_empty(), Bit::Keyboard);
    add(b.on_band("sound"), Bit::Sound);
    add(b.on_band("battery") && st.battery.is_some(), Bit::Battery);
    add(b.on_band("network"), Bit::Network);
    add(b.on_band("search"), Bit::Search);
    add(true, Bit::Control);
    add(b.on_band("date"), Bit::Date);
    let mut v: Vec<(Bit, f32)> = v.into_iter().map(|b| (b, width(ui, b))).collect();
    let room = if st.has_nook(ui.ctx.monitor) { ui.ctx.w / 2.0 - NOTCH } else { ui.ctx.w * 0.6 } - SIDE;
    while v.iter().map(|b| b.1 + GAP).sum::<f32>() > room + GAP {
        let least = |b: &Bit| match b {
            Bit::Tray(_) => 0,
            Bit::Weather => 1,
            Bit::Keyboard => 2,
            Bit::Search => 3,
            Bit::Network => 4,
            Bit::Sound => 5,
            _ => 6,
        };
        let Some(out) = (0..v.len()).filter(|i| least(&v[*i].0) < 6).min_by_key(|i| least(&v[*i].0)) else { break };
        v.remove(out);
    }
    v
}

fn charge(st: &State) -> String {
    st.battery.map_or(String::new(), |b| smooth_core::i18n::percent(b.percent))
}
/// The day, and the time where the notch does not tell it.
fn date(st: &State, ctx: Ctx) -> String {
    let d = st.today();
    let month = smooth_core::i18n::month(d.m);
    let day = capital(weekday_short(d.weekday()));
    // In some languages months are numbers with a word before them.
    let day = if month.chars().any(|c| c.is_ascii_digit()) { format!("{day} {}/{}", d.d, d.m) } else { format!("{day} {} {}", d.d, month.chars().take(3).collect::<String>()) };
    if st.has_nook(ctx.monitor) && st.cfg.notch.rest != Rest::Eyes {
        day
    } else {
        format!("{day}  {}", st.clock(minutes(st.now)))
    }
}
fn width(ui: &Ui, b: Bit) -> f32 {
    let st = ui.st;
    let text = |s: &str| ui.p.measure(s, TEXT, 500).ceil() + 1.0;
    match b {
        Bit::Tray(_) | Bit::Search => 16.0,
        Bit::Microphone | Bit::Camera => 14.0,
        Bit::Weather => 18.0 + 5.0 + text(&degrees(st, st.weather.as_ref().map_or(0.0, |w| w.temp))),
        Bit::Keyboard => ui.p.measure(&st.keyboard, 11.0, 700).ceil() + 11.0,
        Bit::Sound => 20.0,
        Bit::Battery => text(&charge(st)) + 5.0 + 27.0,
        Bit::Network | Bit::Control => 18.0,
        Bit::Date => text(&date(st, ui.ctx)),
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, k) = (ui.st, zoom(ui.st));
    // As if the screen were wider and everything as large as ever.
    let ctx = Ctx { w: ui.ctx.w / k, h: ui.ctx.h / k, ..ui.ctx };
    ui.zoomed(k, ctx, |ui| paint(ui, PAD / k, height(st) / k));
}
fn paint(ui: &mut Ui, pad: f32, high: f32) {
    let (st, c, w) = (ui.st, ui.c, ui.ctx.w);
    // Everything on it stands on one line.
    let row = |x: f32, w: f32| rect(pad + x, pad, w, high);
    // As high as it is told apart from the bar itself.
    let around = |r: Rect| rect(r.x - 7.0, r.y + 2.0, r.w + 14.0, r.h - 4.0);

    let mark = row(SIDE, 17.0);
    draw_sprite(ui.p, &c, &Drawn::Mark, mark.center(21.0, 21.0));
    ui.spot(around(mark), tr("Start"), 7.0, Act::Toggle(What::Start)).alt = Act::Open(What::Menu(Menu::Power));

    let bits = bits(ui);
    let taken: f32 = bits.iter().map(|b| b.1 + GAP).sum::<f32>() + SIDE;
    let end = if st.has_nook(ui.ctx.monitor) { w / 2.0 - NOTCH } else { w - taken - 20.0 };
    let app = st.owner.get(&st.active);
    let name = app.map_or(tr("Desktop").to_string(), |id| st.app_name(id));
    let x = SIDE + 17.0 + 17.0;
    let wide = (ui.p.measure(&name, 13.5, 700).ceil() + 2.0).min(end - x).max(0.0);
    let r = row(x, wide);
    ui.text(&name, r, 13.5, 700, c.text);
    if let Some(id) = app {
        ui.spot(around(r), &name, 7.0, Act::Open(What::Menu(Menu::App(id.clone())))).alt = Act::Open(What::Menu(Menu::App(id.clone())));
    }
    let x = x + wide + 12.0;
    let title = st.wins.iter().find(|w| w.hwnd == st.active).map_or("", |w| w.title.as_str());
    if st.cfg.bar.on_band("title") && title != name && end - x > 60.0 {
        ui.text(title, row(x, (end - x).min(420.0)), TEXT, 400, c.dim);
    }

    let mut x = w - SIDE;
    for (b, wide) in bits.into_iter().rev() {
        x -= wide;
        let r = row(x, wide);
        bit(ui, b, r, around(r));
        x -= GAP;
    }
}

/// One of them, and what it opens.
fn bit(ui: &mut Ui, b: Bit, r: Rect, spot: Rect) {
    let (st, c) = (ui.st, ui.c);
    let (label, detail, act) = match b {
        Bit::Tray(i) => return super::quick::tray_icon(ui, i, spot),
        Bit::Microphone => return ui.p.icon(g::MIC, r, 13.0, c.warn),
        Bit::Camera => return ui.p.icon(g::CAMERA, r, 13.0, c.good),
        Bit::Weather => {
            let Some(w) = &st.weather else { return };
            sky(ui, r.x + 9.0, r.cy(), w.sky, w.day, &c);
            let t = degrees(st, w.temp);
            ui.text(&t, rect(r.x + 23.0, r.y, r.w, r.h), TEXT, 500, c.text);
            (tr("Weather"), t, Act::Toggle(What::Weather))
        }
        Bit::Keyboard => {
            let q = r.center(r.w, 16.0);
            ui.p.fill(q, 4.0, c.text);
            ui.center(&st.keyboard, rect(q.x - 4.0, q.y - 0.5, q.w + 8.0, q.h), 11.0, 700, c.solid);
            (tr("Keyboard"), st.keyboard.clone(), Act::Keyboard)
        }
        Bit::Sound => {
            speaker(ui, r.center(20.0, 16.0), st.sound.volume, st.sound.muted, c.text);
            let v = if st.sound.muted { tr("Muted").to_string() } else { percent(st.sound.volume) };
            (tr("Sound"), v, Act::Toggle(What::Quick(Quick::Sound)))
        }
        Bit::Battery => {
            let Some(k) = st.battery else { return };
            ui.text(&charge(st), r, TEXT, 500, c.text);
            battery(ui, rect(r.right() - 27.0, r.cy() - 6.0, 27.0, 12.0), k.percent, k.plugged, &c);
            (tr("Battery"), charge(st), Act::Toggle(What::Quick(Quick::Power)))
        }
        Bit::Network => {
            let n = &st.net;
            if n.online && !n.wireless && !n.name.is_empty() {
                ui.p.icon(g::ETHERNET, r, 16.0, c.text);
            } else {
                wifi(ui, r.cx(), r.cy() + 6.2, if n.name.is_empty() { None } else { Some(n.bars) }, c.text);
            }
            let name = if n.name.is_empty() { tr("Not connected").into() } else { n.name.clone() };
            (tr("Network"), name, Act::Toggle(What::Quick(if n.wifi.is_some() { Quick::Wifi } else { Quick::Main })))
        }
        Bit::Search => {
            let (x, y) = (r.x + 6.8, r.cy() - 1.2);
            ui.p.arc(x, y, 5.0, 1.6, 0.0, 1.0, c.text);
            ui.p.line(&[(x + 3.9, y + 3.9), (x + 7.4, y + 7.4)], 1.9, c.text);
            (tr("Search"), String::new(), Act::Toggle(What::Start))
        }
        Bit::Control => {
            let (x, y) = (r.x, r.cy() - 7.8);
            ui.p.stroke(rect(x + 0.6, y + 0.4, 16.8, 6.8), 3.4, 1.3, c.text);
            ui.p.circle(x + 13.8, y + 3.8, 1.8, c.text);
            ui.p.fill(rect(x + 0.6, y + 8.6, 16.8, 7.0), 3.5, c.text);
            ui.p.circle(x + 4.2, y + 12.1, 2.1, c.solid);
            (tr("Control Center"), String::new(), Act::Toggle(What::Quick(Quick::Main)))
        }
        Bit::Date => {
            ui.text(&date(st, ui.ctx), rect(r.x, r.y, r.w + 2.0, r.h), TEXT, 500, c.text);
            (tr("Home"), long_date(st.today()), Act::Toggle(What::Home))
        }
    };
    let s = ui.spot(spot, label, 7.0, act);
    s.alt = Act::Open(What::Menu(Menu::Bar));
    s.tip = match b {
        Bit::Sound | Bit::Network => Some(detail.clone()),
        Bit::Search | Bit::Control => Some(label.into()),
        _ => None,
    };
    s.detail = detail;
}

/// A fan over a point. `None`: there is no connection.
fn wifi(ui: &Ui, x: f32, y: f32, bars: Option<u8>, col: Color) {
    let pale = col.alpha(0.3);
    let lit = |least: u8| if bars.is_some_and(|b| b >= least) { col } else { pale };
    let a = std::f32::consts::FRAC_PI_4;
    let mut fan = vec![(x, y)];
    fan.extend((0..=8).map(|i| {
        let t = -a + a * 2.0 * i as f32 / 8.0;
        (x + 3.6 * t.sin(), y - 3.6 * t.cos())
    }));
    ui.p.shape(&fan, 0.8, lit(0));
    ui.p.arc(x, y, 6.7, 1.9, -0.115, 0.115, lit(2));
    ui.p.arc(x, y, 10.2, 1.9, -0.115, 0.115, lit(3));
    if bars.is_none() {
        ui.p.line(&[(x - 6.5, y - 11.0), (x + 5.5, y + 1.0)], 1.6, col);
    }
}
fn speaker(ui: &Ui, r: Rect, volume: f32, muted: bool, col: Color) {
    let (x, y) = (r.x, r.cy());
    ui.p.shape(&[(x + 1.3, y - 2.1), (x + 4.0, y - 2.1), (x + 7.6, y - 5.0), (x + 7.6, y + 5.0), (x + 4.0, y + 2.1), (x + 1.3, y + 2.1)], 1.1, col);
    if muted {
        ui.p.line(&[(x + 11.0, y - 2.8), (x + 16.6, y + 2.8)], 1.5, col);
        return ui.p.line(&[(x + 11.0, y + 2.8), (x + 16.6, y - 2.8)], 1.5, col);
    }
    for (i, (radius, reach)) in [(3.6, 0.115), (6.9, 0.12), (10.2, 0.122)].into_iter().enumerate() {
        let on = volume > i as f32 / 3.0;
        ui.p.arc(x + 7.4, y, radius, 1.5, 0.25 - reach, 0.25 + reach, if on { col } else { col.alpha(0.3) });
    }
}
fn battery(ui: &Ui, r: Rect, percent: u8, plugged: bool, c: &Palette) {
    let body = rect(r.x, r.y, 24.0, r.h);
    ui.p.stroke(body, 3.8, 1.1, c.text.alpha(0.45));
    ui.p.arc(body.right() + 0.3, r.cy(), 1.5, 1.6, 0.08, 0.42, c.text.alpha(0.5));
    let room = body.inset(2.0, 2.0);
    let col = if plugged { c.good } else if percent <= 10 { c.bad } else { c.text };
    ui.p.fill(rect(room.x, room.y, (room.w * percent.min(100) as f32 / 100.0).max(2.0), room.h), 2.2, col);
    if plugged {
        ui.p.icon(g::BOLT, body, 9.0, c.text);
    }
}
/// The weather in one colour, like everything beside it.
fn sky(ui: &Ui, x: f32, y: f32, s: Sky, day: bool, c: &Palette) {
    let col = c.text;
    let sun = |x: f32, y: f32, k: f32| {
        ui.p.circle(x, y, 3.6 * k, col);
        for i in 0..8 {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            ui.p.line(&[(x + 5.9 * k * s, y - 5.9 * k * c), (x + 7.3 * k * s, y - 7.3 * k * c)], 1.5 * k, col);
        }
    };
    let cloud = |x: f32, y: f32, more: f32, col: Color| {
        ui.p.circle(x - 3.6, y + 1.2, 3.1 + more, col);
        ui.p.circle(x + 0.6, y - 1.0, 4.5 + more, col);
        ui.p.circle(x + 4.7, y + 1.4, 2.9 + more, col);
        ui.p.fill(rect(x - 3.8 - more, y + 0.5 - more, 8.7 + 2.0 * more, 3.8 + 2.0 * more), 1.5, col);
    };
    match (s, day) {
        (Sky::Clear, true) => sun(x, y, 1.0),
        (Sky::Clear, false) => ui.p.icon(g::MOON, rect(x - 9.0, y - 9.0, 18.0, 18.0), 14.0, col),
        (Sky::Partly, true) => {
            sun(x + 3.0, y - 2.6, 0.78);
            cloud(x - 1.4, y + 2.2, 1.3, c.solid);
            cloud(x - 1.4, y + 2.2, 0.0, col);
        }
        (Sky::Partly | Sky::Cloudy, _) => cloud(x, y, 0.0, col),
        (Sky::Fog, _) => {
            for (i, w) in [6.0, 7.5, 5.0].into_iter().enumerate() {
                ui.p.line(&[(x - w, y - 4.0 + i as f32 * 4.0), (x + w, y - 4.0 + i as f32 * 4.0)], 1.6, col);
            }
        }
        _ => {
            cloud(x, y - 2.6, 0.0, col);
            for dx in [-3.4, 0.4, 4.2] {
                match s {
                    Sky::Snow => ui.p.circle(x + dx, y + 5.6, 1.2, col),
                    Sky::Storm if dx == 0.4 => ui.p.line(&[(x + 1.6, y + 3.2), (x - 0.6, y + 5.6), (x + 1.4, y + 5.6), (x - 0.4, y + 8.0)], 1.3, col),
                    Sky::Storm => {}
                    _ => ui.p.line(&[(x + dx + 0.6, y + 3.9), (x + dx - 0.8, y + 7.0)], 1.4, col),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_comes_from_the_status_bar_hangs_below_it() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let (above, below, nothing) = (rect(1800.0, 2.0, 40.0, 22.0),rect(900.0, 1030.0, 40.0, 40.0), Rect::default());
        assert!(!holds(&st, above));
        st.cfg.bar.band = true;
        assert!(holds(&st, above) && !holds(&st, below) && !holds(&st, nothing));
    }
    #[test]
    fn touch_fits_the_bar_in_both_shapes() {
        use smooth_core::config::TouchShape;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.bar.band = true;
        for (shape, size) in [TouchShape::Notch, TouchShape::Island].into_iter().flat_map(|s| smooth_core::config::BandSize::ALL.iter().map(move |b| (s, *b))) {
            (st.cfg.notch.shape, st.cfg.bar.band_size) = (shape, size);
            let (top, h) = (notch::upper(&st), notch::size(&st, None).1);
            let below = height(&st) - (top + h);
            assert!(if shape == TouchShape::Island { top > 0.0 && top == below } else { top < 0.0 && below == 0.0 }, "{shape:?} {top} {h}");
            let f = notch::face(&st);
            assert!(f.height() + 2.0 * f.turn.1 <= h, "the eyes fit");
        }
        st.cfg.bar.band = false;
        assert_eq!((notch::upper(&st), notch::size(&st, None).1), (8.0, notch::REST_H), "as it was without the bar");
    }
    #[test]
    fn the_time_is_told_somewhere() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = |monitor| Ctx { title: TITLE, apps: 0, monitor, w: 1920.0, h: 1080.0 };
        (st.main, st.cfg.bar.band) = (1, true);
        st.now = smooth_core::date::Date::new(2026, 12, 29).at(22 * 60 + 13);
        let told = |st: &State, m| date(st, ctx(m)).contains("22:13");
        assert!(!told(&st, 1) && told(&st, 2), "the notch tells it on the main screen");
        st.cfg.notch.rest = Rest::Eyes;
        assert!(told(&st, 1));
        (st.cfg.notch.rest, st.cfg.notch.on) = (Rest::Both, false);
        assert!(told(&st, 1));
    }
}
