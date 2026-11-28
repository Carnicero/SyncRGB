/// Screen -> LED color extraction.
///
/// Pipeline per frame:
/// 1. Capture area: the part of the screen to analyse (full screen, a
///    centered aspect-ratio preset such as 16:9 on a 21:9 monitor, or custom
///    margins).
/// 2. Optional automatic black-bar detection inside that area (letterbox /
///    pillarbox), with hysteresis so dark scenes and fades don't make it jump.
/// 3. Mapping the area to LEDs:
///    - Edges:   each LED averages a strip of the area's border, `depth` deep.
///    - Radial:  a centered region (circle / rectangle); each LED reads the
///               band of that region lying in its own direction from the center.
///    - Average: one average color for the whole strip.
///    - Dominant: the most prominent vivid color, for the whole strip
///               (histogram; the heaviest of the modes).
/// 4. Temporal smoothing (average of the last N frames).
///
/// Sampling is sparse (a fixed number of points per LED / region), so the cost
/// does not grow with the size of the areas.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub type Color = (u8, u8, u8);

// ───────────────────────── settings ─────────────────────────

/// LED count per strip edge. Order: left, top, right, bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EdgeLeds {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl EdgeLeds {
    pub fn total(&self) -> u32 {
        self.left + self.top + self.right + self.bottom
    }
}

/// Which part of the screen to analyse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Area {
    Full,
    /// Largest centered rectangle with this aspect ratio (width / height).
    Aspect(f32),
    /// Margins as fractions of the screen (left, top, right, bottom).
    Margins { l: f32, t: f32, r: f32, b: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mapping {
    Edges,
    Radial,
    Average,
    Dominant,
}

/// Region shape for the radial mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Circle,
    /// Rectangle with this aspect ratio (width / height); 1.0 = square.
    Rect(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtractSettings {
    pub lamp_count: u32,
    pub edge_number: u8,
    pub reverse: bool,
    pub edges: EdgeLeds,
    pub smoothing: bool,
    pub area: Area,
    pub auto_bars: bool,
    pub mapping: Mapping,
    /// Edges mode: strip depth as a fraction of the area's smaller side.
    pub depth: f32,
    pub shape: Shape,
    /// Radial mode: region size as a fraction of the largest that fits.
    pub region_size: f32,
    /// Radial mode: band read by each LED, as a fraction of the region
    /// radius, measured inward from the region border (1.0 = up to center).
    pub radial_band: f32,
}

impl Default for ExtractSettings {
    fn default() -> Self {
        Self {
            lamp_count: 65,
            edge_number: 3,
            reverse: false,
            edges: EdgeLeds::default(),
            smoothing: true,
            area: Area::Full,
            auto_bars: false,
            mapping: Mapping::Edges,
            depth: 0.08,
            shape: Shape::Circle,
            region_size: 0.6,
            radial_band: 0.35,
        }
    }
}

/// Resolve the per-edge LED counts.
/// - If the user set explicit counts (any non-zero), they are used as-is
///   (bottom is ignored in 3-edge mode).
/// - Otherwise `lamp_count` is split in proportion to the screen's physical
///   edge lengths (width for top/bottom, height for the sides).
pub fn resolve_edges(requested: EdgeLeds, lamp_count: u32, edge_number: u8, width: u32, height: u32) -> EdgeLeds {
    let four = edge_number >= 4;
    let mut req = requested;
    if !four {
        req.bottom = 0;
    }
    if req.total() > 0 {
        return req;
    }
    if lamp_count == 0 || width == 0 || height == 0 {
        return EdgeLeds::default();
    }
    let (w, h) = (width as f64, height as f64);
    let perimeter = 2.0 * h + w + if four { w } else { 0.0 };
    let side = ((lamp_count as f64) * h / perimeter).round() as u32;
    let side = side.min(lamp_count / 2);
    let rest = lamp_count - 2 * side;
    let (top, bottom) = if four { (rest - rest / 2, rest / 2) } else { (rest, 0) };
    EdgeLeds { left: side, top, right: side, bottom }
}

// ───────────────────────── geometry ─────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn w(&self) -> f32 { self.x1 - self.x0 }
    pub fn h(&self) -> f32 { self.y1 - self.y0 }
    pub fn cx(&self) -> f32 { (self.x0 + self.x1) * 0.5 }
    pub fn cy(&self) -> f32 { (self.y0 + self.y1) * 0.5 }
}

/// Largest centered rectangle of aspect `a` (w/h) inside `r`.
pub fn fit_aspect(r: Rect, a: f32) -> Rect {
    let a = a.max(0.05);
    let (w, h) = if r.w() / r.h() > a { (r.h() * a, r.h()) } else { (r.w(), r.w() / a) };
    Rect { x0: r.cx() - w / 2.0, y0: r.cy() - h / 2.0, x1: r.cx() + w / 2.0, y1: r.cy() + h / 2.0 }
}

/// The capture area in pixels (also used by the GUI preview, with any size).
pub fn area_rect(area: Area, width: f32, height: f32) -> Rect {
    let full = Rect { x0: 0.0, y0: 0.0, x1: width, y1: height };
    match area {
        Area::Full => full,
        Area::Aspect(a) => fit_aspect(full, a),
        Area::Margins { l, t, r, b } => {
            let c = |v: f32| v.clamp(0.0, 0.45);
            Rect { x0: c(l) * width, y0: c(t) * height, x1: width - c(r) * width, y1: height - c(b) * height }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side { Left, Top, Right, Bottom }

/// One LED's place on the area border: side and span [t0, t1] along it, in
/// screen order (top/bottom: left->right, left/right: top->bottom).
#[derive(Clone, Copy, Debug)]
struct Slot { side: Side, t0: f32, t1: f32 }

/// LED slots in physical strip order.
///   normal  (starts bottom-left, clockwise):
///       left (bottom->top), top (left->right), right (top->bottom), [bottom (right->left)]
///   reverse (starts bottom-right, counter-clockwise):
///       right (bottom->top), top (right->left), left (top->bottom), [bottom (left->right)]
fn led_slots(e: EdgeLeds, edge_number: u8, reverse: bool) -> Vec<Slot> {
    let side = |s: Side, n: u32, backwards: bool| -> Vec<Slot> {
        let mut v: Vec<Slot> = (0..n)
            .map(|k| Slot { side: s, t0: k as f32 / n as f32, t1: (k + 1) as f32 / n as f32 })
            .collect();
        if backwards { v.reverse(); }
        v
    };
    let four = edge_number >= 4;
    let mut out = Vec::new();
    if !reverse {
        out.extend(side(Side::Left, e.left, true));
        out.extend(side(Side::Top, e.top, false));
        out.extend(side(Side::Right, e.right, false));
        if four { out.extend(side(Side::Bottom, e.bottom, true)); }
    } else {
        out.extend(side(Side::Right, e.right, true));
        out.extend(side(Side::Top, e.top, true));
        out.extend(side(Side::Left, e.left, false));
        if four { out.extend(side(Side::Bottom, e.bottom, false)); }
    }
    out
}

/// LED positions in strip order, as points on the unit square's border
/// (x, y in 0..1), for previews.
pub fn led_border_points(e: EdgeLeds, edge_number: u8, reverse: bool) -> Vec<(f32, f32)> {
    let unit = Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 };
    led_slots(e, edge_number, reverse)
        .iter()
        .map(|s| border_point(unit, s.side, (s.t0 + s.t1) * 0.5))
        .collect()
}

/// Point on the border of `r` for side `s` at position `t`.
fn border_point(r: Rect, s: Side, t: f32) -> (f32, f32) {
    match s {
        Side::Top => (r.x0 + t * r.w(), r.y0),
        Side::Bottom => (r.x0 + t * r.w(), r.y1),
        Side::Left => (r.x0, r.y0 + t * r.h()),
        Side::Right => (r.x1, r.y0 + t * r.h()),
    }
}

// ───────────────────────── sampling ─────────────────────────

struct Frame<'a> {
    data: &'a [u8],
    pitch: u32,
    w: u32,
    h: u32,
}

impl Frame<'_> {
    #[inline]
    fn px(&self, x: f32, y: f32) -> Color {
        let xi = (x.max(0.0) as u32).min(self.w.saturating_sub(1));
        let yi = (y.max(0.0) as u32).min(self.h.saturating_sub(1));
        let o = (yi * self.pitch + xi * 4) as usize;
        if o + 2 < self.data.len() {
            (self.data[o + 2], self.data[o + 1], self.data[o]) // BGRA
        } else {
            (0, 0, 0)
        }
    }

    /// Sum over an n x m grid of points inside `r` (sums and count).
    fn sum(&self, r: Rect, n: u32, m: u32) -> (u32, u32, u32, u32) {
        let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
        for j in 0..m {
            let y = r.y0 + (j as f32 + 0.5) * r.h() / m as f32;
            for i in 0..n {
                let x = r.x0 + (i as f32 + 0.5) * r.w() / n as f32;
                let (cr, cg, cb) = self.px(x, y);
                rs += cr as u32;
                gs += cg as u32;
                bs += cb as u32;
            }
        }
        (rs, gs, bs, n * m)
    }

    fn avg_color(&self, r: Rect, n: u32, m: u32) -> Color {
        let (rs, gs, bs, c) = self.sum(r, n, m);
        ((rs / c) as u8, (gs / c) as u8, (bs / c) as u8)
    }
}

fn samples_for(len: f32) -> u32 {
    // ~1 point per 6 px, between 2 and 8 per axis.
    ((len / 6.0) as u32).clamp(2, 8)
}

fn map_edges(f: &Frame, area: Rect, slots: &[Slot], depth: f32) -> Vec<Color> {
    let d = (depth.clamp(0.005, 0.5) * area.w().min(area.h())).max(1.0);
    slots
        .iter()
        .map(|s| {
            let r = match s.side {
                Side::Top => Rect { x0: area.x0 + s.t0 * area.w(), x1: area.x0 + s.t1 * area.w(), y0: area.y0, y1: area.y0 + d },
                Side::Bottom => Rect { x0: area.x0 + s.t0 * area.w(), x1: area.x0 + s.t1 * area.w(), y0: area.y1 - d, y1: area.y1 },
                Side::Left => Rect { x0: area.x0, x1: area.x0 + d, y0: area.y0 + s.t0 * area.h(), y1: area.y0 + s.t1 * area.h() },
                Side::Right => Rect { x0: area.x1 - d, x1: area.x1, y0: area.y0 + s.t0 * area.h(), y1: area.y0 + s.t1 * area.h() },
            };
            f.avg_color(r, samples_for(r.w()), samples_for(r.h()))
        })
        .collect()
}

/// Half-width and half-height of the radial region (centered in the area).
pub fn radial_region(area: Rect, shape: Shape, size: f32) -> (f32, f32) {
    let size = size.clamp(0.05, 1.0);
    match shape {
        Shape::Circle => {
            let r = area.w().min(area.h()) * 0.5 * size;
            (r, r)
        }
        Shape::Rect(a) => {
            let fit = fit_aspect(area, a);
            (fit.w() * 0.5 * size, fit.h() * 0.5 * size)
        }
    }
}

fn map_radial(f: &Frame, area: Rect, slots: &[Slot], shape: Shape, size: f32, band: f32) -> Vec<Color> {
    let (cx, cy) = (area.cx(), area.cy());
    let (hw, hh) = radial_region(area, shape, size);
    let band = band.clamp(0.02, 1.0);

    // Scale k such that center + k * (dx, dy) lies on the region border.
    let reach = |dx: f32, dy: f32| -> f32 {
        match shape {
            Shape::Circle => hw / (dx * dx + dy * dy).sqrt().max(1e-3),
            Shape::Rect(_) => {
                let sx = if dx.abs() > 1e-3 { hw / dx.abs() } else { f32::MAX };
                let sy = if dy.abs() > 1e-3 { hh / dy.abs() } else { f32::MAX };
                sx.min(sy)
            }
        }
    };

    const ANG: usize = 3; // directions per LED (across its span)
    const RAD: usize = 5; // radii along the band
    const BOX: f32 = 3.0; // half-size of the small box around each point
    slots
        .iter()
        .map(|s| {
            let (mut rs, mut gs, mut bs, mut n) = (0u32, 0u32, 0u32, 0u32);
            for a in 0..ANG {
                let t = s.t0 + (a as f32 + 0.5) / ANG as f32 * (s.t1 - s.t0);
                let (px, py) = border_point(area, s.side, t);
                let (dx, dy) = (px - cx, py - cy);
                let k = reach(dx, dy);
                for r in 0..RAD {
                    // from the region border inwards, over `band` of the way to the center
                    let u = 1.0 - band * (r as f32 + 0.5) / RAD as f32;
                    let (x, y) = (cx + dx * k * u, cy + dy * k * u);
                    let (r2, g2, b2, c2) = f.sum(Rect { x0: x - BOX, y0: y - BOX, x1: x + BOX, y1: y + BOX }, 3, 3);
                    rs += r2;
                    gs += g2;
                    bs += b2;
                    n += c2;
                }
            }
            ((rs / n) as u8, (gs / n) as u8, (bs / n) as u8)
        })
        .collect()
}

fn map_average(f: &Frame, area: Rect, n_leds: usize) -> Vec<Color> {
    vec![f.avg_color(area, 64, 36); n_leds]
}

/// Most prominent vivid color: 4-bit-per-channel histogram over a sample
/// grid, weighted towards saturated and bright pixels so a few vivid
/// elements beat large grey/black areas; on greyscale content it falls back
/// to plain dominance.
fn map_dominant(f: &Frame, area: Rect, n_leds: usize) -> Vec<Color> {
    const GX: u32 = 128;
    const GY: u32 = 72;
    let mut weight = vec![0f32; 4096];
    let mut sums = vec![(0u32, 0u32, 0u32, 0u32); 4096];
    for j in 0..GY {
        let y = area.y0 + (j as f32 + 0.5) * area.h() / GY as f32;
        for i in 0..GX {
            let x = area.x0 + (i as f32 + 0.5) * area.w() / GX as f32;
            let (r, g, b) = f.px(x, y);
            let mx = r.max(g).max(b) as f32 / 255.0;
            let mn = r.min(g).min(b) as f32 / 255.0;
            let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
            let w = 0.02 + sat * sat * mx;
            let bin = ((r as usize >> 4) << 8) | ((g as usize >> 4) << 4) | (b as usize >> 4);
            weight[bin] += w;
            let s = &mut sums[bin];
            s.0 += r as u32;
            s.1 += g as u32;
            s.2 += b as u32;
            s.3 += 1;
        }
    }
    let best = (0..4096).max_by(|&a, &b| weight[a].total_cmp(&weight[b])).unwrap_or(0);
    let s = sums[best];
    let c = if s.3 > 0 { ((s.0 / s.3) as u8, (s.1 / s.3) as u8, (s.2 / s.3) as u8) } else { (0, 0, 0) };
    vec![c; n_leds]
}

// ───────────────────── black-bar detection ─────────────────────

/// Detects letterbox / pillarbox bars inside the capture area.
/// Bars are treated symmetrically (the smaller of the two sides wins), so
/// subtitles or an OSD in one bar only make the detection more conservative.
struct BarDetector {
    /// Active bar sizes (fraction of area height, fraction of area width).
    active: (f32, f32),
    pending: (f32, f32),
    pending_since: Instant,
}

const BAR_THRESHOLD: u8 = 24; // max channel at or below this = black
const BAR_LINES: u32 = 16; // sample lines per side
const BAR_MAX: f32 = 0.4; // never treat more than 40% of a side as bars
const BAR_STABLE_GROW: Duration = Duration::from_millis(900); // bars appear / grow
const BAR_STABLE_SHRINK: Duration = Duration::from_millis(250); // content enters the bars

impl BarDetector {
    fn new() -> Self {
        Self { active: (0.0, 0.0), pending: (0.0, 0.0), pending_since: Instant::now() }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    /// Bar sizes (fractions) seen in this frame; None for a dark frame.
    fn scan(f: &Frame, area: Rect) -> Option<(f32, f32)> {
        let lim_y = area.h() * BAR_MAX;
        let lim_x = area.w() * BAR_MAX;
        let lit = |x: f32, y: f32| {
            let (r, g, b) = f.px(x, y);
            r.max(g).max(b) > BAR_THRESHOLD
        };
        // Distance from `from` (stepping by `step`) to the first lit pixel.
        let first = |from: f32, limit: f32, step: f32, probe: &dyn Fn(f32) -> bool| -> Option<f32> {
            let mut d = 0.0;
            while d <= limit {
                if probe(from + d * step) {
                    return Some(d);
                }
                d += 1.0;
            }
            None
        };
        let (mut top, mut bottom, mut left, mut right) = (f32::MAX, f32::MAX, f32::MAX, f32::MAX);
        let mut any = false;
        for k in 0..BAR_LINES {
            let x = area.x0 + (k as f32 + 0.5) * area.w() / BAR_LINES as f32;
            let y = area.y0 + (k as f32 + 0.5) * area.h() / BAR_LINES as f32;
            if let Some(d) = first(area.y0, lim_y, 1.0, &|yy| lit(x, yy)) { top = top.min(d); any = true; }
            if let Some(d) = first(area.y1 - 1.0, lim_y, -1.0, &|yy| lit(x, yy)) { bottom = bottom.min(d); any = true; }
            if let Some(d) = first(area.x0, lim_x, 1.0, &|xx| lit(xx, y)) { left = left.min(d); any = true; }
            if let Some(d) = first(area.x1 - 1.0, lim_x, -1.0, &|xx| lit(xx, y)) { right = right.min(d); any = true; }
        }
        if !any {
            return None; // (almost) black frame: keep the current state
        }
        let tb = top.min(bottom).min(lim_y);
        let lr = left.min(right).min(lim_x);
        // Ignore thin bars (< 1%); quantize up to 0.5% steps so the area
        // stays steady and never includes a sliver of the bar.
        let q = |v: f32, size: f32| {
            let frac = v / size;
            if frac < 0.01 { 0.0 } else { (frac * 200.0).ceil() / 200.0 }
        };
        Some((q(tb, area.h()), q(lr, area.w())))
    }

    fn update(&mut self, f: &Frame, area: Rect) -> Rect {
        if let Some(c) = Self::scan(f, area) {
            let near = |a: f32, b: f32| (a - b).abs() <= 0.006;
            if !(near(c.0, self.pending.0) && near(c.1, self.pending.1)) {
                self.pending = c;
                self.pending_since = Instant::now();
            }
            let shrinking = self.pending.0 < self.active.0 || self.pending.1 < self.active.1;
            let need = if shrinking { BAR_STABLE_SHRINK } else { BAR_STABLE_GROW };
            if self.pending != self.active && self.pending_since.elapsed() >= need {
                self.active = self.pending;
                log::info!(
                    "Black bars: top/bottom {:.1}% left/right {:.1}%",
                    self.active.0 * 100.0,
                    self.active.1 * 100.0
                );
            }
        }
        let (tb, lr) = self.active;
        Rect {
            x0: area.x0 + lr * area.w(),
            x1: area.x1 - lr * area.w(),
            y0: area.y0 + tb * area.h(),
            y1: area.y1 - tb * area.h(),
        }
    }
}

// ───────────────────────── extractor ─────────────────────────

const SMOOTHING_FRAMES: usize = 10;

pub struct ColorExtractor {
    settings: ExtractSettings,
    edges: EdgeLeds,
    slots: Vec<Slot>,
    frame_size: (u32, u32),
    bars: BarDetector,
    history: VecDeque<Vec<Color>>,
    /// Area analysed in the last frame, normalised (x0, y0, x1, y1).
    last_area: [f32; 4],
}

impl ColorExtractor {
    pub fn new(settings: ExtractSettings) -> Self {
        Self {
            settings,
            edges: EdgeLeds::default(),
            slots: Vec::new(),
            frame_size: (0, 0),
            bars: BarDetector::new(),
            history: VecDeque::with_capacity(SMOOTHING_FRAMES + 1),
            last_area: [0.0, 0.0, 1.0, 1.0],
        }
    }

    /// Area analysed in the last frame (after black-bar detection), 0..1.
    pub fn last_area(&self) -> [f32; 4] {
        self.last_area
    }

    /// Apply new settings (config reload). Layout-affecting changes force a
    /// recompute and clear the smoothing history.
    pub fn update_settings(&mut self, s: ExtractSettings) {
        let layout_changed = s.lamp_count != self.settings.lamp_count
            || s.edges != self.settings.edges
            || s.edge_number != self.settings.edge_number
            || s.reverse != self.settings.reverse;
        if s.area != self.settings.area || s.auto_bars != self.settings.auto_bars {
            self.bars.reset();
        }
        self.settings = s;
        if layout_changed {
            self.frame_size = (0, 0);
            self.history.clear();
        }
    }

    /// BGRA frame -> one color per LED, in strip order.
    pub fn extract(&mut self, data: &[u8], pitch: u32, width: u32, height: u32) -> Vec<Color> {
        let s = self.settings;
        if self.frame_size != (width, height) {
            self.frame_size = (width, height);
            self.edges = resolve_edges(s.edges, s.lamp_count, s.edge_number, width, height);
            self.slots = led_slots(self.edges, s.edge_number, s.reverse);
            self.history.clear();
            self.bars.reset();
            log::info!(
                "LED layout L{} T{} R{} B{} ({}x{})",
                self.edges.left, self.edges.top, self.edges.right, self.edges.bottom, width, height
            );
        }
        if width == 0 || height == 0 {
            return vec![(0, 0, 0); self.slots.len()];
        }

        let f = Frame { data, pitch, w: width, h: height };
        let mut area = area_rect(s.area, width as f32, height as f32);
        if s.auto_bars {
            area = self.bars.update(&f, area);
        }
        self.last_area = [
            area.x0 / width as f32,
            area.y0 / height as f32,
            area.x1 / width as f32,
            area.y1 / height as f32,
        ];
        if area.w() < 4.0 || area.h() < 4.0 {
            return vec![(0, 0, 0); self.slots.len()];
        }

        let colors = match s.mapping {
            Mapping::Edges => map_edges(&f, area, &self.slots, s.depth),
            Mapping::Radial => map_radial(&f, area, &self.slots, s.shape, s.region_size, s.radial_band),
            Mapping::Average => map_average(&f, area, self.slots.len()),
            Mapping::Dominant => map_dominant(&f, area, self.slots.len()),
        };

        if s.smoothing {
            self.history.push_back(colors);
            if self.history.len() > SMOOTHING_FRAMES {
                self.history.pop_front();
            }
            self.averaged_colors()
        } else {
            colors
        }
    }

    fn averaged_colors(&self) -> Vec<Color> {
        let frames = self.history.len() as u32;
        let n = self.history.back().map_or(0, |v| v.len());
        (0..n)
            .map(|i| {
                let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
                for fr in &self.history {
                    if let Some(c) = fr.get(i) {
                        r += c.0 as u32;
                        g += c.1 as u32;
                        b += c.2 as u32;
                    }
                }
                ((r / frames) as u8, (g / frames) as u8, (b / frames) as u8)
            })
            .collect()
    }
}

// ───────────────────────── tests ─────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 3440;
    const H: u32 = 1440;

    /// Gradient frame: R = x, G = y, B = 128. Optional black pillarbox of `bar` px.
    fn frame(bar: u32) -> Vec<u8> {
        let mut d = vec![0u8; (W * H * 4) as usize];
        for y in 0..H {
            for x in 0..W {
                if x < bar || x >= W - bar {
                    continue;
                }
                let o = ((y * W + x) * 4) as usize;
                d[o] = 128;
                d[o + 1] = (y * 255 / (H - 1)) as u8;
                d[o + 2] = (x * 255 / (W - 1)) as u8;
            }
        }
        d
    }

    fn settings() -> ExtractSettings {
        ExtractSettings {
            lamp_count: 75,
            edges: EdgeLeds { left: 17, top: 41, right: 17, bottom: 0 },
            smoothing: false,
            ..Default::default()
        }
    }

    fn run(s: ExtractSettings, data: &[u8]) -> Vec<Color> {
        ColorExtractor::new(s).extract(data, W * 4, W, H)
    }

    #[test]
    fn edges_order_and_reverse() {
        let d = frame(0);
        for rev in [false, true] {
            let out = run(ExtractSettings { reverse: rev, ..settings() }, &d);
            assert_eq!(out.len(), 75);
            let (s1, top, s2) = (&out[..17], &out[17..58], &out[58..]);
            assert!(s1[0].1 > s1[16].1, "first side goes bottom -> top");
            assert!(s2[0].1 < s2[16].1, "last side goes top -> bottom");
            assert!(top.iter().all(|c| c.1 < 40), "top reads the top");
            if rev {
                assert!(top[0].0 > top[40].0);
                assert!(s1.iter().all(|c| c.0 > 220), "starts on the right");
            } else {
                assert!(top[0].0 < top[40].0);
                assert!(s1.iter().all(|c| c.0 < 35), "starts on the left");
            }
        }
    }

    #[test]
    fn depth_controls_how_far_in() {
        let d = frame(0);
        let shallow = run(ExtractSettings { depth: 0.02, ..settings() }, &d);
        let deep = run(ExtractSettings { depth: 0.4, ..settings() }, &d);
        // left side: deeper strip reaches further right -> higher R
        assert!(deep[8].0 > shallow[8].0 + 20);
    }

    #[test]
    fn pillarbox_needs_area_or_detection() {
        let bar = (W - H * 16 / 9) / 2; // 16:9 video on 21:9: 440 px bars
        let d = frame(bar);
        // Full screen: side LEDs see only black.
        let out = run(settings(), &d);
        assert!(out[..17].iter().all(|c| *c == (0, 0, 0)));
        // 16:9 preset: side LEDs see the picture.
        let out = run(ExtractSettings { area: Area::Aspect(16.0 / 9.0), ..settings() }, &d);
        assert!(out[..17].iter().all(|c| c.2 == 128), "{:?}", &out[..3]);
        // Automatic detection (bars must be stable for a moment).
        let mut ex = ColorExtractor::new(ExtractSettings { auto_bars: true, ..settings() });
        ex.extract(&d, W * 4, W, H);
        std::thread::sleep(BAR_STABLE_GROW + Duration::from_millis(50));
        let out = ex.extract(&d, W * 4, W, H);
        assert!(out[..17].iter().all(|c| c.2 == 128), "{:?}", &out[..3]);
        // A fully black frame keeps the detected area.
        let black = vec![0u8; (W * H * 4) as usize];
        ex.extract(&black, W * 4, W, H);
        assert_eq!(ex.bars.active.1 > 0.1, true);
    }

    #[test]
    fn radial_follows_direction() {
        let d = frame(0);
        for shape in [Shape::Circle, Shape::Rect(1.0), Shape::Rect(16.0 / 9.0)] {
            let s = ExtractSettings { mapping: Mapping::Radial, shape, region_size: 0.5, ..settings() };
            let out = run(s, &d);
            let left = &out[..17];
            let top = &out[17..58];
            assert!(left.iter().all(|c| c.0 < 128), "{:?}", shape);
            assert!(top.iter().all(|c| c.1 < 128), "{:?}", shape);
            assert!(top[0].0 < top[40].0, "top goes left -> right");
        }
    }

    #[test]
    fn average_and_dominant() {
        let d = frame(0);
        let avg = run(ExtractSettings { mapping: Mapping::Average, ..settings() }, &d);
        assert!(avg.windows(2).all(|w| w[0] == w[1]));
        assert!((avg[0].0 as i32 - 127).abs() < 6);
        // Dominant: mostly dark grey with a vivid red block (~10% of the screen).
        let mut g = vec![30u8; (W * H * 4) as usize];
        for y in 420..1020 {
            for x in 1320..2120 {
                let o = ((y * W + x) * 4) as usize;
                g[o] = 0;
                g[o + 1] = 0;
                g[o + 2] = 255;
            }
        }
        let dom = run(ExtractSettings { mapping: Mapping::Dominant, ..settings() }, &g);
        assert_eq!(dom[0], (255, 0, 0));
    }
}
