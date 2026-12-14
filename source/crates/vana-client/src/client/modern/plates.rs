//! Timeless XI: in the Timeless interface the name is retail's own font redrawn in HD instead (timeless::hdname).
//!
//! The modern name plates: the name in Inter Bold Italic with a dark outline, in retail's name colour and the target's
//! pulse, at retail's place and scale, depth-tested in the same UI pass so walls still hide them; retail's badges left
//! of the name and the master stars above it. No bars over heads (user, 2026-10-26). Each name is rasterized once per
//! size bucket and uploaded as a UI image; a frame only draws quads.

use super::super::game_ui::GameUi;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Raster heights (em, px): the smallest at or above the drawn size is used, so a plate is never minified much.
const BUCKETS: [f32; 4] = [16.0, 28.0, 48.0, 80.0];
/// The drawn em in retail plate units (times the plate's y scale): capitals as tall as retail's letters (about 10.6
/// units); the baseline below the anchor so the text's middle sits where retail's does.
const EM: f32 = 15.5;
const BASELINE: f32 = 8.8;
/// Extra space between letters, in em: retail's plates are widely set.
const TRACKING: f32 = 0.08;

/// A rasterized name: its image size, the text's left, right and baseline in it.
#[derive(Clone, Copy)]
struct Raster {
    w: u32,
    h: u32,
    left: f32,
    right: f32,
    baseline: f32,
}

fn metrics() -> &'static Mutex<HashMap<String, Raster>> {
    static M: OnceLock<Mutex<HashMap<String, Raster>>> = OnceLock::new();
    M.get_or_init(Default::default)
}

/// White text with a soft dark outline (straight alpha), padded for the italic overhang and the outline.
fn rasterize(text: &str, px: f32) -> Option<(Raster, Vec<u8>)> {
    let tracking = TRACKING;
    let font = FontRef::try_from_slice(super::theme::font("Inter-BoldItalic")?).ok()?;
    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    let r = (px / 10.0).max(1.5);
    let pad = (r + px * 0.25).ceil();
    let mut caret = 0.0f32;
    let mut prev = None;
    let mut glyphs = Vec::new();
    for c in text.chars() {
        let id = sf.glyph_id(c);
        if let Some(p) = prev {
            caret += sf.kern(p, id);
        }
        glyphs.push(id.with_scale_and_position(scale, point(pad + caret, pad + sf.ascent())));
        caret += sf.h_advance(id) + tracking * px;
        prev = Some(id);
    }
    let (w, h) = ((caret + 2.0 * pad).ceil() as usize, (sf.ascent() - sf.descent() + 2.0 * pad).ceil() as usize);
    let mut cov = vec![0f32; w * h];
    for g in glyphs {
        let Some(o) = font.outline_glyph(g) else { continue };
        let b = o.px_bounds();
        // Each covered pixel at its exact x, split between the two pixels it lands across.
        o.draw(|x, y, c| {
            let (sx, py) = (b.min.x + x as f32, b.min.y as i32 + y as i32);
            let (px, t) = (sx.floor() as i32, sx - sx.floor());
            for (px, c) in [(px, c * (1.0 - t)), (px + 1, c * t)] {
                if c > 0.0 && px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    let k = py as usize * w + px as usize;
                    cov[k] = (cov[k] + c).min(1.0);
                }
            }
        });
    }
    // The outline: coverage spread over a disc of radius r, fading over its last pixel.
    let ri = r.ceil() as i32;
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut o = 0f32;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let (sx, sy) = (x + dx, y + dy);
                    if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
                        continue;
                    }
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    let fall = (r + 1.0 - d).clamp(0.0, 1.0);
                    o = o.max(cov[sy as usize * w + sx as usize] * fall);
                }
            }
            let f = cov[y as usize * w + x as usize];
            let o = o * 0.85;
            let a = f + o * (1.0 - f);
            let k = (y as usize * w + x as usize) * 4;
            if a > 0.0 {
                // White over a near-black outline.
                let c = (255.0 * f + 12.0 * o * (1.0 - f)) / a;
                out[k..k + 4].copy_from_slice(&[
                    c as u8,
                    c as u8,
                    (c + 2.0 * o * (1.0 - f)).min(255.0) as u8,
                    (a * 255.0) as u8,
                ]);
            }
        }
    }
    Some((
        Raster { w: w as u32, h: h as u32, left: pad, right: pad + caret - TRACKING * px, baseline: pad + sf.ascent() },
        out,
    ))
}

/// A plate: the name centred on x with its baseline BASELINE units below y, tinted (ARGB, 0x80 = 1.0) and pulsed;
/// retail's badges just left of it and its master stars above, darkened with the name by the screen fade `shade`
/// (`tint` and `icon` come faded already).
pub fn draw(
    gu: &mut GameUi,
    prefix: &[u8],
    name: &str,
    x: f32,
    y: f32,
    scale: [f32; 2],
    tint: u32,
    pulse: f32,
    icon: u32,
    stars: bool,
    shade: [f32; 3],
) -> Option<(f32, f32, f32)> {
    if name.is_empty() {
        return None;
    }
    // Timeless XI: the Timeless interface draws names in retail's own font, redrawn in HD (timeless::hdname).
    let hd = super::timeless_now() && super::super::timeless::hdname::ready();
    let (text_w, top, mid) =
        if hd { hd_name(gu, name, x, y, scale, tint, pulse)? } else { ttf_name(gu, name, x, y, scale, tint, pulse)? };
    // Retail's badges (GM, new adventurer, linkshell ...) end just left of the name; the stars stay above.
    // The badges right to left from the name: the first at the text's height, those after it smaller; the job master
    // stars above the name.
    // Timeless XI: the badges keep the size they had before the HD name font (owner 2026-12-09: the linkpearl had
    // shrunk beside the new letters).
    let size = EM * 0.95 * scale[1];
    let mut bx = x - text_w / 2.0 - 4.0 * scale[0];
    let cy = mid;
    for (i, b) in badges(prefix).into_iter().enumerate() {
        let Some((key, aspect)) = badge(gu, b) else { continue };
        let d = if i == 0 { size } else { size * 0.75 };
        // Timeless XI: the game's own pearl keeps its glyph's proportions (the Timeless hourglass art is drawn for them).
        let dw = d * aspect;
        bx -= dw;
        // The pearl takes its linkshell's colour (retail's icon tint for 0x92).
        let c = if b == 0x92 {
            [16, 8, 0].map(|sh| ((icon >> sh & 0xff) as f32 / 128.0).min(1.0))
        } else {
            shade.map(|k| k.min(1.0))
        };
        gu.image_rect(&key, bx.round(), (cy - d / 2.0).round(), dw, d, [c[0], c[1], c[2], pulse.clamp(0.0, 1.0)]);
        bx -= 1.0 * scale[0];
    }
    if stars && let Some((key, _)) = badge(gu, 0xad) {
        let d = size * 0.6;
        for (dx, big) in [(-1.0, false), (0.0, true), (1.0, false)] {
            let s = if big { d * 1.25 } else { d };
            let [r, g, b] = shade.map(|k| k.min(1.0));
            gu.image_rect(
                &key,
                x + dx * d * 1.1 - s / 2.0,
                top - s + 2.0 * scale[1],
                s,
                s,
                [r, g, b, pulse.clamp(0.0, 1.0)],
            );
        }
    }
    // The name's left edge (left of any badges), its right edge and its middle height, for what goes beside it.
    // From where the name was drawn (its left edge rounded to a pixel), so what goes beside it moves with it and
    // doesn't wobble a pixel against it as the plate slides.
    let snap = (x - text_w / 2.0).round() - (x - text_w / 2.0);
    Some((bx + snap, x + text_w / 2.0 + snap, mid))
}

/// Timeless XI: the Records of Eminence markers (client/timeless/roemarks.rs) beside a plate that `draw` placed at
/// `left`..`right`, middle height `mid`: a star before the name, each record's "done/goal" counter after it in a dark
/// chip edged in its colour (gold, then blue), "Done" in green for a record just finished.
pub fn roe_marks(
    gu: &mut GameUi,
    tags: &[super::super::timeless::roemarks::Tag],
    left: f32,
    right: f32,
    mid: f32,
    scale: [f32; 2],
    pulse: f32,
    shade: [f32; 3],
) {
    use super::super::timeless::roemarks::Tag;
    if tags.is_empty() {
        return;
    }
    const GOLD: [f32; 3] = [242.0 / 255.0, 201.0 / 255.0, 76.0 / 255.0];
    const BLUE: [f32; 3] = [127.0 / 255.0, 209.0 / 255.0, 1.0];
    const GREEN: [f32; 3] = [155.0 / 255.0, 227.0 / 255.0, 122.0 / 255.0];
    let colour = |t: &Tag| match t {
        Tag::Done => GREEN,
        Tag::Count { slot: 0, .. } => GOLD,
        Tag::Count { .. } => BLUE,
    };
    let a = pulse.clamp(0.0, 1.0);
    let lit = |c: [f32; 3]| [c[0] * shade[0].min(1.0), c[1] * shade[1].min(1.0), c[2] * shade[2].min(1.0), a];
    // The star before the name, in the first tag's colour.
    let d = EM * 0.95 * scale[1];
    if let Some(key) = star(gu) {
        gu.image_rect(&key, (left - 3.0 * scale[0] - d).round(), (mid - d / 2.0).round(), d, d, lit(colour(&tags[0])));
    }
    // The counters after it.
    let em = EM * 0.92 * scale[1];
    let px = BUCKETS.iter().copied().find(|&b| b >= em).unwrap_or(BUCKETS[3]);
    let k = em / px;
    let mut cx = right + 5.0 * scale[0];
    for t in tags {
        let text = t.text();
        let key = format!("roe {px} {text}");
        gu.touch_image(&key);
        let raster = {
            let mut m = metrics().lock().unwrap();
            match m.get(&key).copied().filter(|_| gu.has_image(&key)) {
                Some(r) => r,
                None => {
                    let Some((r, rgba)) = rasterize(&text, px) else { continue };
                    gu.image(&key, r.w, r.h, rgba);
                    m.insert(key.clone(), r);
                    r
                }
            }
        };
        let text_w = (raster.right - raster.left) * k;
        // Whole pixels, from the name's own snapped position (left, right, mid): the offsets stay the same frame to
        // frame (no wobble against the name), and the thin border never lands between pixels (no shimmer).
        let (pad_x, h) = (4.5 * scale[0], (em * 1.2).round());
        let (x0, y0, w) = (cx.round(), (mid - h / 2.0).round(), (text_w + 2.0 * pad_x).round());
        let c = colour(t);
        let edge = scale[1].clamp(1.0, 2.0).round();
        gu.rect(x0, y0, w, h, [0.08 * shade[0].min(1.0), 0.06 * shade[1].min(1.0), 0.03, 0.72 * a]);
        for (rx, ry, rw, rh) in
            [(x0, y0, w, edge), (x0, y0 + h - edge, w, edge), (x0, y0, edge, h), (x0 + w - edge, y0, edge, h)]
        {
            gu.rect(rx, ry, rw, rh, lit(c));
        }
        // The text's baseline so its capitals sit in the chip's middle.
        let top = mid + 0.36 * em - raster.baseline * k;
        gu.image_rect(
            &key,
            (x0 + pad_x - raster.left * k).round(),
            top.round(),
            raster.w as f32 * k,
            raster.h as f32 * k,
            lit(c),
        );
        cx = x0 + w + (3.0 * scale[0]).round();
    }
}

/// The markers' four-pointed star: white with a dark edge (tinted when drawn), drawn once.
fn star(gu: &mut GameUi) -> Option<String> {
    const KEY: &str = "roe star";
    const N: usize = 64;
    if gu.has_image(KEY) {
        return Some(KEY.to_string());
    }
    // The star's outline: points at the compass marks, waist at the diagonals.
    let shape = |outer: f32, inner: f32| -> Vec<(f32, f32)> {
        (0..8)
            .map(|i| {
                let ang = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
                let r = if i % 2 == 0 { outer } else { inner };
                (32.0 + r * ang.cos(), 32.0 + r * ang.sin())
            })
            .collect()
    };
    let inside = |poly: &[(f32, f32)], x: f32, y: f32| {
        let mut c = false;
        let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let ((xi, yi), (xj, yj)) = (poly[i], poly[j]);
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                c = !c;
            }
            j = i;
        }
        c
    };
    let (face, edge) = (shape(27.0, 8.0), shape(31.0, 11.5));
    let mut rgba = vec![0u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            // 4x4 samples a pixel.
            let (mut f, mut e) = (0u32, 0u32);
            for sy in 0..4 {
                for sx in 0..4 {
                    let (px, py) = (x as f32 + (sx as f32 + 0.5) / 4.0, y as f32 + (sy as f32 + 0.5) / 4.0);
                    f += inside(&face, px, py) as u32;
                    e += inside(&edge, px, py) as u32;
                }
            }
            let (f, e) = (f as f32 / 16.0, e as f32 / 16.0);
            let a = f + e * 0.9 * (1.0 - f);
            if a > 0.0 {
                let c = (255.0 * f + 20.0 * e * 0.9 * (1.0 - f)) / a;
                rgba[(y * N + x) * 4..][..4].copy_from_slice(&[c as u8, c as u8, c as u8, (a * 255.0) as u8]);
            }
        }
    }
    gu.image(KEY, N as u32, N as u32, rgba);
    Some(KEY.to_string())
}

/// The modern plate's name (Inter Bold Italic): drawn, and its width, its raster's top and the text's middle height.
#[allow(clippy::too_many_arguments)]
fn ttf_name(
    gu: &mut GameUi,
    name: &str,
    x: f32,
    y: f32,
    scale: [f32; 2],
    tint: u32,
    pulse: f32,
) -> Option<(f32, f32, f32)> {
    let em = EM * scale[1];
    let px = BUCKETS.iter().copied().find(|&b| b >= em).unwrap_or(BUCKETS[3]);
    let key = format!("plate {px} {name}");
    gu.touch_image(&key);
    let raster = {
        let mut m = metrics().lock().unwrap();
        // Rasters gone (unseen a while) take their metrics with them: past a mark that doubles over what is still
        // live, so a crowd of more than 1024 live plates is not swept again on every plate drawn.
        static PRUNE_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1024);
        if m.len() > PRUNE_AT.load(std::sync::atomic::Ordering::Relaxed) {
            m.retain(|k, _| gu.has_image(k));
            PRUNE_AT.store((m.len() * 2).max(1024), std::sync::atomic::Ordering::Relaxed);
        }
        match m.get(&key).copied().filter(|_| gu.has_image(&key)) {
            Some(r) => r,
            None => {
                let (r, rgba) = rasterize(name, px)?;
                gu.image(&key, r.w, r.h, rgba);
                m.insert(key.clone(), r);
                r
            }
        }
    };
    let k = em / px;
    let text_w = (raster.right - raster.left) * k;
    let left = x - text_w / 2.0 - raster.left * k;
    let top = y + BASELINE * scale[1] - raster.baseline * k;
    let c = |sh: u32| ((tint >> sh & 0xff) as f32 / 128.0).min(1.0);
    gu.image_rect(
        &key,
        left.round(),
        top.round(),
        raster.w as f32 * k,
        raster.h as f32 * k,
        [c(16), c(8), c(0), pulse.clamp(0.0, 1.0)],
    );
    Some((text_w, top, top + raster.baseline * k - 0.36 * EM * scale[1]))
}

/// Timeless XI: the plate's name in retail's font redrawn in HD (timeless::hdname), at retail's place and size: the
/// letters' top on the anchor, centred on x, `scale` pixels a unit (push_name_plate's layout), tinted as retail tints
/// them (the white face takes the name colour, the dark border stays dark). Rasters at a few sizes (pixels a unit) and
/// drawn scaled to the exact one, as the modern plates. Returns the text's width, its top and its middle height.
fn hd_name(
    gu: &mut GameUi,
    name: &str,
    x: f32,
    y: f32,
    scale: [f32; 2],
    tint: u32,
    pulse: f32,
) -> Option<(f32, f32, f32)> {
    use super::super::timeless::hdname;
    /// Pixels a unit the plates are redrawn at: the smallest at or above the drawn size.
    const UNITS: [f32; 5] = [1.0, 1.5, 2.25, 3.5, 5.5];
    let want = scale[1].max(scale[0]);
    let u = UNITS.iter().copied().find(|&b| b >= want).unwrap_or(UNITS[4]);
    let key = format!("plate hd {u} {name}");
    gu.touch_image(&key);
    let total = {
        let mut m = hd_metrics().lock().unwrap();
        static PRUNE_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1024);
        if m.len() > PRUNE_AT.load(std::sync::atomic::Ordering::Relaxed) {
            m.retain(|k, _| gu.has_image(k));
            PRUNE_AT.store((m.len() * 2).max(1024), std::sync::atomic::Ordering::Relaxed);
        }
        match m.get(&key).copied().filter(|_| gu.has_image(&key)) {
            Some(t) => t,
            None => {
                let n = hdname::raster(name, u, None)?;
                gu.image(&key, n.w, n.h, n.rgba);
                m.insert(key.clone(), (n.total, n.w, n.h));
                (n.total, n.w, n.h)
            }
        }
    };
    let (units, w, h) = total;
    let (kx, ky) = (scale[0] / u, scale[1] / u);
    let text_w = units * scale[0];
    let (x0, top) = ((x - text_w / 2.0).round(), y.round());
    let c = |sh: u32| ((tint >> sh & 0xff) as f32 / 128.0).min(1.0);
    gu.image_rect(
        &key,
        x0 - hdname::PAD * kx,
        top - hdname::PAD * ky,
        w as f32 * kx,
        h as f32 * ky,
        [c(16), c(8), c(0), pulse.clamp(0.0, 1.0)],
    );
    Some((text_w, top, top + hdname::CELL * 0.5 * scale[1]))
}

fn hd_metrics() -> &'static Mutex<HashMap<String, (f32, u32, u32)>> {
    static M: OnceLock<Mutex<HashMap<String, (f32, u32, u32)>>> = OnceLock::new();
    M.get_or_init(Default::default)
}

/// The modern badges by retail's glyph byte (assets/modern/badges, from the VectorCraft set the user approved).
const BADGES: [(u8, &[u8]); 32] = [
    (0x8e, include_bytes!("../../../assets/modern/badges/badge_8e.png")),
    (0x8f, include_bytes!("../../../assets/modern/badges/badge_8f.png")),
    (0x90, include_bytes!("../../../assets/modern/badges/badge_90.png")),
    (0x91, include_bytes!("../../../assets/modern/badges/badge_91.png")),
    (0x92, include_bytes!("../../../assets/modern/badges/badge_92.png")),
    (0x93, include_bytes!("../../../assets/modern/badges/badge_93.png")),
    (0x94, include_bytes!("../../../assets/modern/badges/badge_94.png")),
    (0x95, include_bytes!("../../../assets/modern/badges/badge_95.png")),
    (0x96, include_bytes!("../../../assets/modern/badges/badge_96.png")),
    (0x99, include_bytes!("../../../assets/modern/badges/badge_99.png")),
    (0x9c, include_bytes!("../../../assets/modern/badges/badge_9c.png")),
    (0x9d, include_bytes!("../../../assets/modern/badges/badge_9d.png")),
    (0x9e, include_bytes!("../../../assets/modern/badges/badge_9e.png")),
    (0x9f, include_bytes!("../../../assets/modern/badges/badge_9f.png")),
    (0xa0, include_bytes!("../../../assets/modern/badges/badge_a0.png")),
    (0xa1, include_bytes!("../../../assets/modern/badges/badge_a1.png")),
    (0xa2, include_bytes!("../../../assets/modern/badges/badge_a2.png")),
    (0xa3, include_bytes!("../../../assets/modern/badges/badge_a3.png")),
    (0xa4, include_bytes!("../../../assets/modern/badges/badge_a4.png")),
    (0xa5, include_bytes!("../../../assets/modern/badges/badge_a5.png")),
    (0xa6, include_bytes!("../../../assets/modern/badges/badge_a6.png")),
    (0xa7, include_bytes!("../../../assets/modern/badges/badge_a7.png")),
    (0xa8, include_bytes!("../../../assets/modern/badges/badge_a8.png")),
    (0xa9, include_bytes!("../../../assets/modern/badges/badge_a9.png")),
    (0xaa, include_bytes!("../../../assets/modern/badges/badge_aa.png")),
    (0xab, include_bytes!("../../../assets/modern/badges/badge_ab.png")),
    (0xac, include_bytes!("../../../assets/modern/badges/badge_ac.png")),
    (0xad, include_bytes!("../../../assets/modern/badges/badge_ad.png")),
    (0xae, include_bytes!("../../../assets/modern/badges/badge_ae.png")),
    (0xaf, include_bytes!("../../../assets/modern/badges/badge_af.png")),
    (0xb0, include_bytes!("../../../assets/modern/badges/badge_b0.png")),
    (0xb1, include_bytes!("../../../assets/modern/badges/badge_b1.png")),
];

/// The prefix's badges in order: rank bytes 0xc8..0xcd as the sword and shield with their 0..2 stars (FUN_10086210),
/// the GM levels' shared triangle, the recruiter's star already in its orb; letters left out.
fn badges(prefix: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for &c in prefix {
        match c {
            0xc8..=0xcd => {
                out.push(0xa9);
                out.extend((0..(c - 0xc8) % 3).map(|_| 0xaa));
            }
            0x96..=0x98 => out.push(0x96),
            0x8e..=0xb1 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Timeless XI: the linkpearl badge (0x92) is the game's own: the name-plate font's glyph, as the classic plates draw
/// it, so the Timeless linkshell's hourglass pearl (the patched status sheet it points into; the shell's colour is white
/// so the icon keeps its own colours) shows here too, and any other shell's pearl takes its colour as in retail. The
/// pack's badge (a plain silhouette, white under the Timeless shell's white) only when the game's glyph is missing.
/// At its texture's own resolution (drawn about its size; an upscale would only be shrunk again); its width over its
/// height on screen kept, as the classic plate draws it (PEARL_ASPECT, as f32 bits).
static PEARL_ASPECT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn game_pearl(gu: &mut GameUi) -> Option<(String, f32)> {
    use std::sync::atomic::Ordering::Relaxed;
    const KEY: &str = "badge 92 game";
    if gu.has_image(KEY) {
        let a = f32::from_bits(PEARL_ASPECT.load(Relaxed));
        return Some((KEY.to_string(), if a > 0.0 { a } else { 1.0 }));
    }
    let (w, h, rgba, aspect) = gu.cell_rgba("font    fontshp", 0x92 - 0x20)?;
    // A glyph with nothing in it (no game data) is no pearl.
    if w < 4 || h < 4 || !rgba.chunks_exact(4).any(|p| p[3] > 16) {
        return None;
    }
    gu.image(KEY, w, h, rgba);
    PEARL_ASPECT.store(aspect.to_bits(), Relaxed);
    Some((KEY.to_string(), aspect))
}

/// A badge's image in the UI pass, uploaded once, and its width over its height; None for a byte without one.
fn badge(gu: &mut GameUi, b: u8) -> Option<(String, f32)> {
    if b == 0x92
        && let Some(pearl) = game_pearl(gu)
    {
        return Some(pearl);
    }
    let key = format!("badge {b:02x}");
    if gu.has_image(&key) {
        return Some((key, 1.0));
    }
    let png = BADGES.iter().find(|(k, _)| *k == b)?.1;
    let mut d = png::Decoder::new(std::io::Cursor::new(png));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0u8; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    gu.image(&key, info.width, info.height, buf);
    Some((key, 1.0))
}
