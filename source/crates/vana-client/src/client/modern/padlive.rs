//! Timeless XI: the Controller window's live view (owner 2026-12-12): our own controller art (assets/timeless/pad,
//! rendered from the approved drawing), lit as the pad is used. A pressed button glows amber, a trigger fills from the
//! bottom with its percentage, a stick's cap moves with it (an amber ring and a line from the middle once it's past
//! the dead zone, whose dashed ring is drawn in its well). The buttons are the pad's own, before any mapping.

use super::super::gamepad::Pad;
use egui::{Align2, Color32, Context, FontId, Id, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, Ui, pos2, vec2};

const BASE: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_base.png");
const CAP: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_cap.png");
const HOT: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_hot.png");
const GLOW: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_glow.png");
const LT: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_lt.png");
const RT: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_rt.png");
const LB: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_lb.png");
const RB: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_rb.png");
/// Timeless View's look: pewter trim, the hourglass's gold sand for what's lit (theme "tp").
const BASE_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_base_tl.png");
const HOT_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_hot_tl.png");
const LT_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_lt_tl.png");
const RT_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_rt_tl.png");
const LB_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_lb_tl.png");
const RB_TL: &[u8] = include_bytes!("../../../assets/timeless/pad/pad_rb_tl.png");

/// Where each layer sits in the drawing's units (780 x 560; the sprites are 1.5 px a unit).
const BASE_RECT: [f32; 4] = [56.67, 28.0, 722.67, 560.0];
const LT_RECT: [f32; 4] = [179.33, 28.0, 307.33, 98.67];
const RT_RECT: [f32; 4] = [472.67, 28.0, 600.67, 98.67];
const LB_RECT: [f32; 4] = [162.0, 78.0, 320.0, 132.67];
const RB_RECT: [f32; 4] = [460.0, 78.0, 618.0, 132.67];

/// The pad's buttons as the gamepad reads them (gamepad::VIRTUAL): B, X, Y, A, d-pad right, left, up, down, LB, LT,
/// L3, RB, RT, R3, Start (Menu), Back (View).
mod b {
    pub const B: u8 = 0;
    pub const X: u8 = 1;
    pub const Y: u8 = 2;
    pub const A: u8 = 3;
    pub const RIGHT: u8 = 4;
    pub const LEFT: u8 = 5;
    pub const UP: u8 = 6;
    pub const DOWN: u8 = 7;
    pub const LB: u8 = 8;
    pub const LT: u8 = 9;
    pub const L3: u8 = 10;
    pub const RB: u8 = 11;
    pub const RT: u8 = 12;
    pub const R3: u8 = 13;
    pub const MENU: u8 = 14;
    pub const VIEW: u8 = 15;
}

/// What's lit: the first mock's amber (Modern), or the hourglass's gold sand (Timeless View, theme "tp"); and its pale
/// rim. Also the window's lit text and row marks.
pub fn accent(timeless: bool) -> Color32 {
    if timeless { Color32::from_rgb(0xf0, 0xc4, 0x6e) } else { Color32::from_rgb(0xff, 0xa8, 0x3a) }
}
fn accent_pale(timeless: bool) -> Color32 {
    if timeless { Color32::from_rgb(0xfb, 0xec, 0xcb) } else { Color32::from_rgb(0xff, 0xe2, 0xb0) }
}
const DARK_INK: Color32 = Color32::from_rgb(0x3a, 0x21, 0x08);
const LABEL: Color32 = Color32::from_rgb(0x9a, 0xa3, 0xb5);
const DEAD_RING: Color32 = Color32::from_rgb(0x8f, 0xb2, 0xe6);
/// How far a stick's cap travels at full push, in drawing units.
const TRAVEL: f32 = 28.0;

fn decode(png_bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut d = png::Decoder::new(std::io::Cursor::new(png_bytes));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0u8; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Some(egui::ColorImage::from_rgba_unmultiplied([info.width as usize, info.height as usize], &buf))
}

/// A layer's texture, decoded once and kept in egui's memory.
fn texture(ctx: &Context, key: &str, png_bytes: &[u8]) -> Option<TextureHandle> {
    let id = Id::unique(("tl pad live", key));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let t = ctx.load_texture(key, decode(png_bytes)?, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// What the view shows: the pad (None: no pad, drawn at rest), the dead zone (0 ..= 1) and the marks to use.
pub struct View<'a> {
    pub pad: Option<&'a Pad>,
    pub dead: f32,
    pub ps: bool,
    /// Timeless View: its art and colors.
    pub timeless: bool,
}

/// The view's height for a width.
pub fn height(width: f32) -> f32 {
    width * (BASE_RECT[3] - BASE_RECT[1]) / (BASE_RECT[2] - BASE_RECT[0])
}

/// A trigger's pull, 0 ..= 1: its axis, or full when it only reports as a button.
pub fn trigger(pad: &Pad, right: bool) -> f32 {
    let (axis, button) = if right { (pad.axes[5], b::RT) } else { (pad.axes[4], b::LT) };
    if axis > 0.01 {
        axis.clamp(0.0, 1.0)
    } else if pad.buttons.contains(&button) {
        1.0
    } else {
        0.0
    }
}

/// Draws the controller `width` wide.
pub fn draw(ui: &mut Ui, v: &View, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height(width)), Sense::hover());
    let p = ui.painter_at(rect.expand(4.0));
    let tl = v.timeless;
    let (amber, amber_pale) = (accent(tl), accent_pale(tl));
    // The look's layers (texture key, bytes).
    let pick = |key: &'static str, modern: &'static [u8], timeless: &'static [u8]| {
        if tl { (if key == "base" { "base tl" } else { key }, timeless) } else { (key, modern) }
    };
    let (base_key, base_png) = pick("base", BASE, BASE_TL);
    let ctx = ui.ctx().clone();
    let k = width / (BASE_RECT[2] - BASE_RECT[0]);
    let at = |x: f32, y: f32| pos2(rect.min.x + (x - BASE_RECT[0]) * k, rect.min.y + (y - BASE_RECT[1]) * k);
    let r4 = |r: [f32; 4]| Rect::from_min_max(at(r[0], r[1]), at(r[2], r[3]));
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let image = |key: &str, bytes: &[u8], r: Rect, uv: Rect, tint: Color32| {
        if let Some(t) = texture(&ctx, key, bytes) {
            p.image(t.id(), r, uv, tint);
        }
    };
    let glow = |c: Pos2, size: f32, alpha: f32| {
        let r = Rect::from_center_size(c, vec2(size, size) * k);
        image("glow", GLOW, r, full, amber.gamma_multiply(alpha));
    };
    let down = |n: u8| v.pad.is_some_and(|pad| pad.buttons.contains(&n));
    let font = |size: f32| FontId::proportional((size * k).max(9.0));

    image(base_key, base_png, rect, full, Color32::WHITE);

    // Triggers: the fill rises from the bottom with the pull, its percentage on it.
    let names = if v.ps { ["L2", "R2", "L1", "R1"] } else { ["LT", "RT", "LB", "RB"] };
    for (i, (key, bytes, tl_bytes, r, label_at)) in
        [("lt", LT, LT_TL, LT_RECT, (243.0, 66.0)), ("rt", RT, RT_TL, RT_RECT, (537.0, 66.0))].into_iter().enumerate()
    {
        let (key, bytes) = if tl { (if i == 0 { "lt tl" } else { "rt tl" }, tl_bytes) } else { (key, bytes) };
        let f = v.pad.map_or(0.0, |pad| trigger(pad, i == 1));
        let r = r4(r);
        if f > 0.02 {
            let shown = Rect::from_min_max(pos2(r.min.x, r.max.y - r.height() * f), r.max);
            let uv = Rect::from_min_max(pos2(0.0, 1.0 - f), pos2(1.0, 1.0));
            image(key, bytes, shown, uv, Color32::WHITE);
            glow(at(label_at.0, label_at.1 + 8.0), 120.0, 0.25 * f);
        }
        let (text, ink) = match f {
            f if f > 0.02 => (format!("{} {:.0}%", names[i], f * 100.0), if f > 0.55 { DARK_INK } else { amber_pale }),
            _ => (names[i].to_string(), LABEL),
        };
        p.text(at(label_at.0, label_at.1), Align2::CENTER_CENTER, text, font(14.0), ink);
    }

    // Bumpers: lit whole while held.
    for (key, bytes, tl_bytes, r, button, name, label_at) in [
        ("lb", LB, LB_TL, LB_RECT, b::LB, names[2], (247.0, 99.0)),
        ("rb", RB, RB_TL, RB_RECT, b::RB, names[3], (533.0, 99.0)),
    ] {
        let (key, bytes) = if tl { (if key == "lb" { "lb tl" } else { "rb tl" }, tl_bytes) } else { (key, bytes) };
        let lit = down(button);
        if lit {
            glow(at(label_at.0, label_at.1), 110.0, 0.35);
            image(key, bytes, r4(r), full, Color32::WHITE);
        }
        p.text(at(label_at.0, label_at.1), Align2::CENTER_CENTER, name, font(12.0), if lit { DARK_INK } else { LABEL });
    }

    // View and Menu: an amber glow and rim.
    for (button, x) in [(b::VIEW, 330.0), (b::MENU, 450.0)] {
        if down(button) {
            let c = at(x, 224.0);
            glow(c, 70.0, 0.6);
            let r = Rect::from_center_size(c, vec2(28.0, 16.0) * k);
            p.rect_filled(r, 8.0 * k, amber.gamma_multiply(0.35));
            p.rect_stroke(r, 8.0 * k, Stroke::new(1.5, amber_pale), egui::StrokeKind::Middle);
        }
    }

    // D-pad: the pressed arm lit, with its arrow.
    let pad_c = (196.0, 232.0);
    for (button, (dx, dy)) in
        [(b::UP, (0.0, -1.0)), (b::DOWN, (0.0, 1.0)), (b::LEFT, (-1.0, 0.0)), (b::RIGHT, (1.0, 0.0))]
    {
        if !down(button) {
            continue;
        }
        let (cx, cy) = (pad_c.0 + dx * 30.0, pad_c.1 + dy * 30.0);
        glow(at(cx, cy), 60.0, 0.55);
        let (hw, hh) = if dx == 0.0 { (14.0, 16.5) } else { (16.5, 14.0) };
        let r = Rect::from_min_max(at(cx - hw, cy - hh), at(cx + hw, cy + hh));
        p.rect_filled(r, 3.0 * k, amber.gamma_multiply(0.55));
        p.rect_stroke(r, 3.0 * k, Stroke::new(1.2, amber_pale), egui::StrokeKind::Middle);
        let tip = at(pad_c.0 + dx * 38.0, pad_c.1 + dy * 38.0);
        let base = at(pad_c.0 + dx * 29.0, pad_c.1 + dy * 29.0);
        let side = vec2(-dy, dx) * 6.0 * k;
        p.add(Shape::convex_polygon(vec![tip, base + side, base - side], amber_pale, Stroke::NONE));
    }

    // Face buttons: the pressed one hot, glowing, its mark dark on it.
    for (button, which, (x, y)) in [
        (b::Y, 'Y', (584.0, 194.0)),
        (b::X, 'X', (546.0, 232.0)),
        (b::B, 'B', (622.0, 232.0)),
        (b::A, 'A', (584.0, 270.0)),
    ] {
        let c = at(x, y);
        let lit = down(button);
        if lit {
            glow(c, 70.0, 0.75);
            let (key, bytes) = pick("hot", HOT, HOT_TL);
            let key = if tl { "hot tl" } else { key };
            image(key, bytes, Rect::from_center_size(c, vec2(60.0, 60.0) * k), full, Color32::WHITE);
        }
        mark(&p, c, 20.0 * k, which, v.ps, lit);
    }

    // Sticks: the dead zone's dashed ring in the well, the cap where the stick is; past the dead zone (or clicked) an
    // amber ring, and a line from the middle while it's pushed.
    for (cx, cy, ax, ay, click) in [(306.0, 314.0, 0usize, 1usize, b::L3), (474.0, 314.0, 2, 3, b::R3)] {
        let (x, y) = v.pad.map_or((0.0, 0.0), |pad| (pad.axes[ax], pad.axes[ay]));
        let push = x.hypot(y).min(1.0);
        let pushed = push > v.dead.max(0.02);
        let clicked = down(click);
        let mid = at(cx, cy);
        dashed_ring(&p, mid, TRAVEL * v.dead.clamp(0.05, 1.0) * k + 1.0, DEAD_RING.gamma_multiply(0.6));
        let n = if push > 1.0e-3 { push / x.hypot(y) } else { 0.0 };
        let off = vec2(x * n, -y * n) * TRAVEL * k;
        let cap = mid + off;
        if pushed {
            p.line_segment([mid, cap], Stroke::new(3.0 * k.max(0.6), amber.gamma_multiply(0.85)));
        }
        if pushed || clicked {
            glow(cap, 90.0, 0.3);
        }
        image("cap", CAP, Rect::from_center_size(cap, vec2(120.0, 120.0) * k), full, Color32::WHITE);
        if clicked {
            p.circle_filled(cap, 26.0 * k, amber.gamma_multiply(0.35));
        }
        if pushed || clicked {
            p.circle_stroke(cap, 35.0 * k, Stroke::new(2.5 * k.max(0.6), amber));
        }
    }
}

/// A face button's mark: the letter (Xbox) or the shape (PlayStation), in its color, dark while pressed.
fn mark(p: &egui::Painter, c: Pos2, r: f32, which: char, ps: bool, lit: bool) {
    let colour = match (ps, which) {
        (_, _) if lit => DARK_INK,
        (true, 'Y') => Color32::from_rgb(0x4f, 0xd1, 0xa0),
        (true, 'B') => Color32::from_rgb(0xf0, 0x5a, 0x5a),
        (true, 'A') => Color32::from_rgb(0x7f, 0xa8, 0xff),
        (true, _) => Color32::from_rgb(0xe8, 0x8c, 0xd8),
        (false, 'Y') => Color32::from_rgb(0xf2, 0xc9, 0x4c),
        (false, 'B') => Color32::from_rgb(0xf0, 0x5a, 0x5a),
        (false, 'A') => Color32::from_rgb(0x6c, 0xd0, 0x6a),
        (false, _) => Color32::from_rgb(0x5a, 0x9c, 0xf0),
    };
    if !ps {
        p.text(c + vec2(0.0, r * 0.04), Align2::CENTER_CENTER, which, FontId::proportional(r * 0.95), colour);
        return;
    }
    let st = Stroke::new((r * 0.09).max(1.2), colour);
    let s = r * 0.42;
    match which {
        'Y' => {
            let pts = vec![c + vec2(0.0, -s), c + vec2(s * 0.95, s * 0.7), c + vec2(-s * 0.95, s * 0.7)];
            p.add(Shape::closed_line(pts, st));
        }
        'B' => {
            p.circle_stroke(c, s, st);
        }
        'A' => {
            p.line_segment([c + vec2(-s, -s), c + vec2(s, s)], st);
            p.line_segment([c + vec2(s, -s), c + vec2(-s, s)], st);
        }
        _ => {
            p.rect_stroke(Rect::from_center_size(c, vec2(s * 1.7, s * 1.7)), 0.0, st, egui::StrokeKind::Middle);
        }
    }
}

/// A dashed circle (the dead zone).
fn dashed_ring(p: &egui::Painter, c: Pos2, r: f32, colour: Color32) {
    let n = 24;
    for i in 0..n {
        if i % 2 == 1 {
            continue;
        }
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        p.line_segment([c + vec2(a0.cos(), a0.sin()) * r, c + vec2(a1.cos(), a1.sin()) * r], Stroke::new(1.0, colour));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_art_decodes_and_fits() {
        for bytes in [BASE, CAP, HOT, GLOW, LT, RT, LB, RB, BASE_TL, HOT_TL, LT_TL, RT_TL, LB_TL, RB_TL] {
            assert!(decode(bytes).is_some());
        }
        // Timeless View's layers are the same size as Modern's (they share the rects).
        for (a, b) in [(BASE, BASE_TL), (HOT, HOT_TL), (LT, LT_TL), (RT, RT_TL), (LB, LB_TL), (RB, RB_TL)] {
            assert_eq!(decode(a).unwrap().size, decode(b).unwrap().size);
        }
        // The base is drawn at its rect's aspect (the sprites are 1.5 px a unit).
        let base = decode(BASE).unwrap();
        let (w, h) = (BASE_RECT[2] - BASE_RECT[0], BASE_RECT[3] - BASE_RECT[1]);
        assert!((base.size[0] as f32 / 1.5 - w).abs() < 2.0 && (base.size[1] as f32 / 1.5 - h).abs() < 2.0);
        assert!((height(400.0) - 400.0 * h / w).abs() < 0.01);
    }

    #[test]
    fn triggers_read_analog_or_digital() {
        let pad = Pad { buttons: vec![b::RT], axes: [0.0, 0.0, 0.0, 0.0, 0.7, 0.0] };
        assert!((trigger(&pad, false) - 0.7).abs() < 1.0e-6);
        assert_eq!(trigger(&pad, true), 1.0);
        assert_eq!(trigger(&Pad::default(), false), 0.0);
    }
}
