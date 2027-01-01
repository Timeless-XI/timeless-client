//! Timeless XI: a custom look (timeless/looks.rs `Settings`) as a short code the server keeps and hands to every client
//! (timeless-server modules/timeless_mirror: "everyone sees everyone's customization", owner 2026-12-09).
//!
//! The code is base64url letters (A-Z a-z 0-9 - _, no padding) of these bytes, version 1:
//! - 0 version (1); 1 flags: bit 0 on, bit 1 two-tone, bit 2 the retail face;
//!   flags 3, 4 and 5 append independent brows, beard, and packed native ink respectively.
//!   Bit 6 selects B as the origin of the HD paint. Bit 7 appends a single stud style byte.
//!   Old clients ignore trailing fields. A look without studs retains its exact encoding.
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
    let mut b = vec![VERSION, (s.on as u8) | (s.two_tone as u8) << 1 | (s.retail as u8) << 2 | (s.brows.is_some() as u8) << 3 | (s.beard.is_some() as u8) << 4 | ((s.native_ink!=[0;3]) as u8)<<5 | (s.palette_b as u8)<<6];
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
    // Optional trailing RGB. Linked looks keep their exact v1 encoding.
    if let Some(c)=s.brows { b.extend_from_slice(&c); }
    if let Some(c)=s.beard { b.extend_from_slice(&c); }
    // Bits 0..5 hold the three native mark settings. Older clients
    // ignore bits 6..7, but reject unfamiliar stud IDs. Keep all
    // pre-existing looks byte-identical and extend only this spare pair.
    let design=match s.earrings {4..=6 => s.earrings-3, _=>0};
    if s.native_ink!=[0;3] || design!=0 {
        b[1] |= 32;
        b.push(s.native_ink[0]|(s.native_ink[1]<<2)|(s.native_ink[2]<<4)|(design<<6));
    }
    if (1..=3).contains(&s.earrings) {
        b[1] |= 128;
        b.push(s.earrings);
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
    let mut s = Settings { on: flags & 1 != 0, two_tone: flags & 2 != 0, retail: flags & 4 != 0, palette_b: flags & 64 != 0, ..Settings::default() };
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
    if flags & 8 != 0 {s.brows=Some(rgb(&mut next)?);}
    if flags & 16 != 0 {s.beard=Some(rgb(&mut next)?);}
    if flags & 32 != 0 {
        let v=next()?;
        s.native_ink=[v&3,(v>>2)&3,(v>>4)&3];
        if s.native_ink.contains(&3) {return None;}
        let design=v>>6;
        if design!=0 {
            if flags&128!=0 {return None;}
            s.earrings=3+design;
        }
    }
    if flags & 128 != 0 {
        let style=next()?;
        if !(1..=3).contains(&style) { return None; }
        s.earrings=style;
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
        assert_eq!((back.hair, back.tip, back.eyes, back.lips, back.mark_colour), (s.hair, s.tip, s.eyes, s.lips, s.mark_colour));
        for (a, b) in [(back.tip_start, s.tip_start), (back.tip_blend, s.tip_blend), (back.blush, s.blush), (back.mark_strength, s.mark_strength)] {
            assert!((a - b).abs() < 0.003, "{a} {b}");
        }
        assert_eq!(back.marks, s.marks);
        assert_eq!(back.mark_colours.get(3).copied().flatten(), Some([1, 2, 3]));
        assert!(back.mark_colours.iter().enumerate().all(|(k, c)| k == 3 || c.is_none()));
        assert!((back.mark_levels[1].unwrap() - 2.5).abs() < 0.02 && (back.mark_levels[3].unwrap() - 0.25).abs() < 0.02);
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

#[test]
fn independent_hair_colors_roundtrip() {
    for brows in [None,Some([14,45,61])] {
        for beard in [None,Some([125,75,24])] {
            let s=Settings{brows,beard,..Settings::default()};
            let back=decode(&encode(&s)).unwrap();
            assert_eq!((back.brows,back.beard),(brows,beard));
        }
    }
}

#[test]
fn native_ink_roundtrip() {
    for n in 0..27 {
        let native_ink=[n%3,(n/3)%3,n/9];
        let s=Settings{native_ink,..Settings::default()};
        assert_eq!(decode(&encode(&s)).unwrap().native_ink,native_ink);
    }
}

// The character creator, character list and other players see two
// serialisations of a look. Exercise all 64 identities with mixed colours,
// optional native ink, individual sides and per-mark adjustments.
#[test]
fn creator_profiles_survive_disk_and_wire() {
    use super::looks::{self, MARKS};
    for race in 1..=8 {
        for style in 1..=8 {
            let mut s = looks::start_for(race, (style-1)*2).expect("supported creator style");
            let i = (race * 10 + style as u8) as usize;
            if matches!(i,13|14|28) {s.earrings=(i%3+1) as u8;}
            s.hair = [i as u8, 47, 94];
            s.eyes = [26, i as u8, 149];
            s.lips = [181, 62, i as u8];
            s.brows = (i%2 == 0).then_some([47,35,29]);
            s.beard = (i%3 == 0).then_some([214,181,153]);
            s.two_tone = true;
            s.tip = [248, 212, 153];
            s.tip_start = 0.27 + 0.006 * i as f32;
            s.tip_blend = 0.145 + 0.003 * i as f32;
            s.blush = 0.64;
            s.nose = 0.37;
            s.mark_strength = 0.78;
            s.marks = (0..MARKS.len()).map(|k| ((k+i)%4) as u8).collect();
            s.mark_colours = vec![Some([52,85,117]);MARKS.len()];
            s.mark_levels = vec![Some(1.187);MARKS.len()];
            if race==7 || i==15 || i==16 {
                s.native_ink = [2,1,0];
            }
            let bytes = serde_json::to_vec_pretty(&s).unwrap();
            let saved: Settings = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(s,saved);
            let code = encode(&saved);
            let parts = pieces(&code,100);
            assert!(code.len() <= 480 && parts.iter().all(|v| v.len() <= 100));
            let back = decode(&parts.concat()).unwrap();
            assert_eq!(code,encode(&back));
            for (v, b) in [(s.nose,back.nose), (s.mark_strength,back.mark_strength),
                (s.blush,back.blush), (s.tip_start,back.tip_start), (s.tip_blend,back.tip_blend)] {
                assert!((v-b).abs() <= 0.5/255. + 1e-6);
            }
            assert_eq!(back.mark_levels,vec![Some(1.1875); MARKS.len()]);
            // Only the five sliders and per-mark levels are quantised.
            s.tip_start=back.tip_start;
            s.tip_blend=back.tip_blend;
            s.blush=back.blush;
            s.nose=back.nose;
            s.mark_strength=back.mark_strength;
            s.mark_levels=back.mark_levels.clone();
            assert_eq!(s,back);
        }
    }
}

#[test]
fn hd_origin_is_independent_of_dye() {
    for race in 1..=8 {
        for id in 0..16 {
            let mut s=super::looks::start_for(race,id).unwrap();
            s.hair=[122,73,46];
            s.two_tone=true;
            let code=encode(&s);
            let back=decode(&code).unwrap();
            assert_eq!(back.palette_b,id%2==1);
            assert_eq!(back.native_ink,s.native_ink);
            assert_eq!(back.hair,s.hair);
            assert_eq!(encode(&back),code);
            s.palette_b=!s.palette_b;
            assert_eq!(code.len(),encode(&s).len());
        }
    }
}

#[test]
fn optional_studs_preserve_previous_look_layout() {
    let mut s=Settings {native_ink:[1,2,0],palette_b:true,beard:Some([2,3,4]),..Settings::default()};
    let original=encode(&s);
    let bare=unb64(&original).unwrap();
    assert_eq!(bare[1]&128,0);
    assert_eq!(decode(&original).unwrap().earrings,0);
    for style in 1..=3 {
        s.earrings=style;
        assert_eq!(decode(&encode(&s)).unwrap().earrings,style);
        let mut bytes=unb64(&encode(&s)).unwrap();
        assert_eq!(bytes.pop(),Some(style));
        assert!(decode(&b64(&bytes)).is_none());
        bytes.push(4);
        assert!(decode(&b64(&bytes)).is_none());
        bytes.pop();
        bytes[1]&=127;
        assert_eq!(bytes,bare);
    }
}

#[test]
fn new_earrings_leave_v1_appearance_readable() {
    for design in 4..=6 {
        for ink in [[0;3],[1,2,0],[0,1,2],[2,2,2]] {
            let mut s=Settings {on:true, two_tone:true, palette_b:true, native_ink:ink,
                brows:Some([10,20,30]), beard:Some([40,50,60]), ..Settings::default()};
            let bare=encode(&s);
            s.earrings=design;
            let encoded=encode(&s);
            let mut bytes=unb64(&encoded).unwrap();
            assert_eq!(bytes[1]&128,0);
            let mut current=decode(&encoded).unwrap();
            assert_eq!(current.earrings,design);
            assert_eq!(current.native_ink,ink);
            current.earrings=0;
            assert_eq!(encode(&current),bare);
            // The prior decoder consumes only the low six bits here.
            *bytes.last_mut().unwrap()&=63;
            assert_eq!(encode(&decode(&b64(&bytes)).unwrap()),bare);
            bytes.pop();
            assert!(decode(&b64(&bytes)).is_none());
        }
    }
}
