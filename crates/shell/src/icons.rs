//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_core::{rect, Rect};
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, wins};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| ext == "exe" && !apps::has_icon(key)).and_then(wins::icon);
    own.or_else(|| apps::icon(key, SIZE.load(Relaxed))).or_else(|| apps::sender_icon(key))
}

/// What there is to see in an icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Art {
    /// Where the drawing is, in pixels.
    pub at: Rect,
    /// It fills a square, maybe one with rounded corners.
    pub square: bool,
    /// So light that it would be lost on a white ground.
    pub pale: bool,
}

/// Look at the premultiplied BGRA pixels of an icon.
pub fn art(w: u32, h: u32, bgra: &[u8]) -> Art {
    let (w, h) = (w as usize, h as usize);
    // The box around everything that is at least this opaque: left, top, right, bottom.
    let bounds = |least: u8| {
        let mut b = (w, h, 0, 0);
        for (i, p) in bgra.as_chunks::<4>().0.iter().enumerate().filter(|(_, p)| p[3] >= least) {
            let (x, y, _) = (i % w, i / w, p);
            b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
        }
        (b.2 > b.0).then_some(b)
    };
    let boxed = |b: (usize, usize, usize, usize)| rect(b.0 as f32, b.1 as f32, (b.2 - b.0) as f32, (b.3 - b.1) as f32);
    let Some(all) = bounds(12) else { return Art { at: rect(0.0, 0.0, w as f32, h as f32), square: false, pale: false } };
    let (mut solid, mut light) = (0u32, 0.0);
    for p in bgra.as_chunks::<4>().0.iter().filter(|p| p[3] >= 160) {
        solid += 1;
        light += (0.114 * p[0] as f32 + 0.587 * p[1] as f32 + 0.299 * p[2] as f32) / p[3] as f32;
    }
    // Without a soft shadow it may have. A disc covers 79 % of its box, a square with round corners more than 90.
    let body = bounds(160).map(boxed);
    // The middle of each side is there as well: a sheet with a badge over its corner fills as much, but has a gap.
    let sides = |b: &Rect| {
        let there = |x: f32, y: f32| bgra.get((((b.y + b.h * y) as usize).min(h - 1) * w + ((b.x + b.w * x) as usize).min(w - 1)) * 4 + 3).is_some_and(|a| *a >= 160);
        (5..=15).map(|i| i as f32 / 20.0).all(|t| there(t, 0.05) && there(t, 0.95) && there(0.05, t) && there(0.95, t))
    };
    let square = body.filter(|b| (0.93..=1.075).contains(&(b.w / b.h)) && solid as f32 >= b.w * b.h * 0.88 && sides(b));
    Art { at: square.unwrap_or(boxed(all)), square: square.is_some(), pale: solid > 0 && light / solid as f32 > 0.86 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 40×40 icon, painted where `on` says so.
    fn icon(level: u8, on: impl Fn(f32, f32) -> bool) -> Art {
        let px: Vec<u8> = (0..1600).flat_map(|i| if on((i % 40) as f32 + 0.5, (i / 40) as f32 + 0.5) { [level, level, level, 255] } else { [0; 4] }).collect();
        art(40, 40, &px)
    }
    #[test]
    fn a_square_is_told_from_other_shapes() {
        // Rounded like the icons of a phone, with a margin around it.
        let round = |x: f32, y: f32| ((x - 20.0).abs() - 9.0).max(0.0).hypot(((y - 20.0).abs() - 9.0).max(0.0)) <= 7.0;
        assert_eq!(icon(90, round), Art { at: rect(4.0, 4.0, 32.0, 32.0), square: true, pale: false });
        assert!(!icon(90, |x, y| (x - 20.0).hypot(y - 20.0) <= 20.0).square, "a disc");
        assert!(!icon(90, |_, y| (8.0..32.0).contains(&y)).square, "a wide one");
        assert!(!icon(90, |x, y| x > y).square, "half of one");
        assert!(!icon(90, |x, y| x >= 4.0 || y > 20.0).square, "a sheet with a badge that sticks out");
        assert_eq!(icon(90, |_, _| false).at, rect(0.0, 0.0, 40.0, 40.0));
    }
    #[test]
    fn white_drawings_are_told_apart() {
        let ring = |x: f32, y: f32| (12.0..18.0).contains(&(x - 20.0).hypot(y - 20.0));
        assert!(icon(250, ring).pale && !icon(120, ring).pale);
    }
}
