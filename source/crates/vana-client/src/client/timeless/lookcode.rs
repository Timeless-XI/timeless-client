//! Timeless XI: a custom look (timeless/looks.rs `Settings`) as a short code the server keeps and hands to every client
//! (timeless-server modules/timeless_mirror: "everyone sees everyone's customization", owner 2026-12-09).
//!
//! The code is base64url letters (A-Z a-z 0-9 - _, no padding) of these bytes, version 1:
//! - 0 version (1); 1 flags: bit 0 on, bit 1 two-tone, bit 2 the retail face;
//! - 2..5 hair, 5..8 tip, 8 tip start x 255, 9 tip blend x 255, 10..13 eyes, 13..16 lips, 16 nose x 255,
//!   17..20 the markings' colour, 20 marking strength x 255, 21 blush x 255;
//! - 22 the markings' count n, then n sides two bits each (four to a byte, first in the low bits);
//! - the count of markings with their own colour or level, then for each: its index, bits (1 a colour, 2 a level),
//!   the colour (3 bytes) when bit 1, the level x 80 (1 byte, 0..3) when bit 2.
//!
//! `try_on` (this PC only) is not in the code.

use super::looks::Settings;

const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub const VERSION: u8 = 1;

fn unit(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The look as its code.
pub fn encode(s: &Settings) -> String {
    let mut b = vec![VERSION, (s.on as u8) | (s.two_tone as u8) << 1 | (s.retail as u8) << 2];
    b.extend_from_slice(&s.hair);
    b.extend_from_slice(&s.tip);
    b.push(unit(s.tip_start));
    b.push(unit(s.tip_blend));
    b.extend_from_slice(&s.eyes);
    b.extend_from_slice(&s.lips);
    b.push(unit(s.nose));
    b.extend_from_slice(&s.mark_colour);
    b.push(unit(s.mark_strength));
    b.push(unit(s.blush));
    let n = s.marks.len().min(255);
    b.push(n as u8);
    for chunk in s.marks[..n].chunks(4) {
        b.push(chunk.iter().enumerate().fold(0u8, |a, (k, m)| a | (m & 3) << (2 * k)));
    }
    let own: Vec<usize> = (0..n.max(s.mark_colours.len()).max(s.mark_levels.len()).min(255))
        .filter(|&k| {
            s.mark_colours.get(k).copied().flatten().is_some() || s.mark_levels.get(k).copied().flatten().is_some()
        })
        .collect();
    b.push(own.len() as u8);
    for k in own {
        let (c, l) = (s.mark_colours.get(k).copied().flatten(), s.mark_levels.get(k).copied().flatten());
        b.push(k as u8);
        b.push(c.is_some() as u8 | (l.is_some() as u8) << 1);
        if let Some(c) = c {
            b.extend_from_slice(&c);
        }
        if let Some(l) = l {
            b.push((l.clamp(0.0, 3.0) * 80.0).round() as u8);
        }
    }
    b64(&b)
}

/// A code back to a look (None: not one this client reads).
pub fn decode(code: &str) -> Option<Settings> {
    let b = unb64(code)?;
    let mut r = b.iter().copied();
    let mut next = || r.next();
    if next()? != VERSION {
        return None;
    }
    let flags = next()?;
    let rgb = |next: &mut dyn FnMut() -> Option<u8>| Some([next()?, next()?, next()?]);
    let mut s =
        Settings { on: flags & 1 != 0, two_tone: flags & 2 != 0, retail: flags & 4 != 0, ..Settings::default() };
    s.hair = rgb(&mut next)?;
    s.tip = rgb(&mut next)?;
    s.tip_start = next()? as f32 / 255.0;
    s.tip_blend = next()? as f32 / 255.0;
    s.eyes = rgb(&mut next)?;
    s.lips = rgb(&mut next)?;
    s.nose = next()? as f32 / 255.0;
    s.mark_colour = rgb(&mut next)?;
    s.mark_strength = next()? as f32 / 255.0;
    s.blush = next()? as f32 / 255.0;
    let n = next()? as usize;
    let mut marks = Vec::with_capacity(n);
    for _ in 0..n.div_ceil(4) {
        let byte = next()?;
        for k in 0..4 {
            if marks.len() < n {
                marks.push(byte >> (2 * k) & 3);
            }
        }
    }
    // Saved looks are padded to every marking this client knows (looks.rs marks_de); an older code has fewer.
    marks.resize(n.max(super::looks::MARKS.len()), 0);
    s.marks = marks;
    let own = next()? as usize;
    for _ in 0..own {
        let k = next()? as usize;
        let bits = next()?;
        if bits & 1 != 0 {
            let c = rgb(&mut next)?;
            if s.mark_colours.len() <= k {
                s.mark_colours.resize(k + 1, None);
            }
            s.mark_colours[k] = Some(c);
        }
        if bits & 2 != 0 {
            let l = next()? as f32 / 80.0;
            if s.mark_levels.len() <= k {
                s.mark_levels.resize(k + 1, None);
            }
            s.mark_levels[k] = Some(l);
        }
    }
    Some(s)
}

fn b64(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..=c.len() {
            out.push(ALPHA[(v >> (18 - 6 * k) & 63) as usize] as char);
        }
    }
    out
}

fn unb64(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| ALPHA.iter().position(|&a| a == c).map(|p| p as u32);
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for c in s.as_bytes().chunks(4) {
        if c.len() == 1 {
            return None;
        }
        let mut v = 0u32;
        for (k, &ch) in c.iter().enumerate() {
            v |= val(ch)? << (18 - 6 * k);
        }
        for k in 0..c.len() - 1 {
            out.push((v >> (16 - 8 * k)) as u8);
        }
    }
    Some(out)
}

/// The code cut into the pieces one packet carries (timeless_mirror's `lk part`).
pub fn pieces(code: &str, size: usize) -> Vec<&str> {
    code.as_bytes().chunks(size.max(1)).map(|c| std::str::from_utf8(c).unwrap_or("")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Settings {
        let mut s = Settings {
            on: true,
            two_tone: true,
            hair: [10, 200, 33],
            tip: [250, 1, 128],
            tip_start: 0.6,
            tip_blend: 0.2,
            eyes: [7, 8, 9],
            lips: [154, 106, 90],
            nose: 0.6,
            mark_colour: [62, 36, 24],
            mark_strength: 0.85,
            blush: 0.4,
            ..Settings::default()
        };
        s.marks = (0..super::super::looks::MARKS.len()).map(|k| (k % 4) as u8).collect();
        s.mark_colours = vec![None; 5];
        s.mark_colours[3] = Some([1, 2, 3]);
        s.mark_levels = vec![None, Some(2.5), None, Some(0.25)];
        s
    }

    #[test]
    fn round_trip() {
        let s = sample();
        let code = encode(&s);
        assert!(code.bytes().all(|c| ALPHA.contains(&c)), "{code}");
        assert!(code.len() < 120, "{} letters", code.len());
        let back = decode(&code).expect("decodes");
        assert_eq!((back.on, back.two_tone, back.retail), (true, true, false));
        assert_eq!(
            (back.hair, back.tip, back.eyes, back.lips, back.mark_colour),
            (s.hair, s.tip, s.eyes, s.lips, s.mark_colour)
        );
        for (a, b) in [
            (back.tip_start, s.tip_start),
            (back.tip_blend, s.tip_blend),
            (back.blush, s.blush),
            (back.mark_strength, s.mark_strength),
        ] {
            assert!((a - b).abs() < 0.003, "{a} {b}");
        }
        assert_eq!(back.marks, s.marks);
        assert_eq!(back.mark_colours.get(3).copied().flatten(), Some([1, 2, 3]));
        assert!(back.mark_colours.iter().enumerate().all(|(k, c)| k == 3 || c.is_none()));
        assert!(
            (back.mark_levels[1].unwrap() - 2.5).abs() < 0.02 && (back.mark_levels[3].unwrap() - 0.25).abs() < 0.02
        );
        assert_eq!(encode(&back), code, "a decoded look encodes the same");
    }

    #[test]
    fn defaults_and_retail() {
        let s = Settings { retail: true, ..Settings::default() };
        let back = decode(&encode(&s)).unwrap();
        assert!(back.retail && !back.on);
    }

    #[test]
    fn junk_is_none() {
        assert!(decode("").is_none());
        assert!(decode("A").is_none());
        assert!(decode("!!!!").is_none());
        assert!(decode(&b64(&[2, 0, 0])).is_none(), "another version");
        assert!(decode(&b64(&[1, 1, 2, 3])).is_none(), "cut short");
    }

    #[test]
    fn base64_lengths() {
        for n in 0..40u8 {
            let b: Vec<u8> = (0..n).map(|k| k.wrapping_mul(37).wrapping_add(n)).collect();
            assert_eq!(unb64(&b64(&b)).unwrap(), b);
        }
        assert_eq!(pieces("abcdefg", 3), vec!["abc", "def", "g"]);
    }
}
