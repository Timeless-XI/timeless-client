//! Timeless XI: retail's name font in HD (owner, 2026-12-09: "retail's font, more crisp and sharp, a less pixelated
//! version of the same font"). The Timeless interface sets the names of players, monsters and NPCs (over their heads,
//! in the Target, Party and pet rows) in the game's own name-plate font, the outlined italic of "font    fontshp", as
//! retail does, but each letter is redrawn from the player's own font texture at the size it shows on screen, so it
//! keeps its shape, its white face and its dark border without the stretched pixels. Nothing is shipped: the letters
//! come from the player's DATs when the menus load.
//!
//! Each letter, from its texture region (twice the size retail draws it):
//! 1. The silhouette (letter and border): its cover smoothed a little and sampled bicubic at the output pixels, then
//!    steepened about half cover so its edge is a clean line one screen pixel wide (no stair steps).
//! 2. The face: the letter's brightness (white face, dark border) sampled the same way, divided by the smoothed cover,
//!    and pushed toward retail's two tones so the face's edge is as crisp as the silhouette's.
//! 3. Two by two samples a pixel, averaged.
//!
//! The layout is retail's (FUN_10084b20): each letter its cell's size less one, advancing that width, at its sprite's
//! offset; sizes are in retail's plate units (a letter cell is 10 units tall).

use crate::dat::ui::UiFile;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

/// A letter's cell height in units.
pub const CELL: f32 = 10.0;
/// fontshp's ellipsis sprite (retail's party names past 8 bytes).
const ELLIPSIS: usize = 0x6c;
/// Padding round a name's raster, in pixels (the border's anti-aliasing and the italic's lean stay inside).
pub const PAD: f32 = 2.0;

/// A letter of the name font: its texture region (straight RGBA), its size on screen in units, its offset.
struct Glyph {
    sw: usize,
    sh: usize,
    rgba: Vec<u8>,
    w: f32,
    h: f32,
    off: [f32; 2],
}

type Source = Arc<Vec<Option<Glyph>>>;

fn source() -> &'static RwLock<Option<Source>> {
    static S: RwLock<Option<Source>> = RwLock::new(None);
    &S
}

/// The redrawn letters by (sprite, pixels per unit x 4).
type Done = (usize, usize, Vec<[f32; 4]>);

fn cache() -> &'static Mutex<HashMap<(usize, u32), Arc<Done>>> {
    static C: std::sync::OnceLock<Mutex<HashMap<(usize, u32), Arc<Done>>>> = std::sync::OnceLock::new();
    C.get_or_init(Default::default)
}

/// Takes the name font's letters from the menus just loaded (GameUiData::load_with).
pub fn set_source(ui: &UiFile) {
    let Some(lib) = ui.lib("font    fontshp") else { return };
    let glyphs: Vec<Option<Glyph>> = (0..lib.sprites.len())
        .map(|k| {
            let sp = lib.sprites.get(k)?;
            let cell = sp.cells.first()?;
            if !cell.texture.starts_with("font") {
                return None;
            }
            let [tl, tr, bl, _] = cell.corners;
            let off = sp
                .cells
                .iter()
                .flat_map(|c| c.corners)
                .fold([f32::MAX; 2], |m, p| [m[0].min(p[0] as f32), m[1].min(p[1] as f32)]);
            let (sw, sh, rgba, _) = ui.cell_rgba("font    fontshp", k)?;
            Some(Glyph {
                sw: sw as usize,
                sh: sh as usize,
                rgba,
                w: (tr[0] - tl[0] - 1) as f32,
                h: (bl[1] - tl[1] - 1) as f32,
                off,
            })
        })
        .collect();
    if glyphs.iter().any(Option::is_some) {
        *source().write().unwrap() = Some(Arc::new(glyphs));
        cache().lock().unwrap().clear();
    }
}

/// Whether the font is there (the game's menus loaded).
pub fn ready() -> bool {
    source().read().unwrap().is_some()
}

/// The sprites of `text` (retail's byte to sprite, render::screens::shape_glyphs).
fn sprites(text: &str) -> Vec<usize> {
    crate::render::screens::shape_glyphs(&crate::dat::font::encode_sjis(text))
}

/// A name laid out and redrawn: straight RGBA `w` x `h`, the text starting `PAD` pixels in, `total` units wide.
pub struct Name {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    pub total: f32,
}

/// The sprites `text` shows, cut with retail's ellipsis to `max` units when given, and their width and bottom.
fn fit(src: &[Option<Glyph>], text: &str, max: Option<f32>) -> Option<(Vec<usize>, f32, f32)> {
    let mut ks: Vec<usize> = sprites(text).into_iter().filter(|&k| src.get(k).is_some_and(Option::is_some)).collect();
    let w_of = |k: usize| src[k].as_ref().map_or(0.0, |g| g.w);
    if let Some(max) = max
        && ks.iter().map(|&k| w_of(k)).sum::<f32>() > max
    {
        let dots = if src.get(ELLIPSIS).is_some_and(Option::is_some) { w_of(ELLIPSIS) } else { 0.0 };
        while !ks.is_empty() && ks.iter().map(|&k| w_of(k)).sum::<f32>() + dots > max {
            ks.pop();
        }
        if dots > 0.0 {
            ks.push(ELLIPSIS);
        }
    }
    if ks.is_empty() {
        return None;
    }
    let total: f32 = ks.iter().map(|&k| w_of(k)).sum();
    let bottom = ks.iter().filter_map(|&k| src[k].as_ref()).map(|g| g.off[1] + g.h).fold(CELL, f32::max);
    Some((ks, total, bottom))
}

/// Pixels a unit as the rasters are made (a quarter pixel steps, so a few rasters serve every size).
pub fn units(u: f32) -> f32 {
    (u * 4.0).round().max(2.0) / 4.0
}

/// The raster `raster` makes for these: its text's width in units and its size in pixels, without drawing it.
pub fn size(text: &str, u: f32, max: Option<f32>) -> Option<(f32, u32, u32)> {
    let src = source().read().unwrap().clone()?;
    let u = units(u);
    let (_, total, bottom) = fit(&src, text, max)?;
    Some((total, (total * u + 2.0 * PAD + u).ceil() as u32, (bottom * u + 2.0 * PAD).ceil() as u32))
}

/// `text` at `u` pixels per unit, cut with retail's ellipsis to `max` units when given.
pub fn raster(text: &str, u: f32, max: Option<f32>) -> Option<Name> {
    let src = source().read().unwrap().clone()?;
    let u = units(u);
    let (ks, total, bottom) = fit(&src, text, max)?;
    let (w, h) = ((total * u + 2.0 * PAD + u).ceil() as usize, (bottom * u + 2.0 * PAD).ceil() as usize);
    // Premultiplied, letters over the ones before them as retail draws them.
    let mut acc = vec![[0.0f32; 4]; w * h];
    let mut pen = 0.0f32;
    for k in ks {
        let Some(g) = src[k].as_ref() else { continue };
        let done = letter(&src, k, u);
        let (lw, lh, px) = (&done.0, &done.1, &done.2);
        let x0 = (PAD + (pen + g.off[0]) * u).round() as isize;
        let y0 = (PAD + g.off[1] * u).round() as isize;
        for y in 0..*lh {
            for x in 0..*lw {
                let (tx, ty) = (x0 + x as isize, y0 + y as isize);
                if tx < 0 || ty < 0 || tx >= w as isize || ty >= h as isize {
                    continue;
                }
                let s = px[y * lw + x];
                let d = &mut acc[ty as usize * w + tx as usize];
                for c in 0..4 {
                    d[c] = s[c] + d[c] * (1.0 - s[3]);
                }
            }
        }
        pen += g.w;
    }
    let rgba = acc
        .iter()
        .flat_map(|p| {
            let a = p[3].clamp(0.0, 1.0);
            if a <= 1.0 / 512.0 {
                return [0u8; 4];
            }
            let c = |v: f32| ((v / a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            [c(p[0]), c(p[1]), c(p[2]), (a * 255.0 + 0.5) as u8]
        })
        .collect();
    Some(Name { w: w as u32, h: h as u32, rgba, total })
}

/// Letter `k` redrawn at `u` pixels per unit (premultiplied), made once.
fn letter(src: &[Option<Glyph>], k: usize, u: f32) -> Arc<Done> {
    let key = (k, (u * 4.0) as u32);
    if let Some(d) = cache().lock().unwrap().get(&key) {
        return d.clone();
    }
    let done = Arc::new(src[k].as_ref().map_or((0, 0, Vec::new()), |g| redraw(g, u)));
    cache().lock().unwrap().insert(key, done.clone());
    done
}

/// Where the silhouette's and the face's edges are drawn: the smoothed cover and brightness there.
const EDGE: f32 = 0.35;
const FACE: f32 = 0.36;

/// Margin of source pixels round a letter's region, so its border's smoothing has room.
const M: usize = 3;

fn redraw(g: &Glyph, u: f32) -> Done {
    let (sw, sh) = (g.sw, g.sh);
    let (pw, ph) = (sw + 2 * M, sh + 2 * M);
    let mut a = vec![0.0f32; pw * ph];
    let mut al = vec![0.0f32; pw * ph];
    for y in 0..sh {
        for x in 0..sw {
            let p = &g.rgba[(y * sw + x) * 4..][..4];
            let cover = p[3] as f32 / 255.0;
            let lum = (p[0] as f32 + p[1] as f32 + p[2] as f32) / (3.0 * 255.0);
            a[(y + M) * pw + x + M] = cover;
            al[(y + M) * pw + x + M] = cover * lum;
        }
    }
    let edge = super::hdicon::blur(&a, pw, ph, 0.55);
    let (cover, face) = (super::hdicon::blur(&a, pw, ph, 0.6), super::hdicon::blur(&al, pw, ph, 0.6));
    let (ow, oh) = (((g.w * u).round() as usize).max(1), ((g.h * u).round() as usize).max(1));
    // Source pixels per output pixel, and the silhouette's steepness: its half-cover ramp about one output pixel wide
    // (the smoothed cover changes by about 0.6 a source pixel at an edge).
    let (step_x, step_y) = (sw as f32 / ow as f32, sh as f32 / oh as f32);
    let k = (1.0 / (0.6 * step_x.max(step_y))).max(1.0);
    let mut out = vec![[0.0f32; 4]; ow * oh];
    for y in 0..oh {
        for x in 0..ow {
            let mut px = [0.0f32; 4];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let sx = (x as f32 + dx) * step_x - 0.5 + M as f32;
                let sy = (y as f32 + dy) * step_y - 0.5 + M as f32;
                // Both edges a touch outside their half-cover line: retail's letters read that full on screen (its
                // stretched pixels bleed), and thinner they would look lighter than the font players know.
                let c = ((cubic(&edge, pw, ph, sx, sy) - EDGE) * k + 0.5).clamp(0.0, 1.0);
                let l = cubic(&face, pw, ph, sx, sy) / cubic(&cover, pw, ph, sx, sy).max(0.05);
                let l = 0.14 + 0.82 * ((l - FACE) * 2.2 + 0.5).clamp(0.0, 1.0);
                for v in &mut px[..3] {
                    *v += l * c * 0.25;
                }
                px[3] += c * 0.25;
            }
            out[y * ow + x] = px;
        }
    }
    (ow, oh, out)
}

/// A plane sampled Catmull-Rom bicubic at (x, y) (pixel centres at integers; edges clamped).
fn cubic(v: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor() as isize, y.floor() as isize);
    let (wx, wy) = (super::hdicon::catmull_rom(x - x.floor()), super::hdicon::catmull_rom(y - y.floor()));
    let g = |x: isize, y: isize| v[y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize];
    let mut acc = 0.0;
    for (j, wyj) in wy.iter().enumerate() {
        for (i, wxi) in wx.iter().enumerate() {
            acc += g(ix + i as isize - 1, iy + j as isize - 1) * wxi * wyj;
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4 x 6 letter (a dark border round a white bar) redrawn at 3 pixels per unit: its size is its cell's in units
    /// times 3, the middle is white and opaque, the corners outside it clear.
    #[test]
    fn a_letter_is_redrawn_at_its_size_on_screen() {
        let (sw, sh) = (8, 12);
        let mut rgba = vec![0u8; sw * sh * 4];
        for y in 1..sh - 1 {
            for x in 1..sw - 1 {
                let face = (3..sw - 3).contains(&x) && (2..sh - 2).contains(&y);
                let v = if face { 240 } else { 30 };
                rgba[(y * sw + x) * 4..][..4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        let g = Glyph { sw, sh, rgba, w: 4.0, h: 6.0, off: [0.0, 0.0] };
        let (w, h, px) = redraw(&g, 3.0);
        assert_eq!((w, h), (12, 18));
        let mid = px[9 * w + 6];
        assert!(mid[3] > 0.95 && mid[0] / mid[3] > 0.85, "{mid:?}");
        assert!(px[0][3] < 0.05, "{:?}", px[0]);
        // The border is dark.
        let side = px[9 * w + 2];
        assert!(side[3] > 0.5 && side[0] / side[3] < 0.4, "{side:?}");
    }
}
