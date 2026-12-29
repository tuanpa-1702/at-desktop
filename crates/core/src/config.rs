//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// The eyes on Touch.
    EyeShape { Angry, Round, Tall, Dots }
);
choice!(
    /// How Touch sits at the top: a part of the edge, or a pill below it.
    TouchShape { Notch, Island }
);
choice!(
    /// What Touch shows while nothing else is there.
    Rest { Both, Clock, Eyes }
);
choice!(EyeSize { Large, Normal, Huge });
choice!(EyeInk { White, Red, Accent });
choice!(EyeStay { Normal, Short, Long });
choice!(EyePace { Normal, Calm, Lively });
choice!(HelloInk { White, Rainbow, Accent });
choice!(HelloPace { Normal, Slow, Fast });
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(
    /// How high the status bar is, and with it everything on it.
    BandSize { Normal, Small, Large }
);
impl BandSize {
    pub fn height(self) -> f32 {
        match self {
            BandSize::Small => 22.0,
            BandSize::Normal => 26.0,
            BandSize::Large => 32.0,
        }
    }
}
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

choice!(
    /// What has corners of its own to be set.
    Corner { Apps, Pill, Islands, Panels, Menus }
);

impl Corner {
    /// The roundest it gets, in units of the interface. An island is a full pill well before that.
    pub fn most(self) -> f32 {
        match self {
            Corner::Panels => 36.0,
            _ => 24.0,
        }
    }
}

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub corners: Corners,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub notch: Notch,
}

/// The black island at the top edge of the main screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notch {
    pub on: bool,
    /// Opens when it is pointed at; otherwise with a click.
    pub hover: bool,
    /// Where its middle is along the edge, 0–1.
    pub at: f32,
    pub shape: TouchShape,
    /// How much of its colour is left over the blurred wallpaper, closed and open.
    pub glassy: f32,
    /// The first page shows work instead of the day.
    pub work: bool,
    pub water_goal: u32,
    pub glass: u32,
    /// Say something after an hour without a drink.
    pub remind: bool,
    /// The day beside the time.
    pub date: bool,
    /// The pages left out, by their names in small letters.
    pub hidden: Vec<String>,
    /// The clock, eyes, or the two in turns, while nothing else is there.
    pub rest: Rest,
    pub eye_look: EyeShape,
    pub eye_size: EyeSize,
    pub eye_ink: EyeInk,
    /// How often they come, and for how long.
    pub eye_pace: EyePace,
    pub eye_stay: EyeStay,
    /// They narrow and turn red for a moment.
    pub eye_rage: bool,
    /// They look at the pointer when it moves.
    pub eye_follow: bool,
    /// The head turns with them.
    pub eye_turn: bool,
    /// A word that writes itself after unlocking.
    pub hello: bool,
    pub hello_text: String,
    pub hello_ink: HelloInk,
    pub hello_pace: HelloPace,
    /// 1 is the usual size.
    pub hello_size: f32,
}
impl Notch {
    /// Below that white words could not be read over a white picture.
    pub const GLASSIEST: f32 = 0.5;
    pub const HELLO: &'static str = "hello";
    /// What a day and a glass can have, in millilitres.
    pub const GOALS: std::ops::RangeInclusive<u32> = 300..=10_000;
    pub const GLASSES: std::ops::RangeInclusive<u32> = 10..=3000;
    pub const HELLO_MIN: f32 = 0.5;
    pub const HELLO_MAX: f32 = 1.6;
}
impl Default for Notch {
    fn default() -> Self {
        Self { on: true, hover: true, at: 0.5, shape: TouchShape::Notch, glassy: 0.72, date: false, work: false, water_goal: 2000, glass: 200, remind: false, hidden: vec![], rest: Rest::Both, eye_look: EyeShape::Angry, eye_size: EyeSize::Large, eye_ink: EyeInk::White, eye_pace: EyePace::Normal, eye_stay: EyeStay::Normal, eye_rage: true, eye_follow: true, eye_turn: true, hello: true, hello_text: Notch::HELLO.into(), hello_ink: HelloInk::White, hello_pace: HelloPace::Normal, hello_size: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    /// Glass throws a shadow on what is below it.
    pub shadow: bool,
}

/// Corner radii of the glass, in units of the interface. 0 is square.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Corners {
    pub apps: f32,
    pub pill: f32,
    /// Every island but the two above.
    pub islands: f32,
    pub panels: f32,
    pub menus: f32,
}

impl Corners {
    pub fn get(&self, c: Corner) -> f32 {
        match c {
            Corner::Apps => self.apps,
            Corner::Pill => self.pill,
            Corner::Islands => self.islands,
            Corner::Panels => self.panels,
            Corner::Menus => self.menus,
        }
    }
    pub fn set(&mut self, c: Corner, to: f32) {
        let to = if to.is_finite() { to.clamp(0.0, c.most()).round() } else { Corners::default().get(c) };
        *match c {
            Corner::Apps => &mut self.apps,
            Corner::Pill => &mut self.pill,
            Corner::Islands => &mut self.islands,
            Corner::Panels => &mut self.panels,
            Corner::Menus => &mut self.menus,
        } = to;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// How high the bar is, with everything on it. The status bar at the top has a size of its own.
    pub size: Size,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// One background from edge to edge, with lines between the parts instead of islands.
    pub full_width: bool,
    /// The apps in the middle, everything else in the corners. Not together with a full bar.
    pub dock: bool,
    /// Beside a dock: the pill while it has nothing to tell, and the clock with the status.
    pub greeting: bool,
    pub status: bool,
    /// The status in a bar of its own at the top, as on a Mac. Below there are only the apps.
    pub band: bool,
    pub band_size: BandSize,
    /// Like the tint of the other glass, 0.3-0.95.
    pub band_tint: f32,
    /// What is left out of it, by the names in `BAND`.
    pub band_hidden: Vec<String>,
    /// How much of a full bar each part takes, 0-1, once a line was moved.
    pub shares: BTreeMap<Island, f32>,
    /// The same on the other screens, which show fewer apps.
    pub side_shares: BTreeMap<Island, f32>,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    /// Every app icon in a rounded square of the same size.
    pub tiles: bool,
    pub magnify: bool,
    /// How far the app under the pointer rises, in units of the interface.
    pub wave: f32,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// The pill shows what plays.
    pub music: bool,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const BAND: [&'static str; 8] = ["title", "weather", "keyboard", "sound", "battery", "network", "search", "date"];
    pub const BAND_TINT: f32 = 0.8;
    /// Is there a status bar at the top? A bar up there itself leaves no room for one.
    pub fn banded(&self) -> bool {
        self.band && self.edge == Edge::Bottom
    }
    pub fn on_band(&self, what: &str) -> bool {
        !self.band_hidden.iter().any(|h| h == what)
    }
    /// The shape of the bar, whatever is chosen for the time without a status bar.
    pub fn full(&self) -> bool {
        self.full_width && !self.banded()
    }
    pub fn docked(&self) -> bool {
        self.dock || self.banded()
    }
    /// A full bar has no islands that could grow.
    pub fn floats(&self) -> bool {
        self.floating_panels || self.full() || self.docked()
    }
    pub fn shares_on(&self, main: bool) -> &BTreeMap<Island, f32> {
        if main {
            &self.shares
        } else {
            &self.side_shares
        }
    }
    pub fn set_shares(&mut self, main: bool, all: impl IntoIterator<Item = (Island, f32)>) {
        if main { &mut self.shares } else { &mut self.side_shares }.extend(all);
    }
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const WAVE: f32 = 26.0;
    pub const WAVE_MIN: f32 = 4.0;
    pub const WAVE_MAX: f32 = 48.0;
    /// The room the wave needs above the apps.
    pub fn crest(&self) -> f32 {
        if self.magnify { self.wave } else { 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
    /// The banners of Windows stay away: its own "Do not disturb" is on while this runs.
    pub only_here: bool,
    /// One line that runs through the pill, instead of two in a taller one.
    pub ticker: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            shadow: false,
        }
    }
}
impl Default for Corners {
    fn default() -> Self {
        Self { apps: 24.0, pill: 24.0, islands: 24.0, panels: 28.0, menus: 18.0 }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            size: Size::Normal,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            full_width: false,
            dock: false,
            greeting: true,
            status: true,
            band: false,
            band_size: BandSize::Normal,
            band_tint: Bar::BAND_TINT,
            band_hidden: vec![],
            shares: BTreeMap::new(),
            side_shares: BTreeMap::new(),
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            tiles: true,
            magnify: true,
            wave: Bar::WAVE,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            music: true,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![], only_here: false, ticker: true }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            corners: section(&t, "corners"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            notch: section(&t, "notch"),
        };
        // Until 2.6.1 the eyes could only be switched off.
        let old = t.get("notch").and_then(toml::Value::as_table);
        if old.is_some_and(|n| !n.contains_key("rest") && n.get("eyes").and_then(toml::Value::as_bool) == Some(false)) {
            c.notch.rest = Rest::Clock;
        }
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.bar.dock &= !self.bar.full_width;
        self.bar.band_tint = if self.bar.band_tint.is_finite() { self.bar.band_tint.clamp(0.3, 0.95) } else { Bar::BAND_TINT };
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        self.bar.wave = if self.bar.wave.is_finite() { self.bar.wave.clamp(Bar::WAVE_MIN, Bar::WAVE_MAX).round() } else { Bar::WAVE };
        for shares in [&mut self.bar.shares, &mut self.bar.side_shares] {
            shares.retain(|_, s| (0.0..=1.0).contains(s));
        }
        for c in Corner::ALL {
            self.corners.set(*c, self.corners.get(*c));
        }
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.notch.at = if self.notch.at.is_finite() { self.notch.at.clamp(0.0, 1.0) } else { 0.5 };
        let g = &mut self.notch.glassy;
        *g = if g.is_finite() { g.clamp(Notch::GLASSIEST, 1.0) } else { Notch::default().glassy };
        let h = &mut self.notch.hello_size;
        *h = if h.is_finite() { h.clamp(Notch::HELLO_MIN, Notch::HELLO_MAX) } else { 1.0 };
        // Longer ones could not be read in that time.
        self.notch.hello_text = self.notch.hello_text.trim().chars().take(24).collect();
        if self.notch.hello_text.is_empty() {
            self.notch.hello_text = Notch::HELLO.into();
        }
        self.notch.water_goal = self.notch.water_goal.clamp(*Notch::GOALS.start(), *Notch::GOALS.end());
        self.notch.glass = self.notch.glass.clamp(*Notch::GLASSES.start(), *Notch::GLASSES.end());
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn the_wave_has_limits() {
        for (text, high) in [("", 26.0), ("wave = 40", 40.0), ("wave = 900.0", 48.0), ("wave = -3.0", 4.0), ("wave = nan", 26.0), ("wave = \"high\"", 26.0)] {
            assert_eq!(Config::parse(&format!("[bar]\n{text}\n")).bar.crest(), high, "{text}");
        }
        assert_eq!(Config::parse("[bar]\nmagnify = false\nwave = 40.0").bar.crest(), 0.0);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn corners_are_kept_and_clamped() {
        assert_eq!(Config::parse("[look]\ntint = 0.5\n").corners, Corners::default());
        let mut c = Config::parse("[corners]\napps = 6\npill = -3.0\nislands = 900.0\npanels = nan\nmenus = \"round\"\n");
        assert_eq!(c.corners, Corners { apps: 6.0, pill: 0.0, islands: 24.0, ..Corners::default() });
        for (i, k) in Corner::ALL.iter().enumerate() {
            c.corners.set(*k, i as f32 + 0.4);
            assert_eq!(c.corners.get(*k), i as f32);
        }
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn widths_of_a_full_bar_are_kept() {
        let mut c = Config::parse("[bar]\nfull_width = true\n[bar.shares]\napps = 0.5\nscreen-time = 7.0\npill = nan\n");
        assert_eq!(c.bar.shares, BTreeMap::from([(Island::Apps, 0.5)]));
        assert!(c.bar.floats() && !c.bar.floating_panels);
        assert!(!Config::parse("[bar]\nfull_width = true\ndock = true\n").bar.dock && Config::parse("[bar]\ndock = true\n").bar.floats());
        c.bar.set_shares(false, [(Island::ShowDesktop, 0.25)]);
        assert!(c.bar.shares_on(false).len() == 1 && !c.bar.shares_on(true).contains_key(&Island::ShowDesktop));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn a_status_bar_makes_the_bar_a_dock_and_forgets_nothing() {
        let shape = |s: &str| {
            let b = Config::parse(&format!("[bar]\nfull_width = true\n{s}\n")).bar;
            (b.banded(), b.full(), b.docked(), b.full_width)
        };
        assert_eq!(shape(""), (false, true, false, true));
        assert_eq!(shape("band = true"), (true, false, true, true));
        assert_eq!(shape("band = true\nedge = \"top\""), (false, true, false, true), "no room for it");
        let c = Config::parse("[bar]\nband = true\nband_tint = 7.0\nband_hidden = [\"weather\"]\n");
        assert!(c.bar.band_tint == 0.95 && !c.bar.on_band("weather") && c.bar.on_band("date") && c.bar.floats());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn the_notch_keeps_within_limits() {
        assert_eq!(Config::parse("").notch, Notch::default());
        let c = Config::parse("[notch]\non = false\nat = 7.0\nglass = 0\nwater_goal = 99999\nglassy = 0.0\nshape = \"island\"\n");
        assert_eq!(c.notch, Notch { on: false, at: 1.0, glassy: Notch::GLASSIEST, shape: TouchShape::Island, glass: 10, water_goal: 10_000, ..Notch::default() });
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let c = Config::parse("[notch]\nhello_text = \"  \"\neye_look = \"dots\"\nhello_size = 9.0\neye_pace = \"frantic\"\nhello_ink = \"rainbow\"\n").notch;
        assert_eq!((c.hello_text.as_str(), c.eye_look, c.eye_pace, c.hello_ink, c.hello_size), ("hello", EyeShape::Dots, EyePace::Normal, HelloInk::Rainbow, Notch::HELLO_MAX));
        assert_eq!(Config::parse(&format!("[notch]\nhello_text = \"{}\"\n", "ấ".repeat(60))).notch.hello_text.chars().count(), 24);
    }
    #[test]
    fn eyes_that_were_off_stay_off() {
        let rest = |s: &str| Config::parse(&format!("[notch]\n{s}\n")).notch.rest;
        assert_eq!([rest("eyes = false"), rest("eyes = true"), rest("rest = \"eyes\""), rest("eyes = false\nrest = \"both\"")], [Rest::Clock, Rest::Both, Rest::Eyes, Rest::Both]);
        let mut c = Config::default();
        c.notch.rest = Rest::Eyes;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
