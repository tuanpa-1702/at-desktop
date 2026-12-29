//! Things with some life in them: a word that writes itself, and a pair of eyes. The compositor moves both.
use crate::gfx::{Gfx, Layer};
use crate::glass::{go, span, ui_color};
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::Rect;
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::Graphics::Direct2D::{ID2D1Factory, ID2D1Geometry};
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl};
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// One line of a pen: where it begins, and curves with two handles and an end each.
pub struct Line {
    pub from: (f32, f32),
    pub curves: &'static [[f32; 6]],
    /// The box it was drawn in, and how thick the pen is there.
    pub size: (f32, f32),
    pub pen: f32,
}

/// A geometry of Direct2D as the compositor wants it.
#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct Source(ID2D1Geometry);
impl IGeometrySource2D_Impl for Source_Impl {}
impl IGeometrySource2DInterop_Impl for Source_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }
    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Err(E_NOTIMPL.into())
    }
}

/// A word that appears as if somebody wrote it.
pub struct Written {
    pub visual: ContainerVisual,
    _text: Option<Layer>,
}

fn gentle(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.45, Y: 0.05 }, Vector2 { X: 0.4, Y: 1.0 })
}

impl Written {
    fn frame(gfx: &Gfx, r: Rect) -> Result<ContainerVisual> {
        let v = gfx.compositor.CreateContainerVisual()?;
        v.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
        v.SetSize(Vector2 { X: r.w, Y: r.h })?;
        Ok(v)
    }
    /// The line grows along itself. `r` is in pixels; without a `time` it is there at once.
    pub fn line(gfx: &Rc<Gfx>, r: Rect, l: &Line, cols: &[Color], time: Duration) -> Result<Written> {
        let c = &gfx.compositor;
        let visual = Self::frame(gfx, r)?;
        let (k, at) = fit(r, l);
        let source: IGeometrySource2D = Source(gfx.line(l, at, k)?.cast()?).into();
        let geo = c.CreatePathGeometryWithPath(&CompositionPath::Create(&source)?)?;
        let shape = c.CreateSpriteShapeWithGeometry(&geo)?;
        shape.SetStrokeThickness(l.pen * k)?;
        shape.SetStrokeStartCap(CompositionStrokeCap::Round)?;
        shape.SetStrokeEndCap(CompositionStrokeCap::Round)?;
        shape.SetStrokeLineJoin(CompositionStrokeLineJoin::Round)?;
        let brush = c.CreateLinearGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Absolute)?;
        brush.SetStartPoint(Vector2 { X: at.0, Y: 0.0 })?;
        brush.SetEndPoint(Vector2 { X: at.0 + l.size.0 * k, Y: 0.0 })?;
        for (i, col) in cols.iter().enumerate() {
            let t = i as f32 / (cols.len().max(2) - 1) as f32;
            brush.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(t, ui_color(*col))?)?;
        }
        shape.SetStrokeBrush(&brush)?;
        let v = c.CreateShapeVisual()?;
        v.SetSize(Vector2 { X: r.w, Y: r.h })?;
        v.Shapes()?.Append(&shape)?;
        visual.Children()?.InsertAtTop(&v)?;
        if !time.is_zero() {
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, 0.0)?;
            a.InsertKeyFrameWithEasingFunction(1.0, 1.0, &gentle(c)?)?;
            a.SetDuration(span(time))?;
            geo.StartAnimation(h!("TrimEnd"), &a)?;
        }
        Ok(Written { visual, _text: None })
    }
    /// Any other words, in handwriting, uncovered from the left.
    pub fn text(gfx: &Rc<Gfx>, r: Rect, scale: f32, words: &str, cols: &[Color], time: Duration) -> Result<Written> {
        let c = &gfx.compositor;
        let visual = Self::frame(gfx, r)?;
        let l = gfx.layer()?;
        l.paint(r.w / scale, r.h / scale, scale, |p| p.script(words, p.area(), cols))?;
        visual.Children()?.InsertAtTop(&l.visual)?;
        let clip = c.CreateInsetClip()?;
        visual.SetClip(&clip)?;
        if !time.is_zero() {
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, r.w)?;
            a.InsertKeyFrameWithEasingFunction(1.0, 0.0, &gentle(c)?)?;
            a.SetDuration(span(time))?;
            clip.StartAnimation(h!("RightInset"), &a)?;
        }
        Ok(Written { visual, _text: Some(l) })
    }
}

/// How much a line is scaled to fill a box, and where it goes in it.
pub fn fit(r: Rect, l: &Line) -> (f32, (f32, f32)) {
    let k = (r.w / l.size.0).min(r.h / l.size.1);
    (k, ((r.w - l.size.0 * k) / 2.0, (r.h - l.size.1 * k) / 2.0))
}

/// How a pair of eyes looks, in units of the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub eye: (f32, f32),
    pub gap: f32,
    /// Without pupils the eyes themselves move.
    pub pupil: Option<(f32, f32)>,
    /// Lids that hang down to the middle.
    pub angry: bool,
    /// How far the head they are in turns to a side, and nods. Nothing for a head that keeps still.
    pub turn: (f32, f32),
    pub col: Color,
    pub dark: Color,
}
/// What they turn into when they have had enough.
pub const RAGE: Color = smooth_shapes::color::rgb(0xd92100);

impl Face {
    pub fn width(&self) -> f32 {
        self.eye.0 * 2.0 + self.gap
    }
    /// From where to where they can be seen, from the middle of the eye.
    fn seen(&self) -> (f32, f32) {
        let r = self.eye.1 / 2.0;
        if self.angry { (-0.36 * r, 0.92 * r) } else { (-r, r) }
    }
    pub fn height(&self) -> f32 {
        let (a, b) = self.seen();
        b - a
    }
    /// The middle of the eyes when the middle of what can be seen is at `y`.
    pub fn middle(&self, y: f32) -> f32 {
        let (a, b) = self.seen();
        y - (a + b) / 2.0
    }
    pub fn reach(&self) -> f32 {
        self.pupil.map_or(self.gap * 0.6, |p| (self.eye.0 - p.0) / 2.0 * if self.angry { 0.62 } else { 0.8 })
    }
    /// How far they go up and down.
    fn rise(&self) -> f32 {
        self.pupil.map_or(self.eye.1 * 0.06, |p| (self.eye.1 - p.1) / 2.0 * 0.6)
    }
    /// How wide an eye still is when the head turns: the one that goes ahead is seen from the side.
    fn fold(&self, right: bool, side: f32) -> f32 {
        if self.turn.0 <= 0.0 { 1.0 } else { 1.0 - 0.26 * (if right { side } else { -side }).max(0.0) }
    }
    /// What the lids leave open, as corners from the middle of an eye, and the height at which they meet.
    fn open(&self, right: bool) -> ([(f32, f32); 4], f32) {
        let (w, h) = (self.eye.0 / 2.0, self.eye.1 / 2.0);
        if !self.angry {
            return ([(-w, -h), (w, -h), (w, h), (-w, h)], 0.0);
        }
        let s = if right { -1.0 } else { 1.0 };
        ([(-1.2, -0.47), (1.2, 0.87), (1.2, 0.95), (-1.2, 0.8)].map(|(x, y)| (x * w * s, y * h)), 0.74 * h)
    }
    /// The light in the pupil: its size, and its middle from the middle of the pupil.
    fn shine(&self, right: bool) -> Option<(f32, (f32, f32))> {
        let p = self.pupil?;
        let (d, x) = (p.0 * 0.34, p.0 * 0.06);
        Some(if self.angry { (d, (if right { x } else { -x }, 0.02 * p.1)) } else { (d, (-p.0 * 0.16, -p.1 * 0.18)) })
    }
}
/// Bright in the middle and darker at the edge.
fn shade(col: Color) -> [(f32, Color); 3] {
    [(0.0, col), (0.7, col.mix(Color::BLACK, 0.08)), (1.0, col.mix(Color::BLACK, 0.42))]
}

/// What the eyes do from opening to closing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    /// Another number is another performance.
    pub n: u32,
    pub mirror: bool,
    /// 0, 1 or 2.
    pub long: u8,
    pub rage: bool,
}
/// Values at times in milliseconds.
struct Track(Vec<(f32, f32)>);
impl Track {
    fn to(&mut self, at: f32, ms: f32, v: f32) {
        let was = self.0.last().map_or(0.0, |k| k.1);
        self.0.extend([(at, was), (at + ms, v)]);
    }
}
#[derive(Default, Debug)]
struct Play {
    lid: Vec<(f32, f32)>,
    side: Vec<(f32, f32)>,
    red: Vec<(f32, f32)>,
    ms: f32,
}
impl Show {
    fn play(&self) -> Play {
        let (mut lid, mut side, mut red) = (Track(vec![(0.0, 0.0)]), Track(vec![(0.0, 0.0)]), Track(vec![(0.0, 0.0)]));
        let way = if self.mirror { 1.0 } else { -1.0 };
        lid.to(100.0, 450.0, 1.0);
        let mut t = 1100.0;
        let look = |t: &mut f32, side: &mut Track| {
            side.to(*t, 260.0, way);
            side.to(*t + 1150.0, 380.0, -way);
            side.to(*t + 2650.0, 280.0, 0.0);
            *t += 3300.0;
        };
        let blink = |t: &mut f32, lid: &mut Track, rest: f32| {
            lid.to(*t, 90.0, 0.03);
            lid.to(*t + 120.0, 150.0, 1.0);
            *t += 270.0 + rest;
        };
        look(&mut t, &mut side);
        if self.long > 0 {
            if self.rage {
                lid.to(t, 700.0, 0.6);
                red.to(t, 700.0, 1.0);
                lid.to(t + 2100.0, 600.0, 1.0);
                red.to(t + 2100.0, 600.0, 0.0);
                t += 3100.0;
            } else {
                blink(&mut t, &mut lid, 160.0);
                blink(&mut t, &mut lid, 1400.0);
            }
        }
        blink(&mut t, &mut lid, 900.0);
        if self.long > 1 {
            look(&mut t, &mut side);
            blink(&mut t, &mut lid, 900.0);
        }
        lid.to(t, 220.0, 0.0);
        Play { lid: lid.0, side: side.0, red: red.0, ms: t + 220.0 }
    }
    pub fn time(&self) -> Duration {
        Duration::from_millis(self.play().ms as u64)
    }
}

pub struct Eyes {
    pub visual: ContainerVisual,
    lids: Vec<CompositionClip>,
    /// What moves, and where it is at rest.
    pupils: Vec<(Visual, (f32, f32))>,
    reds: Vec<Visual>,
    reach: (f32, f32),
    /// Both eyes together, how far that goes, and each of them.
    head: Visual,
    turn: (f32, f32),
    balls: Vec<Visual>,
    face: Face,
}

impl Eyes {
    /// `at`: the middle of the pair, in pixels. They are closed until they play.
    pub fn new(gfx: &Gfx, at: (f32, f32), k: f32, f: Face) -> Result<Eyes> {
        let c = &gfx.compositor;
        let visual = c.CreateContainerVisual()?;
        let blob = |(w, h): (f32, f32), stops: &[(f32, Color)]| -> Result<Visual> {
            let g = c.CreateRoundedRectangleGeometry()?;
            g.SetSize(Vector2 { X: w, Y: h })?;
            let q = w.min(h) / 2.0;
            g.SetCornerRadius(Vector2 { X: q, Y: q })?;
            let b = c.CreateRadialGradientBrush()?;
            for (t, col) in stops {
                b.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(*t, ui_color(*col))?)?;
            }
            let s = c.CreateSpriteShapeWithGeometry(&g)?;
            s.SetFillBrush(&b)?;
            let v = c.CreateShapeVisual()?;
            v.SetSize(Vector2 { X: w, Y: h })?;
            v.Shapes()?.Append(&s)?;
            v.cast()
        };
        let plain = |col: Color| [(0.0, col), (1.0, col)];
        let place = |v: &Visual, x: f32, y: f32| v.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 });
        let (w, h) = (f.eye.0 * k, f.eye.1 * k);
        let head = c.CreateContainerVisual()?;
        visual.Children()?.InsertAtTop(&head)?;
        let mut out = Eyes { visual, head: head.cast()?, turn: (f.turn.0 * k, f.turn.1 * k), balls: vec![], face: f, lids: vec![], pupils: vec![], reds: vec![], reach: (f.reach() * k, f.rise() * k) };
        for right in [false, true] {
            let x = at.0 - f.width() * k / 2.0 + if right { (f.eye.0 + f.gap) * k } else { 0.0 };
            let eye = c.CreateContainerVisual()?;
            eye.SetSize(Vector2 { X: w, Y: h })?;
            eye.SetCenterPoint(Vector3 { X: w / 2.0, Y: h / 2.0, Z: 0.0 })?;
            place(&eye.cast()?, x, at.1 - h / 2.0)?;
            let kids = eye.Children()?;
            let red = |v: Visual| -> Result<Visual> {
                v.SetOpacity(0.0)?;
                Ok(v)
            };
            kids.InsertAtTop(&blob((w, h), &shade(f.col))?)?;
            let r = red(blob((w, h), &shade(RAGE))?)?;
            kids.InsertAtTop(&r)?;
            out.reds.push(r);
            if let Some((pw, ph)) = f.pupil {
                let p = c.CreateContainerVisual()?;
                let (px, py) = ((w - pw * k) / 2.0, (h - ph * k) / 2.0);
                place(&p.cast()?, px, py)?;
                p.Children()?.InsertAtTop(&blob((pw * k, ph * k), &plain(f.dark))?)?;
                if let Some((d, (sx, sy))) = f.shine(right) {
                    for (i, col) in [f.col, RAGE].into_iter().enumerate() {
                        let mut v = blob((d * k, d * k), &plain(col))?;
                        place(&v, (pw / 2.0 + sx - d / 2.0) * k, (ph / 2.0 + sy - d / 2.0) * k)?;
                        if i == 1 {
                            v = red(v)?;
                            out.reds.push(v.clone());
                        }
                        p.Children()?.InsertAtTop(&v)?;
                    }
                }
                kids.InsertAtTop(&p)?;
                out.pupils.push((p.cast()?, (px, py)));
            } else {
                out.pupils.push((eye.cast()?, (x, at.1 - h / 2.0)));
            }
            let (corners, meet) = f.open(right);
            let source: IGeometrySource2D = Source(gfx.corners(&corners.map(|(x, y)| (w / 2.0 + x * k, h / 2.0 + y * k)))?.cast()?).into();
            let clip = c.CreateGeometricClipWithGeometry(&c.CreatePathGeometryWithPath(&CompositionPath::Create(&source)?)?)?;
            clip.SetCenterPoint(Vector2 { X: w / 2.0, Y: h / 2.0 + meet * k })?;
            clip.SetScale(Vector2 { X: 1.0, Y: 0.0 })?;
            eye.SetClip(&clip)?;
            out.lids.push(clip.cast()?);
            head.Children()?.InsertAtTop(&eye)?;
            out.balls.push(eye.cast()?);
        }
        Ok(out)
    }
    /// It ends by itself with closed eyes, so nothing is left running.
    pub fn play(&self, s: &Show) -> Result<()> {
        let c = self.visual.Compositor()?;
        let ease = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.3, Y: 0.0 }, Vector2 { X: 0.2, Y: 1.0 })?;
        let p = s.play();
        let run = |o: CompositionObject, name: &HSTRING, keys: &[(f32, f32)], of: &dyn Fn(f32) -> f32| -> Result<()> {
            let a = c.CreateScalarKeyFrameAnimation()?;
            for (t, v) in keys {
                a.InsertKeyFrameWithEasingFunction((t / p.ms).clamp(0.0, 1.0), of(*v), &ease)?;
            }
            a.SetDuration(span(Duration::from_millis(p.ms as u64)))?;
            o.StartAnimation(name, &a)
        };
        self.lids.iter().try_for_each(|v| run(v.cast()?, h!("Scale.Y"), &p.lid, &|v| v))?;
        self.reds.iter().try_for_each(|v| run(v.cast()?, h!("Opacity"), &p.red, &|v| v))?;
        self.sideways(|v, name, of| run(v.cast()?, name, &p.side, of))
    }
    /// Everything that goes to a side, and where it is for a look from -1 to 1.
    fn sideways(&self, mut each: impl FnMut(&Visual, &HSTRING, &dyn Fn(f32) -> f32) -> Result<()>) -> Result<()> {
        for (v, at) in &self.pupils {
            each(v, h!("Offset.X"), &|s| at.0 + s * self.reach.0)?;
        }
        if self.turn.0 <= 0.0 {
            return Ok(());
        }
        for (right, v) in [false, true].into_iter().zip(&self.balls) {
            each(v, h!("Scale.X"), &|s| self.face.fold(right, s))?;
        }
        each(&self.head, h!("Offset.X"), &|s| s * self.turn.0)
    }
    /// Look somewhere, from -1 to 1 to the right and down, instead of around. The lids go on.
    /// The eyes are there first, and the head comes after them.
    pub fn look(&self, to: (f32, f32), eyes: Option<Spring>, head: Option<Spring>) -> Result<()> {
        self.sideways(|v, name, of| go(v, name, None, of(to.0), if self.pupils.iter().any(|p| p.0 == *v) { eyes } else { head }, Duration::ZERO))?;
        self.up_and_down(to.1, eyes, head)
    }
    fn up_and_down(&self, to: f32, eyes: Option<Spring>, head: Option<Spring>) -> Result<()> {
        for (v, at) in &self.pupils {
            go(v, h!("Offset.Y"), None, at.1 + to * self.reach.1, eyes, Duration::ZERO)?;
        }
        go(&self.head, h!("Offset.Y"), None, to * self.turn.1, head, Duration::ZERO)
    }
    /// From wherever they look back to the middle, and then around as before.
    pub fn wander(&self, mirror: bool, on: Option<Spring>) -> Result<()> {
        let c = self.visual.Compositor()?;
        let ease = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.3, Y: 0.0 }, Vector2 { X: 0.2, Y: 1.0 })?;
        let way = if mirror { 1.0 } else { -1.0 };
        self.up_and_down(0.0, on, on)?;
        self.sideways(|v, name, of| {
            // Without a value at the start it begins where they are.
            let a = c.CreateScalarKeyFrameAnimation()?;
            for (t, side) in [(0.08, 0.0), (0.26, 0.0), (0.32, way), (0.55, way), (0.63, -way), (0.9, -way), (1.0, 0.0)] {
                a.InsertKeyFrameWithEasingFunction(t, of(side), &ease)?;
            }
            a.SetDuration(span(Duration::from_millis(4500)))?;
            v.StartAnimation(name, &a)
        })
    }
}

/// Which way something is that is so far to the right and below. What is close is not looked at as sharply.
pub fn towards(x: f32, y: f32) -> (f32, f32) {
    let far = x.hypot(y) + 60.0;
    (x / far, y / far)
}

impl crate::painter::Painter<'_> {
    /// A moment of it, for pictures. `at`: the middle of the pair; `to`: where they look.
    pub fn eyes(&self, at: (f32, f32), f: Face, lid: f32, to: (f32, f32), red: f32) {
        for right in [false, true] {
            let s = if right { 1.0 } else { -1.0 };
            let (x, y) = (at.0 + s * (f.eye.0 + f.gap) / 2.0 + to.0 * f.turn.0, at.1 + to.1 * f.turn.1);
            let (corners, meet) = f.open(right);
            let thin = f.fold(right, to.0);
            let corners = corners.map(|(cx, cy)| (cx * thin, cy));
            let eye = (f.eye.0 * thin, f.eye.1);
            let open = corners.map(|(cx, cy)| (x + cx, y + meet + (cy - meet) * lid));
            let col = f.col.mix(RAGE, red);
            let (go, down) = (to.0 * f.reach() * thin, to.1 * f.rise());
            let Some((pw, ph)) = f.pupil else {
                self.oval((x + go, y + down), eye, &shade(col), &open.map(|(a, b)| (a + go, b + down)));
                continue;
            };
            self.oval((x, y), eye, &shade(col), &open);
            self.oval((x + go, y + down), (pw * thin, ph), &[(0.0, f.dark), (1.0, f.dark)], &open);
            if let Some((d, (sx, sy))) = f.shine(right) {
                self.oval((x + go + sx * thin, y + down + sy), (d * thin, d), &[(0.0, col), (1.0, col)], &open);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::glide;
    use windows::Win32::System::WinRT::*;

    static WAVE: Line = Line { from: (0.0, 5.0), curves: &[[5.0, 0.0, 10.0, 10.0, 20.0, 5.0]], size: (20.0, 10.0), pen: 2.0 };
    #[test]
    fn a_line_fills_its_box() {
        assert_eq!(fit(Rect { x: 9.0, y: 9.0, w: 40.0, h: 40.0 }, &WAVE), (2.0, (0.0, 10.0)));
    }
    #[test]
    fn they_begin_and_end_closed() {
        let mut last = 0.0;
        for long in 0..3 {
            for (mirror, rage) in [(false, false), (true, true)] {
                let p = Show { n: 0, mirror, long, rage }.play();
                for t in [&p.lid, &p.side, &p.red] {
                    assert!(t.windows(2).all(|k| k[0].0 <= k[1].0) && t.last().unwrap().0 <= p.ms, "{t:?}");
                    assert_eq!((t[0].1, t.last().unwrap().1), (0.0, 0.0));
                }
                assert_eq!(p.red.iter().any(|k| k.1 == 1.0), rage && long > 0);
                assert!(p.ms > 4000.0 && p.ms < 16000.0 && (rage || p.ms > last));
                last = if rage { 0.0_f32.max(last) } else { p.ms };
            }
        }
    }
    #[test]
    fn they_look_where_it_is() {
        assert_eq!(towards(0.0, 0.0), (0.0, 0.0));
        let (x, y) = towards(-900.0, 300.0);
        assert!(x < -0.8 && y > 0.2 && x.hypot(y) < 1.0);
        assert!(towards(20.0, 0.0).0 < towards(200.0, 0.0).0);
        // The pupil never leaves the eye.
        for (eye, pupil) in [((32.0, 32.0), (20.6, 20.6)), ((21.0, 21.0), (11.0, 11.0)), ((16.0, 22.0), (9.0, 12.0))] {
            let f = Face { eye, gap: 7.0, pupil: Some(pupil), angry: false, turn: (5.0, 1.0), col: Color::WHITE, dark: Color::BLACK };
            assert!(f.reach() * 2.0 + pupil.0 <= eye.0 && f.rise() * 2.0 + pupil.1 <= eye.1);
            assert_eq!((f.fold(true, 0.0), f.fold(true, -1.0), f.fold(false, 1.0)), (1.0, 1.0, 1.0));
            assert!(f.fold(true, 1.0) < 0.8 && f.fold(true, 1.0) == f.fold(false, -1.0));
            assert_eq!(Face { turn: (0.0, 0.0), ..f }.fold(true, 1.0), 1.0);
        }
    }
    #[test]
    #[ignore = "needs the compositor of Windows"]
    fn they_move() {
        let how = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(how) }.unwrap();
        let gfx = Gfx::new().unwrap();
        let runs = |o: &CompositionObject, n: &HSTRING| o.TryGetAnimationController(n).is_ok();
        for (pupil, angry) in [(Some((5.0, 5.0)), true), (Some((5.0, 5.0)), false), (None, false)] {
            let f = Face { eye: (11.0, 11.0), gap: 3.0, pupil, angry, turn: (4.0, 1.0), col: Color::WHITE, dark: Color::BLACK };
            let e = Eyes::new(&gfx, (20.0, 20.0), 1.5, f).unwrap();
            let all = || {
                let one = |o: CompositionObject, n: &HSTRING| runs(&o, n);
                [one(e.pupils[1].0.cast().unwrap(), h!("Offset.X")), one(e.lids[1].cast().unwrap(), h!("Scale.Y")), one(e.reds[1].cast().unwrap(), h!("Opacity"))]
            };
            assert_eq!(all(), [false; 3]);
            e.play(&Show { n: 1, mirror: false, long: 2, rage: true }).unwrap();
            assert_eq!(all(), [true; 3], "{pupil:?}");
            let spring = Some(Spring { omega: 22.0, zeta: 0.82 });
            // Windows has no controller for a spring, even on something fresh, so what played before is gone.
            let v = gfx.compositor.CreateContainerVisual().unwrap();
            glide(&v, 5.0, 5.0, spring).unwrap();
            assert!(!runs(&v.cast().unwrap(), h!("Offset.X")));
            let head = || (runs(&e.head.cast().unwrap(), h!("Offset.X")), runs(&e.balls[1].cast().unwrap(), h!("Scale.X")));
            assert_eq!(head(), (true, true));
            e.look((0.5, 0.9), spring, spring).unwrap();
            assert_eq!((all(), head()), ([false, true, true], (false, false)), "{pupil:?}");
            e.wander(true, spring).unwrap();
            assert_eq!(all(), [true; 3], "{pupil:?}");
            assert_eq!(head(), (true, true));
            e.look((1.0, -1.0), None, None).unwrap();
            // At once is an animation of its own, and takes the place of the one before.
            assert_eq!((all(), head()), ([true; 3], (true, true)), "{pupil:?}");
        }
        let gfx = Rc::new(gfx);
        let glass = crate::Glass::new(&gfx, (400.0, 300.0)).unwrap();
        glass.tuck().unwrap();
        let picture = gfx.compositor.CreateColorBrush().unwrap().cast().unwrap();
        // Every kind of it, also after another one.
        for b in [crate::Backdrop::Solid, crate::Backdrop::Wallpaper(picture), crate::Backdrop::Live, crate::Backdrop::Solid] {
            glass.style(&crate::GlassStyle::new(&gfx, b, 1.5, 1.0).unwrap(), &smooth_shapes::color::Palette::new(true, Color::WHITE, 0.5)).unwrap();
        }
        let (r, s) = (Rect { x: 0.0, y: 0.0, w: 200.0, h: 80.0 }, Duration::from_secs(1));
        let style = crate::TextStyle { size: 13.0, weight: 400, align: crate::Align::Left, color: Color::WHITE, wrap: false };
        for words in ["Short", "Words that are a good deal longer than the place they have to pass through"] {
            crate::parts::Ticker::new(&gfx, r, 1.5, &[(words.into(), style), ("  and more".into(), style)]).unwrap();
        }
        assert!(crate::parts::Ticker::time(600.0, 200.0) > crate::parts::Ticker::time(100.0, 200.0) * 5);
        for cols in [&[Color::WHITE][..], &[Color::WHITE, Color::BLACK, Color::WHITE]] {
            Written::line(&gfx, r, &WAVE, cols, s).unwrap();
            Written::line(&gfx, r, &WAVE, cols, Duration::ZERO).unwrap();
            let w = Written::text(&gfx, r, 1.5, "Xin chào", cols, s).unwrap();
            assert!(runs(&w.visual.Clip().unwrap().cast().unwrap(), h!("RightInset")));
        }
    }
}
