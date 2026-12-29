//! Draws any view into a file, without touching the screen: `smooth --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{Agents, Config, Corner, Island};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Sky, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::release::{Note, Release, Version};
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [plugged] [en|pl|ru|…] [scale=1.5] [wall=picture.jpg] [accent=#rrggbb] [corners=apps,pill,islands,panels,menus]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        gfx.shared.set_locale(smooth_core::i18n::tag());
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let mut st = demo(!has("light"), val("wall"), val("accent").and_then(Color::parse));
        for (k, r) in Corner::ALL.iter().zip(val("corners").unwrap_or("").split(',')) {
            if let Ok(r) = r.parse() {
                st.cfg.corners.set(*k, r);
            }
        }
        if let Some(s) = val("bar") {
            use smooth_core::config::Size;
            st.cfg.bar.size = Size::ALL.iter().copied().find(|x| format!("{x:?}").to_lowercase() == s).unwrap_or_default();
        }
        if let Some(b) = st.battery.as_mut().filter(|_| has("plugged")) {
            b.plugged = true;
        }
        let name = args.first().map_or("bar", |s| s.as_str());
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = demo(!has("light"), None, val("accent").and_then(Color::parse));
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                    let tint = smooth_core::color::accent(&p.rgba());
                    st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
                }
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        if name.starts_with("screen") {
            use smooth_core::config::TouchShape;
            let Some(sharp) = val("wall").and_then(|w| os::image::load(w, 4096).ok()) else {
                eprintln!("a screen needs a wallpaper: wall=picture.png");
                std::process::exit(2);
            };
            let mut soft = os::image::load(val("wall").unwrap_or(""), 480).unwrap_or_else(|_| sharp.clone());
            soft.blur(9);
            let (sharp, soft) = (Bitmap::new(sharp.w, sharp.h, sharp.bgra), Bitmap::new(soft.w, soft.h, soft.bgra));
            (st.cfg.bar.band, st.main, st.code, st.keyboard, st.attention) = (true, 1, None, "EN".into(), Default::default());
            (st.cfg.notch.shape, st.cfg.notch.glassy, st.cfg.bar.icon_size) = (if has("notch") { TouchShape::Notch } else { TouchShape::Island }, 0.9, 30.0);
            st.sound.volume = 0.8;
            let apps = [("Chrome", "Google Chrome"), ("Microsoft.VisualStudioCode", "Visual Studio Code"), ("Microsoft.Office.EXCEL.EXE.15", "Excel"), ("Microsoft.Office.WINWORD.EXE.15", "Word"), ("Microsoft.Windows.RemoteDesktop", "Remote Desktop")];
            for (id, app) in apps {
                st.apps.push(os::apps::App { id: id.into(), name: app.into(), ..Default::default() });
                st.tasks.push(Task { id: id.into(), windows: if id == "Chrome" { vec![900] } else { vec![] }, pinned: true });
            }
            st.tasks.retain(|t| t.id != "Notes");
            st.owner.insert(900, "Chrome".into());
            st.wins.push(os::wins::Win { hwnd: 900, title: "Trip to the hills".into(), aumid: "Chrome".into(), exe: String::new(), pid: 1, minimized: false, monitor: 1 });
            st.active = if name.contains("window") { 900 } else { 0 };
            st.taskbar_pins = st.tasks.iter().map(|t| t.id.clone()).take(12).collect();
            if name == "screen-notice" {
                st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: Instant::now() + Duration::from_secs(60), to: To::Sender });
            }
            if has("eyes") {
                st.track = None;
                st.cfg.notch.eye_look = smooth_core::config::EyeShape::Round;
                st.eyes = Some(smooth_compose::ink::Show { n: 2, mirror: false, long: 1, rage: false });
            }
            let out = args.get(1).cloned().unwrap_or("out.png".into());
            for _ in 0..2 {
                let (w, h, px) = desk(&gfx, &st, name, &sharp, &soft, scale)?;
                let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
                for k in wanted {
                    let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                    st.icons.borrow_mut().insert(k, i);
                }
                os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
            }
            return Ok(());
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let (w, h, px) = paint(&gfx, &st, &list, scale)?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" => return Some(vec![]),
        "dock" => {
            st.cfg.bar.dock = true;
            st.cfg.bar.order = vec![Island::Pill, Island::Memory, Island::Apps, Island::Status];
            st.main = 1;
            (st.code, st.track) = (None, None);
            return Some(vec![]);
        }
        "band" | "band-clock" | "band-eyes" | "band-pill" | "band-pill-eyes" => {
            if name.contains("pill") {
                st.cfg.notch.shape = smooth_core::config::TouchShape::Island;
            }
            (st.cfg.bar.band, st.main, st.code, st.keyboard) = (true, 1, None, "VI".into());
            st.attention = Default::default();
            if !matches!(name, "band" | "band-pill") {
                st.track = None;
            }
            if name.ends_with("eyes") {
                st.cfg.notch.eye_look = smooth_core::config::EyeShape::Round;
                st.eyes = Some(smooth_compose::ink::Show { n: 2, mirror: false, long: 1, rage: false });
            }
            What::Band
        }
        "home" => What::Home,
        "month" => {
            st.month = true;
            st.tab = Tab::Todo;
            What::Home
        }
        "notes" => {
            st.tab = Tab::Notes;
            What::Home
        }
        "start" => What::Start,
        "search" => {
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "no");
            What::Start
        }
        "code" => What::Code,
        "update" | "updating" | "updated" | "stuck" => {
            st.update = new_version(name != "updated");
            match name {
                "updating" => st.update.stage = Stage::Fetching(0.46),
                "stuck" => st.update.stage = Stage::Failed(tr("What arrived is not what was published").into()),
                _ => {}
            }
            What::Update
        }
        "clips" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" => {
            copy(st);
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            match name {
                "shot" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "about" => {
            st.update = new_version(true);
            What::Settings(Page::About)
        }
        "newer" => {
            st.update = new_version(true);
            What::Home
        }
        "switcher" => What::Switcher,
        "notch" => What::Notch(None),
        "notch-clock" => {
            st.track = None;
            What::Notch(None)
        }
        "notch-island" => {
            st.cfg.notch.shape = smooth_core::config::TouchShape::Island;
            What::Notch(None)
        }
        "notch-island-open" => {
            st.cfg.notch.shape = smooth_core::config::TouchShape::Island;
            What::Notch(Some(Nook::Home))
        }
        "notch-eyes" | "notch-rage" | "notch-left" | "notch-right" | "notch-round" | "notch-tall" | "notch-dots" => {
            use smooth_core::config::EyeShape as E;
            st.track = None;
            st.cfg.notch.eye_look = [("notch-tall", E::Tall), ("notch-dots", E::Dots), ("notch-round", E::Round)].into_iter().find(|x| x.0 == name).map_or(E::Angry, |x| x.1);
            st.eyes = Some(smooth_compose::ink::Show { n: ["notch-eyes", "notch-left"].iter().position(|n| *n == name).unwrap_or(2) as u32, mirror: false, long: 1, rage: name == "notch-rage" });
            What::Notch(None)
        }
        "notch-hello" | "notch-greeting" => {
            st.hello = Some(Instant::now() + Duration::from_secs(60));
            if name == "notch-greeting" {
                (st.cfg.notch.hello_text, st.cfg.notch.hello_ink) = (std::env::var("SMOOTH_SAY").unwrap_or_else(|_| "Xin chào Tuấn".into()), smooth_core::config::HelloInk::Rainbow);
            }
            What::Notch(None)
        }
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "quick" => What::Quick(Quick::Main),
        "tray-quick" | "tray-pins" | "tray-bar" => {
            for (id, label) in [
                ("Microsoft.Windows.Explorer", "Explorer"),
                (r"C:\Windows\System32\notepad.exe", "Notepad"),
                (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
                ("MSEdge", "Microsoft Edge"),
                (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
                (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
            ] {
                let Some(p) = crate::icons::load(id, None) else { continue };
                let i = st.tray.len();
                st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
                let mut icon = os::tray::Icon::default();
                icon.tip = label.into();
                icon.pin_key = id.into();
                icon.image = Some(Arc::new(p));
                st.tray.push(icon);
                if matches!(i, 0 | 2 | 3) {
                    st.cfg.bar.toggle_tray_pin(id);
                }
            }
            match name {
                "tray-bar" => {
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-quick" => What::Quick(Quick::Main),
                _ => What::Quick(Quick::Tray),
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "mixer" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "sound" => What::Quick(Quick::Sound),
        "power" => What::Quick(Quick::Power),
        "weather" => What::Weather,
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-power" => What::Menu(Menu::Power),
        "menu-language" => What::Menu(Menu::Language),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "tip" => What::Tip("Visual Studio Code".into()),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        _ => match name.split_once('-') {
            Some(("settings", p)) => What::Settings(page(p)?),
            Some(("notch", p)) => What::Notch(Some(match p {
                "work" => {
                    st.cfg.notch.work = true;
                    Nook::Home
                }
                "power" => {
                    st.nook_power = true;
                    Nook::Control
                }
                "town" => {
                    st.field = Some(Field::Town);
                    st.drafts.insert(Field::Town, TextBox::new("Han"));
                    let town = |n: &str, r: &str| Town { name: n.into(), region: r.into(), lat: 0.0, lon: 0.0 };
                    st.towns = vec![town("Hanoi", "Hanoi, Vietnam"), town("Hanover", "Lower Saxony, Germany")];
                    Nook::Weather
                }
                "found" => {
                    st.drafts.insert(Field::Search, TextBox::new("no"));
                    st.results = crate::search::results(st, "no");
                    Nook::Search
                }
                "month" => {
                    st.screen_span = 2;
                    Nook::Screen
                }
                "clips" => {
                    copy(st);
                    st.clips = st.stash.find("", st.sort);
                    Nook::Clips
                }
                p => Nook::ALL.into_iter().find(|n| format!("{n:?}").to_lowercase() == p)?,
            })),
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("pill", mode)) => {
                if mode != "music" {
                    st.track = None;
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "two" => {
                        st.cfg.alerts.ticker = false;
                        st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender })
                    }
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender }),
                    "agent" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Question)]),
                    "agents" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Working), agent("Release notes", Phase::Working)]),
                    "code" => {}
                    "volume" => st.volume_until = Some(soon),
                    "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true }),
                    _ => {}
                }
                st.cfg.alerts.agents = Agents::All;
                if mode != "code" {
                    st.code = None;
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t }),
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                st.results = crate::search::results(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { title: crate::ui::TITLE, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx, None).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.out;
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::corner(&st, &what, r.h), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

fn new_version(newer: bool) -> Update {
    let own = Version::own();
    let item = |t: &str| Note::Item(t.into());
    let notes = vec![
        Note::Head("New".into()),
        item("Smooth updates itself: the pill tells when there is a new version, one click brings it."),
        item("Windows can be moved to another screen by dragging their preview."),
        Note::Head("Better".into()),
        item("Alt+Tab lays windows out wider than tall."),
        item("Notifications show the picture of whoever wrote."),
    ];
    let version = if newer { Version(own.0, own.1 + 1, 0) } else { own };
    let release = Release { version, notes, url: String::new(), api: String::new(), size: 1, sum: String::new(), page: String::new() };
    Update { release: Some(release), stage: Stage::Rest, looked: Some(Date::new(2026, 5, 14).at(16 * 60)) }
}

fn agent(title: &str, phase: Phase) -> Agent {
    Agent { id: title.into(), title: title.into(), project: "Notes".into(), run: String::new(), phase }
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32) {
    for i in (1..=14).rev().filter(|_| st.cfg.look.shadow) {
        let g = i as f32 * 1.6;
        p.fill(rect(r.x - g, r.y - g + 5.0, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha(if st.pal.dark { 0.018 } else { 0.007 }));
    }
    p.fill_gradient(r, radius, &[(0.0, st.pal.tint.0), (1.0, st.pal.tint.1)], false);
    p.stroke(r, radius, 1.0, st.pal.rim);
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect) -> Out {
    let mut out = Out::default();
    p.inner(r, |p| {
        let c = match w {
            What::Notch(_) => views::notch::palette(st),
            What::Band => views::band::palette(st),
            _ => st.pal,
        };
        let mut ui = Ui::new(p, st, ctx);
        ui.c = c;
        views::draw(&mut ui, w);
        out = ui.out;
        if let Some(f) = out.flow {
            // It lies below what is painted, so that has to be painted once more.
            p.rounded(rect(f.r.x, f.r.y, f.shown, f.r.h), f.round(), |p| p.inner(rect(f.r.x, f.r.y, f.r.w + f.long(), f.r.h), |p| f.paint(p)));
            let mut ui = Ui::new(p, st, ctx);
            ui.c = c;
            views::draw(&mut ui, w);
        }
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        for s in &out.sprites {
            draw_sprite(p, &st.pal, &s.draw, s.r);
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        if let Some(h) = &out.hello {
            match views::notch::line_of(&h.words) {
                Some(l) => p.pen(l, h.r, &h.cols),
                None => p.script(&h.words, h.r, &h.cols),
            }
        }
        if let Some((at, f, s)) = out.eyes {
            if s.rage {
                p.eyes(at, f, 0.6, (0.0, 0.0), 1.0);
            } else {
                // Number 0 looks ahead, the others down to one side.
                p.eyes(at, f, 1.0, [(0.0, 0.0), (-0.75, 0.6), (0.75, 0.6)][s.n as usize % 3], 0.0);
            }
        }
        if let Some((r, words)) = &out.ticker {
            let mut r = *r;
            for (t, s) in words {
                let w = p.measure(t, s.size, s.weight).ceil() + 2.0;
                p.text(t, r.cut_left(w.min(r.w)), *s);
            }
        }
        if let Some((r, t, s)) = &out.marquee {
            p.text(t, *r, *s);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            p.inner(rect(r.x, r.y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                ui.c = c;
                views::body(&mut ui, w);
                let o = ui.out;
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
    });
    out
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], scale: f32) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { title: crate::ui::TITLE, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    let (w, h) = match list.first() {
        None => (1920.0, 130.0),
        Some(What::Band) => (1920.0, 60.0),
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match &st.wallpaper {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                let all = if st.cfg.bar.docked() { layout::dock(st, sh, &mut ctx) } else { layout::islands(st, sh, &mut ctx, None) };
                for (i, r) in all {
                    let r = r.offset(0.0, h - ctx.h);
                    let what = What::Island(i);
                    glass(p, st, r, views::corner(st, &what, r.h));
                    view(p, st, ctx, &what, r);
                }
            }
            Some(x) => {
                let r = rect(40.0, 40.0, w - 80.0, h - 80.0);
                if *x == What::Band {
                    // The whole edge, with the notch on it.
                    let r = views::band::place(st, ctx);
                    let c = views::band::palette(st);
                    p.fill_gradient(r, 0.0, &[(0.0, c.tint.0), (1.0, c.tint.1)], false);
                    view(p, st, ctx, x, r);
                    let n = What::Notch(None);
                    let (w, h) = views::size(st, sh, ctx, &n);
                    let r = rect(views::notch::middle(st, ctx.w) - w / 2.0, views::notch::upper(st), w, h);
                    p.fill(r, views::corner(st, &n, r.h), views::notch::BASE.alpha(st.cfg.notch.glassy));
                    view(p, st, ctx, &n, r);
                    return;
                }
                if matches!(x, What::Notch(_)) {
                    // It hangs from the edge, or a little below it.
                    let r = r.offset(0.0, views::notch::upper(st) - 40.0);
                    p.fill(r, views::corner(st, x, r.h), views::notch::BASE.alpha(st.cfg.notch.glassy));
                    view(p, st, ctx, x, r);
                    return;
                }
                glass(p, st, r, views::corner(st, x, r.h));
                view(p, st, ctx, x, r);
            }
        }
    })?;
    Ok((pw, ph, px))
}

/// A whole screen: the wallpaper, maybe a window, both bars and what is open: `screen-touch out.png wall=picture.png`.
fn desk(gfx: &Rc<Gfx>, st: &State, name: &str, sharp: &Bitmap, soft: &Bitmap, scale: f32) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { title: crate::ui::TITLE, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    let (pw, ph) = ((ctx.w * scale) as u32, (ctx.h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        let all = p.area();
        p.image(sharp, all, 0.0, 1.0);
        let glass = |p: &mut Painter, c: &Palette, r: Rect, q: f32, solid: f32| {
            p.rounded(r, q, |p| {
                p.image(soft, all, 0.0, 1.0);
                p.fill_gradient(r, 0.0, &[(0.0, c.tint.0.alpha(c.tint.0.a * solid)), (1.0, c.tint.1.alpha(c.tint.1.a * solid))], false);
            });
            if c.rim.a > 0.0 {
                p.stroke(r, q, 1.0, c.rim);
            }
        };
        let docked = layout::dock(st, sh, &mut ctx);
        if name.contains("window") {
            let top = views::band::height(st);
            browser(p, rect(0.0, top, ctx.w, docked[0].1.y - 8.0 - top), st.pal.dark);
        }
        let band = views::band::place(st, ctx);
        let c = views::band::palette(st);
        glass(p, &c, band, 0.0, 1.0);
        let spots = view(p, st, ctx, &What::Band, band).spots;
        for (i, r) in &docked {
            let what = What::Island(*i);
            glass(p, &st.pal, *r, views::corner(st, &what, r.h), 1.0);
            view(p, st, ctx, &what, *r);
        }
        let open = name.ends_with("touch").then_some(Nook::Home);
        let n = What::Notch(open);
        let (w, h) = views::size(st, sh, ctx, &n);
        let r = rect((views::notch::middle(st, ctx.w) - w / 2.0).round(), views::notch::upper(st), w, h);
        glass(p, &views::notch::palette(st), r, views::corner(st, &n, r.h), st.cfg.notch.glassy);
        view(p, st, ctx, &n, r);
        let what = match name {
            "screen-quick" => What::Quick(Quick::Main),
            "screen-start" => What::Start,
            _ => return,
        };
        // Below the button that opens it.
        let from = spots.iter().find(|s| matches!(&s.act, Act::Toggle(w) if *w == what)).map_or(band, |s| s.r.offset(band.x, band.y));
        let r = layout::below(st, ctx, from, views::size(st, sh, ctx, &what));
        glass(p, &st.pal, r, views::corner(st, &what, r.h), 1.0);
        view(p, st, ctx, &what, r);
    })?;
    Ok((pw, ph, px))
}
/// A window that fills what the bars leave, with tabs up to its edge.
fn browser(p: &mut Painter, r: Rect, dark: bool) {
    let pick = |a: u32, b: u32| rgb(if dark { a } else { b });
    let (frame, page, line, text, dim) = (pick(0x1b1d22, 0xdfe4ec), pick(0x26282e, 0xffffff), pick(0x3a3d45, 0xe8ebf0), pick(0xe8eaee, 0x20242b), pick(0x9a9fa9, 0x7d8490));
    p.fill(r, 0.0, page);
    p.fill(rect(r.x, r.y, r.w, 42.0), 0.0, frame);
    let word = |p: &Painter, s: &str, a: Rect, size: f32, bold: u16, c: Color| p.text(s, a, Ui::style(size, bold, c, smooth_compose::Align::Left));
    for (i, name) in ["Trip to the hills", "Weather map", "Packing list", "Train times", "Photos", "Recipes"].into_iter().enumerate() {
        let t = rect(12.0 + i as f32 * 244.0, r.y + 7.0, 238.0, 35.0);
        if i == 0 {
            p.fill(rect(t.x, t.y, t.w, t.h + 12.0), 10.0, page);
        }
        p.circle(t.x + 20.0, t.cy(), 6.0, [0x4d9de0, 0xf2a541, 0x5bb98c, 0xe15554, 0x9b7ede, 0xe0709b].map(rgb)[i]);
        word(p, name, rect(t.x + 36.0, t.y, 160.0, t.h), 12.5, if i == 0 { 600 } else { 400 }, if i == 0 { text } else { dim });
        p.icon(g::CLOSE, rect(t.right() - 30.0, t.y, 20.0, t.h), 9.0, dim);
    }
    p.fill(rect(r.x, r.y + 42.0, r.w, 50.0), 0.0, page);
    for (i, gl) in ['\u{E72B}', '\u{E72A}', '\u{E72C}'].into_iter().enumerate() {
        p.icon(gl, rect(18.0 + i as f32 * 36.0, r.y + 42.0, 24.0, 50.0), 14.0, dim);
    }
    p.fill(rect(140.0, r.y + 50.0, r.w - 200.0, 34.0), 17.0, line);
    word(p, "example.org/trips/hills", rect(160.0, r.y + 50.0, 400.0, 34.0), 12.5, 400, text);
    p.fill(rect(r.x, r.y + 92.0, r.w, 1.0), 0.0, line);
    let (x, y) = (r.x + 300.0, r.y + 150.0);
    word(p, "Trip to the hills", rect(x, y, 900.0, 56.0), 40.0, 700, text);
    word(p, "Three days, two huts and one long ridge", rect(x, y + 58.0, 900.0, 30.0), 17.0, 400, dim);
    for (i, w) in [1240.0, 1310.0, 1180.0, 860.0].into_iter().enumerate() {
        p.fill(rect(x, y + 116.0 + i as f32 * 28.0, w, 12.0), 6.0, line);
    }
    for (i, (a, b)) in [(0x7fb7e6, 0x3f6fb0), (0xf6c177, 0xd9774f), (0x8fd3b6, 0x3c8f86)].into_iter().enumerate() {
        let c = rect(x + i as f32 * 446.0, y + 256.0, 420.0, 250.0);
        p.fill_gradient(c, 18.0, &[(0.0, rgb(a)), (1.0, rgb(b))], false);
        word(p, ["The first hut", "The ridge", "Down to the lake"][i], rect(c.x + 4.0, c.bottom() + 12.0, 380.0, 26.0), 16.0, 600, text);
        p.fill(rect(c.x + 4.0, c.bottom() + 48.0, 330.0, 10.0), 5.0, line);
        p.fill(rect(c.x + 4.0, c.bottom() + 70.0, 260.0, 10.0), 5.0, line);
    }
}

/// A made-up day, so that every view has something to show.
fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.general.name = "Ada".into();
    cfg.bar.order = vec![Island::Wallpaper, Island::Github, Island::Cpu, Island::Memory, Island::Status, Island::Pill, Island::Apps, Island::Ai, Island::Disk, Island::ShowDesktop];
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    st.hibernates = true;
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
    }
    if let Some(mut p) = picture {
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
            }
            None => {
                st.accent = smooth_core::color::accent(&p.rgba()).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.wallpaper = Some(Bitmap::new(p.w, p.h, p.bgra));
    }
    st.pal = Palette::new(dark, st.accent, st.cfg.look.tint);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.active = 21;
    st.attention.lit(61, "", Instant::now());
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            let d = ((x as f32 - 60.0).hypot(y as f32 - 38.0) / 26.0).min(1.0);
            cover.extend_from_slice(&[(150.0 - 70.0 * d) as u8, (120.0 + 60.0 * (1.0 - d)) as u8, (240.0 - 60.0 * d - y as f32 * 0.6) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    st.track = Some(os::media::Track {
        app: "MSEdge".into(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: true,
        sources: 2,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: &str, connected, battery| os::net::Bluetooth { container: n.len() as u128, name: n.into(), audio: n != "Keyboard", connected, battery, ..Default::default() };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        barred: false, blocked: false,
        failed: Some("Harbour Guest".into()),
        devices: vec![bt("Headphones", true, Some(80)), bt("Desk speaker", false, None), bt("Keyboard", false, None)],
    };
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7 }];
    st.mode = Some(os::power::Mode::Balanced);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    st.stats = os::stats::Stats { cpu: 0.41, mem_used: 27 * GB, mem_total: 32 * GB, disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)], down: 1.4e6, up: 9.2e4 };
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20 })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        link: None,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    let pad = |t: &str, ago| smooth_core::store::Pad { text: t.into(), at: os::util::now() - ago };
    st.pads = vec![pad("Trip to the hills\n\nTickets: coach B, seats 14 and 15\nTake: torch, rain jacket, charger\n\nAsk Mira about the guest house", 130), pad("Shopping", 4000), pad("Books to read", 90000)];
    st.drafts.insert(Field::Pad, TextBox::new(&st.pads[0].text));
    st.past = (0..40).map(|i| (0.8 + 0.03 * (i as f32 * 0.3).sin(), 0.25 + 0.2 * (i as f32 * 0.9).sin())).collect();
    st.todos = [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| Todo { text: t.0.into(), done: t.1, day }).collect();
    let ev = |t: &str, place: &str, d: i64, m: i64, len: i64| Event { title: t.into(), place: place.into(), start: day.add(d).at(m), end: day.add(d).at(m + len), all_day: false };
    st.events = vec![ev("Design review", "Small room", 0, 990, 45), ev("Dinner with Ola", "", 0, 1140, 90), ev("Dentist", "", 2, 600, 30), ev("Release day", "", 4, 540, 60)];
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24).map(|i| (((16 + i) % 24) as u8, 17.0 - i as f32 * 0.4, if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, i as f32 * 7.0 % 60.0)).collect(),
        days: (0..7).map(|i| (day.add(i), 6.0 + i as f32, 15.0 + (i % 3) as f32 * 2.0, [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3])).collect(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, spare: 0 };
    st.accounts = vec![
        plan("claude", "Claude", "Claude", vec![win("", 58.0, 7200, 18000), win("", 34.0, 4 * 86400, 7 * 86400)], 0),
        plan("codex", "Codex", "Codex", vec![win("", 81.0, 9000, 18000), win("", 61.0, 2 * 86400, 7 * 86400)], 4000),
    ];
    st.found = crate::jobs::Found { t3: Some(2), claude: true, ..Default::default() };
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("notepad.exe".into(), r"C:\Windows\notepad.exe".into()), ("win.ini".into(), r"C:\Windows\win.ini".into())];
    st.wallpapers = os::wallpaper::choices(12);
    st.towns = vec![];
    for (i, ml) in [900, 0, 1500, 1200, 2100, 1300, 1600, 800].into_iter().enumerate().filter(|x| x.1 > 0) {
        st.water.drink(day.add(i as i64 - 7), ml);
    }
    st.water.drink(day, 400);
    st
}
