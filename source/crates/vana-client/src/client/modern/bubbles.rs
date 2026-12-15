//! Timeless XI: speech bubbles (owner 2026-12-10, "Chat window ideas" 7): what a party member (and, set so, someone
//! using Say) says floats over them for a few seconds. The chat window notes the lines (chat.rs panel); the name
//! plates note where each speaker's plate stands this frame (client/mod.rs name_plates); the bubbles draw under the
//! windows. Owner 2026-12-14: food, items and buffs float over whoever used them too (combat.rs quiet lines), in
//! their battle colour, several in a row stacking up to three lines.

use super::Modern;
use egui::{Color32, FontId, Id, LayerId, Order, Rect, pos2, vec2};
use std::collections::HashMap;
use std::sync::Mutex;

/// The most shown at once.
const MOST: usize = 10;

struct Said {
    name: String,
    text: String,
    colour: Color32,
    /// When it came (the UI clock); NaN until the next draw for one added from the battle messages.
    at: f64,
    /// A food / item / buff line (combat.rs), not speech: its text in its own colour.
    effect: bool,
    born: std::time::Instant,
}

/// Effect lines from one person this close together (seconds) stack in one bubble.
const STACK: f64 = 2.5;

#[derive(Default)]
struct Inner {
    said: Vec<Said>,
    /// Where each speaker's plate is this frame (game pixels: its centre, its top).
    spots: HashMap<String, (f32, f32)>,
}

#[derive(Default)]
pub struct Bubbles(Mutex<Inner>);

/// How long a line shows: longer lines a little longer.
fn life(text: &str) -> f64 {
    (4.5 + text.chars().count() as f64 * 0.06).min(9.0)
}

impl Bubbles {
    /// `name` said `text` (their latest replaces the one before).
    pub fn say(&self, name: &str, text: &str, colour: Color32, now: f64) {
        let mut s = self.0.lock().unwrap();
        s.said.retain(|b| b.name != name);
        s.said.push(Said {
            name: name.into(),
            text: text.into(),
            colour,
            at: now,
            effect: false,
            born: std::time::Instant::now(),
        });
        if s.said.len() > MOST {
            s.said.remove(0);
        }
    }

    /// A food, item or buff line over `name` (combat.rs, which has no UI clock: it starts at the next draw). One
    /// close after another from the same person stacks (the newest three lines).
    pub fn add_line(&self, name: &str, text: &str, colour: Color32) {
        if text.is_empty() {
            return;
        }
        let mut s = self.0.lock().unwrap();
        if let Some(b) =
            s.said.iter_mut().find(|b| b.name == name && b.effect && b.born.elapsed().as_secs_f64() < STACK)
        {
            let mut lines: Vec<&str> = b.text.lines().collect();
            lines.push(text);
            let keep = lines.len().saturating_sub(3);
            b.text = lines[keep..].join("\n");
            b.colour = colour;
            b.at = f64::NAN;
            b.born = std::time::Instant::now();
            return;
        }
        s.said.retain(|b| b.name != name);
        s.said.push(Said {
            name: name.into(),
            text: text.into(),
            colour,
            at: f64::NAN,
            effect: true,
            born: std::time::Instant::now(),
        });
        if s.said.len() > MOST {
            s.said.remove(0);
        }
    }

    /// The name plates are about to be placed: last frame's spots go.
    pub fn begin(&self) {
        let mut s = self.0.lock().unwrap();
        s.spots.clear();
    }

    /// Whether `name` has a bubble waiting (the plates only note those).
    pub fn wants(&self, name: &str) -> bool {
        self.0.lock().unwrap().said.iter().any(|b| b.name == name)
    }

    /// `name`'s plate stands at `x`, its top at `top` (game pixels).
    pub fn spot(&self, name: &str, x: f32, top: f32) {
        self.0.lock().unwrap().spots.insert(name.to_string(), (x, top));
    }

    /// The bubbles over their speakers, under the windows; `size` the chat font's.
    pub fn draw(&self, ctx: &egui::Context, m: &Modern, now: f64, size: f32) {
        let mut s = self.0.lock().unwrap();
        for b in s.said.iter_mut().filter(|b| b.at.is_nan()) {
            b.at = now;
        }
        s.said.retain(|b| now - b.at < life(&b.text));
        if s.said.is_empty() {
            return;
        }
        let ppp = ctx.pixels_per_point();
        let painter = ctx.layer_painter(LayerId::new(Order::Background, Id::unique("speech bubbles")));
        let font = FontId::proportional((size * 0.95).max(11.0));
        for b in &s.said {
            let Some(&(x, top)) = s.spots.get(&b.name) else { continue };
            let age = now - b.at;
            // In over a fifth of a second, out over the last second.
            let a = ((age / 0.2).min(1.0) * ((life(&b.text) - age) / 1.0).min(1.0)).clamp(0.0, 1.0) as f32;
            let rise = (1.0 - (age / 0.2).min(1.0) as f32) * 6.0;
            let (f, c) = if b.effect {
                (FontId::proportional((size * 0.85).max(10.0)), b.colour.gamma_multiply(a))
            } else {
                (font.clone(), m.theme.color("text").gamma_multiply(a))
            };
            let g = painter.layout(b.text.clone(), f, c, 240.0);
            let pad = vec2(9.0, 6.0);
            let (cx, bottom) = (x / ppp, top / ppp - 10.0 + rise);
            let r = Rect::from_min_size(
                pos2(cx - g.size().x / 2.0 - pad.x, bottom - g.size().y - 2.0 * pad.y),
                g.size() + 2.0 * pad,
            );
            let fill = Color32::from_rgb(0x16, 0x13, 0x10).gamma_multiply(0.9 * a);
            let edge = egui::Stroke::new(1.0, b.colour.gamma_multiply(0.75 * a));
            painter.rect_filled(r, 8.0, fill);
            painter.rect_stroke(r, 8.0, edge, egui::StrokeKind::Inside);
            // The tail down to the speaker.
            let tail = vec![pos2(cx - 6.0, r.max.y - 0.5), pos2(cx + 6.0, r.max.y - 0.5), pos2(cx, r.max.y + 7.0)];
            painter.add(egui::Shape::convex_polygon(tail, fill, egui::Stroke::NONE));
            painter.line_segment([pos2(cx - 6.0, r.max.y), pos2(cx, r.max.y + 7.0)], edge);
            painter.line_segment([pos2(cx + 6.0, r.max.y), pos2(cx, r.max.y + 7.0)], edge);
            painter.galley(r.min + pad, g, Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_line_replaces() {
        let b = Bubbles::default();
        b.say("Koru", "pull", Color32::WHITE, 1.0);
        b.say("Koru", "pulling now", Color32::WHITE, 2.0);
        assert!(b.wants("Koru") && !b.wants("Raven"));
        assert_eq!(b.0.lock().unwrap().said.len(), 1);
        assert!(life("hi") < life(&"x".repeat(60)));
    }

    /// Food and buff lines start at the next draw, and stack (three at most) when close together.
    #[test]
    fn effect_lines_stack() {
        let b = Bubbles::default();
        b.add_line("Lucan", "Lucan uses a Sole Sushi.", Color32::WHITE);
        b.add_line("Lucan", "Lucan gains the effect of Food.", Color32::WHITE);
        b.add_line("Lucan", "Ulgrim gains the effect of Protect.", Color32::WHITE);
        b.add_line("Lucan", "Ehima gains the effect of Protect.", Color32::WHITE);
        {
            let s = b.0.lock().unwrap();
            assert_eq!(s.said.len(), 1);
            assert_eq!(s.said[0].text.lines().count(), 3);
            assert!(s.said[0].at.is_nan() && s.said[0].text.starts_with("Lucan gains"));
        }
        // Speech replaces it.
        b.say("Lucan", "thanks", Color32::WHITE, 5.0);
        assert!(!b.0.lock().unwrap().said[0].effect);
    }
}
