//! Software audio-reactive effects for the "Computer" sound source.
//!
//! The firmware's built-in rhythm mode (setLedEffect type 3) listens to the
//! controller's microphone, and on tested hardware the setComputerRhythm
//! (0x98) volume packets had no visible effect. So for PC audio we render the
//! effect here and stream it LED by LED over the same SC channel used by
//! screen sync: the microphone has no say, and any effect is possible.
//!
//! Input is the output device's peak level (0..100, ~25 Hz). It goes through
//! an automatic gain (so quiet and loud content both use the full range), a
//! fast-attack / slow-release envelope, and a simple beat detector.

use std::f32::consts::TAU;
use std::time::Instant;

pub type Rgb = (u8, u8, u8);

pub struct AudioFx {
    start: Instant,
    last: Instant,
    /// Smoothed level after gain, 0..1.
    env: f32,
    /// Slow average of the level (beat reference).
    slow: f32,
    /// Running peak used for automatic gain.
    agc_peak: f32,
    /// Flash intensity, decays after each beat.
    flash: f32,
    /// Free-running phase, advances faster with louder audio.
    phase: f32,
    /// Hue that drifts over time.
    hue: f32,
}

impl Default for AudioFx {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioFx {
    pub fn new() -> Self {
        let now = Instant::now();
        Self { start: now, last: now, env: 0.0, slow: 0.0, agc_peak: 0.2, flash: 0.0, phase: 0.0, hue: 0.0 }
    }

    /// Feed one peak reading (0..100). `gain` is the user intensity:
    /// below 1 the effect never reaches full scale, above 1 it saturates
    /// sooner (more reactive to quiet passages).
    pub fn update(&mut self, peak: u8, gain: f32) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().clamp(0.001, 0.2);
        self.last = now;

        let raw = peak as f32 / 100.0;

        // Automatic gain: follow peaks up immediately, let the reference
        // fall slowly (~5 s) so the effect adapts to the volume in use.
        if raw > self.agc_peak {
            self.agc_peak = raw;
        } else {
            self.agc_peak = (self.agc_peak - dt * 0.15 * self.agc_peak).max(0.05);
        }
        let level = (raw / self.agc_peak * gain.clamp(0.1, 5.0)).clamp(0.0, 1.0);

        // Fast attack, slower release.
        let k = if level > self.env { 0.6 } else { 1.0 - (-dt / 0.18).exp() };
        self.env += (level - self.env) * k;

        // Beat: level jumps clearly above the slow average.
        self.slow += (level - self.slow) * (1.0 - (-dt / 0.6).exp());
        if level > self.slow * 1.35 + 0.12 && self.flash < 0.35 {
            self.flash = 1.0;
        }
        self.flash = (self.flash - dt * 3.0).max(0.0);

        self.phase += dt * (0.15 + 1.6 * self.env);
        self.hue = (self.hue + dt * 0.03) % 1.0;
    }

    /// Current smoothed level (0..1), mainly for tests/diagnostics.
    #[allow(dead_code)]
    pub fn level(&self) -> f32 {
        self.env
    }

    /// Render `n` LED colors (strip order) for effect `index`.
    /// Indexes follow the GUI list: 0 Wave, 1 Pulse, 2 Spectrum, 3 Flash,
    /// 4 Gradient, 5 Chase, 6 Rainbow.
    pub fn render(&self, index: u8, n: usize) -> Vec<Rgb> {
        if n == 0 {
            return Vec::new();
        }
        let t = self.start.elapsed().as_secs_f32();
        let l = self.env;
        let pos = |i: usize| if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
        // Distance from the strip's center (= middle of the top edge on a
        // symmetric 3-sided layout), 0 at center .. 1 at both ends.
        let from_center = |i: usize| ((pos(i) - 0.5).abs() * 2.0).min(1.0);

        (0..n)
            .map(|i| {
                let p = pos(i);
                match index % 7 {
                    // Wave: travelling sine, amplitude follows the music.
                    0 => {
                        let w = 0.5 + 0.5 * ((p * 3.0 - self.phase) * TAU).sin();
                        hsv(self.hue + 0.5 + 0.1 * l, 1.0, l * (0.25 + 0.75 * w))
                    }
                    // Pulse: whole strip breathes with the level.
                    1 => hsv(self.hue, 1.0, l),
                    // Spectrum (VU): grows from the center to both ends,
                    // green -> yellow -> red, with a soft edge.
                    2 => {
                        let d = from_center(i);
                        let v = ((l - d) * 12.0).clamp(0.0, 1.0);
                        hsv(0.33 * (1.0 - d), 1.0, v)
                    }
                    // Flash: dim base color, white flash on each beat.
                    3 => {
                        let (r, g, b) = hsv(self.hue, 1.0, 0.08 + 0.3 * l);
                        let f = self.flash * self.flash;
                        mix((r, g, b), (255, 255, 255), f)
                    }
                    // Gradient: slowly moving gradient, brightness by level.
                    4 => hsv(self.hue + p * 0.35 + t * 0.02, 1.0, 0.1 + 0.9 * l),
                    // Chase: comets running from the center outwards,
                    // faster and brighter with the music.
                    5 => {
                        let d = from_center(i);
                        let x = (d * 4.0 - self.phase * 2.0).rem_euclid(1.0);
                        let tail = (1.0 - x).powi(4);
                        hsv(self.hue + 0.6, 0.9, tail * (0.2 + 0.8 * l))
                    }
                    // Rainbow: flowing rainbow, speed and brightness by level.
                    _ => hsv(p - self.phase * 0.5, 1.0, 0.15 + 0.85 * l),
                }
            })
            .collect()
    }
}

fn mix(a: Rgb, b: Rgb, f: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round().clamp(0.0, 255.0) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// h in turns (wraps), s and v in 0..1.
fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let h = h.rem_euclid(1.0) * 6.0;
    let v = v.clamp(0.0, 1.0);
    let s = s.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let to = |u: f32| ((u + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (to(r), to(g), to(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_dark_music_is_bright() {
        let mut fx = AudioFx::new();
        for _ in 0..50 {
            fx.update(0, 1.0);
        }
        for e in [1u8, 2] {
            assert!(fx.render(e, 75).iter().all(|c| c.0 < 10 && c.1 < 10 && c.2 < 10));
        }
        for _ in 0..10 {
            fx.update(60, 1.0);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(fx.level() > 0.8, "AGC should bring steady music near full scale");
        let vu = fx.render(2, 75);
        assert!(vu[37].1 > 200, "center lit");
        assert_eq!(fx.render(6, 75).len(), 75);
    }
}
