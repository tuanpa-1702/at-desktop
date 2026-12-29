//! Where the islands of one screen go.
use crate::state::{Pill, State};
use crate::ui::Ctx;
use crate::views::{band, bar};
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fill, fit_apps, grow, row, Item, Part, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub fn strip(st: &State) -> f32 {
    bar::high(st) + MARGIN * 2.0 - 4.0
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (bar::ends(st), ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::slot(st), least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, GAP);
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, GAP);
        }
        room
    });
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::high(st) / 2.0 } else { MARGIN + bar::high(st) / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::high(st) } else { bar::high(st) };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::high(st),
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// The apps as a dock in the middle of the edge, what tells something in the left corner and the status in the right one.
/// Screens other than the main one have the dock and the status. Fills in `ctx.apps`.
pub fn dock(st: &State, sh: &Shared, ctx: &mut Ctx) -> Vec<(Island, Rect)> {
    let main = ctx.monitor == st.main;
    let item = |kind: Island| Item { kind, w: bar::size(st, sh, *ctx, kind).0 };
    let b = &st.cfg.bar;
    // What Touch tells anyway need not be told twice.
    let told = |p: Pill| p == Pill::Idle || st.has_nook(st.main) && matches!(p, Pill::Media | Pill::Timer);
    let shown = |i: &Island| match i {
        Island::Apps => false,
        // Beside a status bar at the top there are only the apps.
        Island::Pill if b.banded() => main && !told(st.pill()),
        _ if b.banded() => false,
        Island::Status => b.status,
        // Switched off, it still comes when there is something to tell.
        Island::Pill => main && (b.greeting || st.pill() != Pill::Idle),
        _ => main,
    };
    let (mut right, mut left): (Vec<_>, Vec<_>) =
        st.cfg.bar.order.iter().copied().filter(shown).map(item).filter(|i| i.w > 0.0).partition(|i| matches!(i.kind, Island::Status | Island::Tray | Island::ShowDesktop));
    // The button for the desktop belongs into the very corner.
    right.sort_by_key(|i| i.kind == Island::ShowDesktop);
    let n = st.tasks_on(ctx.monitor).len();
    let room = |a: &[Item<Island>], b: &[Item<Island>]| ctx.w - 2.0 * MARGIN - a.iter().chain(b).map(|i| i.w + GAP).sum::<f32>();
    let whole = bar::ends(st) + bar::slot(st) * n as f32;
    // Apps matter more than the widgets.
    while room(&left, &right) < whole {
        if let Some(k) = left.iter().rposition(|i| !i.kind.fixed()) {
            left.remove(k);
        } else if let Some(k) = right.iter().position(|i| !i.kind.fixed()) {
            right.remove(k);
        } else {
            break;
        }
    }
    ctx.apps = fit_apps(n, bar::slot(st), bar::ends(st), room(&left, &right));
    let w = bar::size(st, sh, *ctx, Island::Apps).0;
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let place = |(kind, x, w): (Island, f32, f32)| {
        let h = if kind == Island::Pill { bar::pill_height(st) } else { bar::high(st) };
        (kind, rect(x, if bottom { ctx.h - MARGIN - h } else { MARGIN }, w, h))
    };
    if b.banded() {
        // Without Start and without apps there is nothing to show. What there is to tell comes at the right
        // of the apps, and they make room for it: both together stay in the middle.
        let row = (n > 0).then_some((Island::Apps, w)).into_iter().chain(left.iter().map(|i| (i.kind, i.w)));
        let all: f32 = row.clone().map(|i| i.1 + GAP).sum::<f32>() - GAP;
        let from = ((ctx.w - all) / 2.0).max(MARGIN).round();
        return row.scan(from, |x, (kind, w)| Some((kind, std::mem::replace(x, *x + w + GAP), w))).map(place).collect();
    }
    let mut places: Vec<(Island, f32, f32)> = vec![];
    let mut x = MARGIN;
    for i in &left {
        places.push((i.kind, x, i.w));
        x += i.w + GAP;
    }
    let mut end = ctx.w - MARGIN;
    let mut corner = vec![];
    for i in right.iter().rev() {
        end -= i.w;
        corner.push((i.kind, end.floor(), i.w));
        end -= GAP;
    }
    places.push((Island::Apps, ((ctx.w - w) / 2.0).min(end - w).max(x).round(), w));
    places.extend(corner.into_iter().rev());
    places.into_iter().map(place).collect()
}

/// Where a bar from edge to edge lies.
pub fn band(st: &State, ctx: Ctx) -> Rect {
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - MARGIN - bar::high(st) } else { MARGIN };
    rect(0.0, y, ctx.w, bar::high(st))
}
/// The parts of such a bar, and the least each of them needs. Screens other than the main one show the apps, from the
/// left, and the clock and status at the right. Fills in `ctx.apps` and `ctx.title`.
pub fn across(st: &State, sh: &Shared, ctx: &mut Ctx) -> (Vec<(Island, Rect)>, Vec<f32>) {
    /// The shortest a title gets.
    const SHORT: f32 = 60.0;
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let n = st.tasks_on(ctx.monitor).len();
    let apps = |n: usize| bar::ends(st) + bar::slot(st) * n as f32;
    let with = |title: f32, i: Island| bar::size(st, sh, Ctx { title, ..*ctx }, i).0;
    let main = ctx.monitor == st.main;
    let mut parts: Vec<_> = order
        .iter()
        .filter(|i| main || matches!(i, Island::Apps | Island::Status))
        .map(|&kind| {
            let (least, all) = if kind == Island::Apps { (apps(n.min(3)), if main { apps(n) } else { ctx.w }) } else { (with(SHORT, kind), with(crate::ui::TITLE, kind)) };
            Part { kind, least, want: st.cfg.bar.shares_on(main).get(&kind).map_or(all, |s| s * ctx.w) }
        })
        .filter(|p| p.kind != Island::Tray || p.least > 0.0)
        .collect();
    // Too tight: the widgets furthest from the pill go first.
    while parts.iter().map(|p| p.least).sum::<f32>() > ctx.w {
        let far = |i: Island| order.iter().position(|o| *o == i).unwrap_or(mid).abs_diff(mid);
        let Some(out) = parts.iter().map(|p| p.kind).filter(|i| !i.fixed()).max_by_key(|i| far(*i)) else { break };
        parts.retain(|p| p.kind != out);
    }
    let placed = fill(&parts, ctx.w);
    for (p, part) in placed.iter().zip(&parts) {
        match p.kind {
            // A pixel lost to rounding must not cost an app.
            Island::Apps => ctx.apps = fit_apps(n, bar::slot(st), apps(0), p.w + 1.0),
            Island::Pill => ctx.title = SHORT + (p.w - part.least).max(0.0) / bar::zoom(st),
            _ => {}
        }
    }
    let b = band(st, *ctx);
    let place = |p: &Placed<Island>| {
        let h = if p.kind == Island::Pill { bar::pill_height(st) } else { b.h };
        (p.kind, rect(p.x, if st.cfg.bar.edge == Edge::Bottom { b.bottom() - h } else { b.y }, p.w, h))
    };
    (placed.iter().map(place).collect(), parts.iter().map(|p| p.least).collect())
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { st.cfg.bar.crest().max(16.0) } else { 10.0 };
    let inset = MARGIN + bar::pill_height(st) + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// Below the status bar at the top, for what was opened from there.
pub fn below(st: &State, ctx: Ctx, from: Rect, s: (f32, f32)) -> Rect {
    let y = band::height(st) + 7.0;
    let (w, h) = (s.0.min(ctx.w - 2.0 * MARGIN), s.1.min((ctx.h - y - MARGIN).max(1.0)));
    rect((from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN)), y, w, h)
}
/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::high(st);
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::high(st) - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if st.cfg.bar.banded() && y < band::height(st) {
        return below(st, ctx, rect(x + s.0 / 2.0 - 12.0, 0.0, 0.0, 0.0), s);
    }
    if if bottom { y > ctx.h - strip(st) } else { y < strip(st) } {
        return above(st, ctx, rect(x, if bottom { ctx.h - strip(st) } else { strip(st) }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { title: crate::ui::TITLE, apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn a_full_bar_goes_from_edge_to_edge() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (800.0, 600.0)] {
            let (mut ctx, mut st) = screen(w, h);
            let tight = |st: &State, ctx: &mut Ctx| {
                let (all, least) = across(st, &sh, ctx);
                assert_eq!((all[0].1.x, all.last().unwrap().1.right(), all.len()), (0.0, w, least.len()));
                assert!(all.windows(2).all(|p| p[0].1.right() == p[1].1.x), "{all:?}");
                all
            };
            tight(&st, &mut ctx);
            // The widths somebody chose are kept.
            st.cfg.bar.order = vec![Island::Apps, Island::Pill, Island::Status];
            st.cfg.bar.shares = [(Island::Apps, 0.3), (Island::Pill, 0.35), (Island::Status, 0.35)].into();
            let all = tight(&st, &mut ctx);
            if w > 1000.0 {
                assert!((all[1].1.w - w * 0.35).abs() <= 1.0, "{all:?}");
            }
        }
    }
    #[test]
    fn a_dock_is_in_the_middle_and_the_rest_in_the_corners() {
        let sh = shared();
        for (w, n) in [(1920.0, 6), (1536.0, 20), (1366.0, 9), (1080.0, 40), (800.0, 3)] {
            let (mut ctx, mut st) = screen(w, 900.0);
            st.cfg.bar.dock = true;
            st.cfg.bar.order.push(Island::ShowDesktop);
            st.tasks = (0..n).map(|i| smooth_core::tasks::Task { id: format!("app{i}"), windows: vec![], pinned: true }).collect();
            let all = dock(&st, &sh, &mut ctx);
            for must in [Island::Apps, Island::Pill, Island::Status] {
                assert_eq!(all.iter().filter(|i| i.0 == must).count(), 1, "{must:?} on {w}");
            }
            assert!(all.windows(2).all(|p| p[0].1.right() <= p[1].1.x), "{all:?}");
            assert!(all[0].1.x >= MARGIN && all.last().unwrap().1.right() <= w - MARGIN + 1.0, "{all:?}");
            let apps = all.iter().find(|i| i.0 == Island::Apps).unwrap().1;
            if n == 6 {
                assert!((apps.cx() - w / 2.0).abs() <= 1.0, "{apps:?}");
            }
            assert!(ctx.apps == n || ctx.apps < n && !all.iter().any(|i| !i.0.fixed()), "widgets go before apps: {} of {n} on {w}", ctx.apps);
            (st.cfg.bar.greeting, st.cfg.bar.status) = (false, false);
            let has = |st: &State, ctx: &mut Ctx, i| dock(st, &sh, ctx).iter().any(|p| p.0 == i);
            assert!(!has(&st, &mut ctx, Island::Pill) && !has(&st, &mut ctx, Island::Status) && has(&st, &mut ctx, Island::Apps));
            st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
            assert!(has(&st, &mut ctx, Island::Pill), "it comes for the volume");
            (st.main, ctx.monitor) = (1, 2);
            assert!(dock(&st, &sh, &mut ctx).iter().all(|i| matches!(i.0, Island::Apps | Island::Status)));
        }
    }
    #[test]
    fn beside_a_status_bar_there_are_only_the_apps() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        (st.cfg.bar.band, st.cfg.bar.full_width) = (true, true);
        let kinds = |st: &State, ctx: &mut Ctx| dock(st, &sh, ctx).iter().map(|i| i.0).collect::<Vec<_>>();
        assert!(kinds(&st, &mut ctx).is_empty(), "nothing without apps");
        st.tasks = (0..6).map(|i| smooth_core::tasks::Task { id: format!("app{i}"), windows: vec![], pinned: true }).collect();
        let all = dock(&st, &sh, &mut ctx);
        assert_eq!((all.len(), all[0].0, ctx.apps), (1, Island::Apps, 6));
        assert_eq!((all[0].1.w, all[0].1.cx()), (10.0 + 6.0 * bar::SLOT, 960.0));
        st.timer = Some(crate::state::Timer { total: 60, ends: std::time::Instant::now(), paused: None, focus: false });
        assert_eq!(kinds(&st, &mut ctx), [Island::Apps], "Touch tells it");
        st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        for n in [6, 60] {
            st.tasks = (0..n).map(|i| smooth_core::tasks::Task { id: format!("app{i}"), windows: vec![], pinned: true }).collect();
            let both = dock(&st, &sh, &mut ctx);
            assert_eq!(both.iter().map(|i| i.0).collect::<Vec<_>>(), [Island::Apps, Island::Pill], "it comes at the right");
            let (a, p) = (both[0].1, both[1].1);
            assert!(p.x == a.right() + GAP && ((a.x + p.right()) / 2.0 - 960.0).abs() <= 1.0, "both in the middle: {both:?}");
            assert!(a.x >= MARGIN && p.right() <= ctx.w - MARGIN && (n > 6 || a.x < all[0].1.x), "{both:?}");
        }
        // What hangs from it stays on the screen.
        for x in [0.0, 960.0, 1915.0] {
            for s in [(384.0, 500.0), (640.0, 2000.0)] {
                let r = below(&st, ctx, rect(x, 3.0, 20.0, 26.0), s);
                assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y > band::height(&st) && r.bottom() <= ctx.h - MARGIN, "{r:?}");
            }
        }
        assert!(at(&st, ctx, 60.0, 10.0, (200.0, 300.0)).y > band::height(&st));
    }
    #[test]
    fn every_size_of_the_bar_holds_together() {
        let sh = shared();
        let mut last = 0.0;
        for size in [smooth_core::config::Size::Small, smooth_core::config::Size::Normal, smooth_core::config::Size::Large, smooth_core::config::Size::Larger] {
            let (ctx, mut st) = screen(1920.0, 1080.0);
            st.cfg.bar.size = size;
            st.tasks = (0..12).map(|i| smooth_core::tasks::Task { id: format!("app{i}"), windows: vec![], pinned: true }).collect();
            let high = bar::high(&st);
            assert!(high > last && strip(&st) > high, "{size:?}");
            last = high;
            let whole = |all: &[(Island, Rect)]| {
                assert!(all.windows(2).all(|p| p[0].1.right() <= p[1].1.x + 0.1), "{size:?} {all:?}");
                assert!(all.iter().all(|i| i.1.h == high && i.1.x >= 0.0 && i.1.right() <= ctx.w + 0.1 && i.1.bottom() <= ctx.h), "{size:?} {all:?}");
            };
            let (mut a, mut b, mut c) = (ctx, ctx, ctx);
            whole(&islands(&st, &sh, &mut a, None));
            whole(&dock(&st, &sh, &mut b));
            whole(&across(&st, &sh, &mut c).0);
            // The status bar has a size of its own.
            let top = band::height(&st);
            st.cfg.bar.band = true;
            whole(&dock(&st, &sh, &mut ctx.clone()));
            assert_eq!((band::height(&st), ctx.h), (top, 1080.0));
        }
    }
    #[test]
    fn another_screen_shows_apps_and_status() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        (st.main, ctx.monitor) = (1, 2);
        let (all, least) = across(&st, &sh, &mut ctx);
        let mut kinds: Vec<_> = all.iter().map(|p| p.0).collect();
        kinds.sort();
        assert_eq!(kinds, [Island::Status, Island::Apps]);
        // The status takes no more than it needs, the apps have the rest.
        let i = all.iter().position(|p| p.0 == Island::Status).unwrap();
        assert!((all[i].1.w - least[i]).abs() <= 1.0, "{all:?}");
        assert_eq!(all[0].1.w + all[1].1.w, 1920.0);
    }
    #[test]
    fn islands_at_rest_are_equally_tall() {
        let sh = shared();
        let (mut ctx, mut st) = screen(3840.0, 1080.0);
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::Tray).collect();
        for edge in [Edge::Bottom, Edge::Top] {
            st.cfg.bar.edge = edge;
            let all = islands(&st, &sh, &mut ctx, None);
            assert!(all.len() > 5);
            assert!(all.iter().all(|(_, r)| (r.y, r.h) == (all[0].1.y, all[0].1.h)), "{all:?}");
        }
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
