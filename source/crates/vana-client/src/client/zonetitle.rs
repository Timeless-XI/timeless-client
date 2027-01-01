//! Timeless XI (ours, not retail): the zone title. On every zone-in (seamless crossings too), the region in small
//! tracked capitals between two hairlines that draw outward, and the zone's name beneath in a large serif, ivory with
//! a soft dark halo (owner's pick: "A · Engraved serif", 2026-12-14). It fades in, holds about three seconds and
//! fades out, in the upper third of the screen, centred.

use egui::{Color32, FontFamily, FontId, Pos2, Rect, Stroke, pos2, text::LayoutJob, vec2};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Instant;

/// Fade in, hold, fade out (seconds).
const FADE_IN: f32 = 0.6;
const HOLD: f32 = 3.0;
const FADE_OUT: f32 = 0.8;
/// The hairlines draw outward over this long.
const LINES: f32 = 0.8;
/// The ivory of the zone's name and of the region line.
const ZONE_INK: [u8; 3] = [0xfb, 0xf6, 0xea];
const REGION_INK: [u8; 3] = [0xef, 0xe7, 0xd6];

const REGIONS_JSON: &str = include_str!("../../assets/timeless/zone_regions.json");

#[derive(serde::Deserialize)]
struct RegionFile {
    regions: HashMap<u32, String>,
    zones: HashMap<u16, u32>,
}

fn regions() -> &'static RegionFile {
    static R: OnceLock<RegionFile> = OnceLock::new();
    R.get_or_init(|| {
        serde_json::from_str(REGIONS_JSON).unwrap_or_else(|e| {
            log::error!("zone_regions.json: {e}");
            RegionFile { regions: HashMap::new(), zones: HashMap::new() }
        })
    })
}

/// A zone's region name (its conquest region, a city, Dynamis...), None where none is known.
pub fn region(zone: u16) -> Option<&'static str> {
    if matches!(zone, 300 | 301) {
        return Some("The Meridian Isles");
    }
    let r = regions();
    r.zones.get(&zone).and_then(|id| r.regions.get(id)).map(String::as_str)
}

/// The title showing (or about to).
#[derive(Default)]
pub struct ZoneTitle {
    shown: Option<(Option<String>, String, Instant)>,
}

impl ZoneTitle {
    /// A zone-in: show `zone`'s title, its name as the area line has it.
    pub fn show(&mut self, zone: u16, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        self.shown = Some((region(zone).map(str::to_string), name.to_string(), Instant::now()));
    }

    /// Whether it is on screen (the caller keeps frames coming while it is).
    pub fn active(&self) -> bool {
        self.shown.as_ref().is_some_and(|(_, _, at)| at.elapsed().as_secs_f32() < FADE_IN + HOLD + FADE_OUT)
    }

    /// Draws it this frame over the world, under every window. `hidden`: the interface is hidden (it keeps time).
    pub fn draw(&mut self, ctx: &egui::Context, hidden: bool) {
        let Some((region, zone, at)) = self.shown.as_ref() else { return };
        let t = at.elapsed().as_secs_f32();
        let Some(alpha) = alpha_at(t) else {
            self.shown = None;
            return;
        };
        if hidden || alpha <= 0.0 {
            return;
        }
        let screen = ctx.content_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("zone title")));
        draw_title(&p, screen, region.as_deref(), zone, alpha, t);
        ctx.request_repaint();
    }
}

/// Its opacity `t` seconds in (smoothstep in and out, a little rise as it comes in); None once over.
fn alpha_at(t: f32) -> Option<f32> {
    let s = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if t < FADE_IN {
        Some(s(t / FADE_IN))
    } else if t < FADE_IN + HOLD {
        Some(1.0)
    } else if t < FADE_IN + HOLD + FADE_OUT {
        Some(1.0 - s((t - FADE_IN - HOLD) / FADE_OUT))
    } else {
        None
    }
}

fn ink(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 255.0).round() as u8)
}

/// Text with a soft dark halo: a few dark copies around it (near, then wide and faint), then the ink.
fn haloed(p: &egui::Painter, at: Pos2, job: LayoutJob, colour: Color32, alpha: f32, size: f32) {
    let g = p.layout_job(job);
    let dark = |a: f32| Color32::from_rgba_unmultiplied(0, 0, 0, (a * alpha * 255.0).round() as u8);
    let wide = (size * 0.06).max(1.5);
    let near = (size * 0.025).max(1.0);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        p.galley_with_override_text_color(at + vec2(a.cos(), a.sin()) * wide + vec2(0.0, wide * 0.5), g.clone(), dark(0.09));
    }
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        p.galley_with_override_text_color(at + vec2(a.cos(), a.sin()) * near, g.clone(), dark(0.28));
    }
    p.galley_with_override_text_color(at, g, colour);
}

fn job(text: &str, family: &str, size: f32, spacing: f32) -> LayoutJob {
    let mut j = LayoutJob::default();
    j.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::new(size, FontFamily::Name(family.into())),
            extra_letter_spacing: spacing,
            color: Color32::WHITE,
            ..Default::default()
        },
    );
    j
}

/// A hairline fading out toward `faded` (its far end), `len` of its full length drawn from `solid`.
fn hairline(p: &egui::Painter, solid: Pos2, faded: Pos2, len: f32, colour: Color32, width: f32) {
    let end = solid + (faded - solid) * len.clamp(0.0, 1.0);
    let n = 12;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let k = 1.0 - (a + b) * 0.5;
        let c = colour.gamma_multiply(k);
        p.line_segment([solid + (end - solid) * a, solid + (end - solid) * b], Stroke::new(width, c));
    }
}

fn draw_title(p: &egui::Painter, screen: Rect, region: Option<&str>, zone: &str, alpha: f32, t: f32) {
    let h = screen.height();
    // Owner (2026-12-15): mock A, its type 15% smaller, over a faint black band (mock F's, at ~12%).
    let zone_size = (h * 0.095 * 0.85).clamp(24.0, 102.0);
    let region_size = (h * 0.027 * 0.85).clamp(10.0, 29.0);
    let rise = (1.0 - (t / FADE_IN).clamp(0.0, 1.0)) * h * 0.007;
    let top = screen.top() + h * 0.183 + rise;
    let cx = screen.center().x;
    let rj = region.map(|r| job(&r.to_uppercase(), super::modern::ZONE_CAPS, region_size, region_size * 0.32));
    let rw = rj.as_ref().map(|j| p.layout_job(j.clone()).size());
    let zj = job(zone, super::modern::TITLE_SERIF, zone_size, zone_size * 0.02);
    let zw = p.layout_job(zj.clone()).size();
    let block = rw.map_or(0.0, |w| w.y + region_size * 0.35) + zw.y;
    band(p, screen, top - region_size * 0.9, top + block + region_size * 0.6, alpha * BAND);
    let mut y = top;
    if let (Some(j), Some(w)) = (rj, rw) {
        let at = pos2(cx - w.x * 0.5, y);
        haloed(p, at, j, ink(REGION_INK, alpha), alpha, region_size);
        // The hairlines either side, drawn outward from the word.
        let mid = y + w.y * 0.52;
        let gap = region_size * 0.8;
        let len = region_size * 4.1;
        let k = (t / LINES).clamp(0.0, 1.0);
        let grow = 1.0 - (1.0 - k) * (1.0 - k);
        let colour = ink(REGION_INK, alpha * 0.9);
        let width = (region_size * 0.055).max(1.0);
        hairline(p, pos2(cx - w.x * 0.5 - gap, mid), pos2(cx - w.x * 0.5 - gap - len, mid), grow, colour, width);
        hairline(p, pos2(cx + w.x * 0.5 + gap, mid), pos2(cx + w.x * 0.5 + gap + len, mid), grow, colour, width);
        y += w.y + region_size * 0.35;
    }
    haloed(p, pos2(cx - zw.x * 0.5, y), zj, ink(ZONE_INK, alpha), alpha, zone_size);
}

/// The band's darkness at full opacity (owner: very faint, 10-15%; 12% with soft edges was invisible in game).
const BAND: f32 = 0.22;

/// A full-width black band from `y0` to `y1` at `a` opacity, its top and bottom quarters and its ends fading out.
fn band(p: &egui::Painter, screen: Rect, y0: f32, y1: f32, a: f32) {
    if a <= 0.0 || y1 <= y0 {
        return;
    }
    let (x0, x1) = (screen.left(), screen.right());
    let w = x1 - x0;
    let edge = (y1 - y0) * 0.12;
    let ys = [y0, y0 + edge, y1 - edge, y1];
    let xs = [x0, x0 + w * 0.08, x1 - w * 0.08, x1];
    let mut mesh = egui::Mesh::default();
    for (j, &y) in ys.iter().enumerate() {
        for (i, &x) in xs.iter().enumerate() {
            let k = if (1..=2).contains(&j) && (1..=2).contains(&i) { 1.0 } else { 0.0 };
            mesh.colored_vertex(pos2(x, y), Color32::from_rgba_unmultiplied(0, 0, 0, (a * k * 255.0).round() as u8));
        }
    }
    for j in 0..3u32 {
        for i in 0..3u32 {
            let q = j * 4 + i;
            mesh.add_triangle(q, q + 1, q + 5);
            mesh.add_triangle(q, q + 5, q + 4);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_known() {
        assert_eq!(region(110), Some("Derfland"));
        assert_eq!(region(245), Some("Jeuno"));
        assert_eq!(region(100), Some("Ronfaure"));
        assert_eq!(region(65535), None);
    }

    #[test]
    fn timing() {
        assert_eq!(alpha_at(0.0), Some(0.0));
        assert_eq!(alpha_at(FADE_IN + 1.0), Some(1.0));
        assert!(alpha_at(FADE_IN + HOLD + FADE_OUT * 0.5).is_some_and(|a| a > 0.0 && a < 1.0));
        assert_eq!(alpha_at(FADE_IN + HOLD + FADE_OUT + 0.01), None);
    }
}
