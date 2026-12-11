//! Timeless XI: a look for every character that has none of its own (owner 2026-12-10: "many of the NPCs that took the
//! new HD look all have white hair, including companions ... diverse colors of hair and even some face markings. Keep
//! lips and eyes pretty standard with just a small variance").
//!
//! The HD faces keep their hair recolour-ready (a light neutral the look tints, build 20), so a character drawn without
//! a look shows it near white. NPCs, companions and players who never saved a look get one here instead: the face's own
//! colours, a hair colour from a natural palette (a few rarer dyed shades), sometimes a marking or freckles, the eyes
//! and lips only nudged. The same character always gets the same look (seeded by its id).

use super::looks::{self, BOTH, Kind, Settings};

/// Hair colours and how often each comes up (weights). Mostly natural; white and silver kept rare.
const HAIR: &[([u8; 3], u32)] = &[
    ([24, 21, 20], 9),    // black
    ([46, 32, 25], 11),   // espresso
    ([74, 50, 34], 12),   // dark brown
    ([104, 70, 44], 11),  // brown
    ([126, 66, 38], 8),   // chestnut
    ([140, 56, 32], 6),   // auburn
    ([176, 88, 44], 5),   // copper
    ([198, 112, 60], 4),  // ginger
    ([150, 118, 76], 6),  // dark blonde
    ([206, 166, 98], 6),  // golden blonde
    ([222, 196, 140], 4), // honey blonde
    ([120, 106, 94], 4),  // ash brown
    ([168, 166, 162], 2), // silver
    ([228, 224, 214], 2), // white
    ([136, 32, 40], 2),   // wine red (dyed)
    ([84, 46, 82], 1),    // plum (dyed)
    ([46, 58, 92], 1),    // midnight blue (dyed)
];

/// Marking colours (ink).
const INK: &[[u8; 3]] = &[[62, 36, 24], [40, 30, 28], [110, 34, 34], [34, 44, 76], [24, 22, 22], [92, 70, 40]];

/// How often a character has an ink marking, and freckles or a mole, in a hundred.
const INK_CHANCE: u64 = 30;
const SKIN_CHANCE: u64 = 22;

/// splitmix64: small, fast and the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }

    /// -r ..= r
    fn spread(&mut self, r: i32) -> i32 {
        self.below((2 * r + 1) as u64) as i32 - r
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn nudge(c: [u8; 3], rng: &mut Rng, r: i32) -> [u8; 3] {
    // One shift for all three keeps the hue; a smaller one per channel keeps it from looking cloned.
    let all = rng.spread(r);
    c.map(|v| (v as i32 + all + rng.spread(r / 3)).clamp(0, 255) as u8)
}

/// What a character's look is seeded by: a zone's own NPCs (index under 0x700) by their id, which never changes; one
/// the server makes as it goes (companions, summoned NPCs: index 0x700 and up, a new id at every spawn) by its name,
/// so a companion keeps its look from one summon to the next.
pub fn seed_of(id: u32, name: &str) -> u32 {
    if id & 0xFFF < 0x700 || name.is_empty() {
        return id;
    }
    // FNV-1a
    name.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// The look for a character without one (`seed` from `seed_of`): None where the face has no custom look.
pub fn for_character(id: u32, race: u8, face: u16) -> Option<Settings> {
    if !looks::supported(race, face) {
        return None;
    }
    let start = Settings { on: true, ..Settings::default() };
    let mut s = looks::seed_any(race, looks::model_face(race, face), &start)?;
    s.on = true;
    s.retail = false;
    s.two_tone = false;
    let mut rng = Rng(0x7131_E555_0000_0000 ^ ((race as u64) << 40) ^ ((face as u64) << 32) ^ id as u64);
    rng.next();

    let total: u32 = HAIR.iter().map(|h| h.1).sum();
    let mut pick = rng.below(total as u64) as u32;
    let hair = HAIR.iter().find(|h| {
        if pick < h.1 {
            true
        } else {
            pick -= h.1;
            false
        }
    });
    s.hair = nudge(hair.map_or(s.hair, |h| h.0), &mut rng, 8);
    s.tip = s.hair;
    // Eyes and lips: the face's own, only nudged.
    s.eyes = nudge(s.eyes, &mut rng, 10);
    s.lips = nudge(s.lips, &mut rng, 6);
    s.blush = if rng.below(100) < 25 { 0.08 + rng.unit() * 0.17 } else { 0.0 };

    let n = looks::mark_names(race).len();
    s.marks = vec![0; looks::MARKS.len()];
    let ink: Vec<usize> = looks::mark_groups(race).into_iter().flat_map(|g| g.1).collect();
    if !ink.is_empty() && rng.below(100) < INK_CHANCE {
        let k = ink[rng.below(ink.len() as u64) as usize];
        s.marks[k] = BOTH;
        s.mark_colour = INK[rng.below(INK.len() as u64) as usize];
        s.mark_strength = 0.45 + rng.unit() * 0.3;
    }
    let skin: Vec<usize> = (0..n)
        .filter(|&k| matches!(looks::mark_kind(race, k), Some(Kind::Freckle) | Some(Kind::Mole)))
        .collect();
    if !skin.is_empty() && rng.below(100) < SKIN_CHANCE {
        let k = skin[rng.below(skin.len() as u64) as usize];
        s.marks[k] = BOTH;
        s.mark_levels = vec![None; looks::MARKS.len()];
        s.mark_levels[k] = Some(0.6 + rng.unit() * 0.4);
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_character_same_look_and_varied_across_many() {
        let a = for_character(0x0101_0123, 2, 4);
        assert!(a.is_some());
        assert_eq!(a, for_character(0x0101_0123, 2, 4));
        let mut hairs = std::collections::HashSet::new();
        let mut white = 0;
        let mut marked = 0;
        for id in 0..400u32 {
            let s = for_character(0x0100_0000 + id * 7, 2, 4).unwrap();
            hairs.insert(s.hair.map(|v| v / 40));
            if s.hair.iter().all(|&v| v > 200) {
                white += 1;
            }
            if s.marks.iter().any(|&m| m != 0) {
                marked += 1;
            }
        }
        assert!(hairs.len() >= 12, "{} hair colours", hairs.len());
        assert!(white < 40, "{white} near-white of 400");
        assert!((60..240).contains(&marked), "{marked} marked of 400");
    }

    #[test]
    fn eyes_and_lips_stay_close_to_the_face() {
        let base = looks::seed_any(1, 2, &Settings::default()).unwrap();
        for id in 0..200u32 {
            let s = for_character(id, 1, 3).unwrap();
            for c in 0..3 {
                assert!((s.eyes[c] as i32 - base.eyes[c] as i32).abs() <= 14);
                assert!((s.lips[c] as i32 - base.lips[c] as i32).abs() <= 8);
            }
        }
    }

    #[test]
    fn spawned_characters_keep_their_look_by_name() {
        // A zone's own NPC: by id.
        assert_eq!(seed_of(0x0100_D123, "Guard"), 0x0100_D123);
        // A companion: the same name at two spawns (two ids) is the same look.
        let a = seed_of(0x0100_D701, "Odette");
        assert_eq!(a, seed_of(0x0100_D7A4, "Odette"));
        assert_ne!(a, seed_of(0x0100_D701, "Soren"));
    }

    #[test]
    fn unsupported_faces_get_none() {
        assert!(for_character(1, 7, 30).is_none());
        assert!(for_character(1, 0, 0).is_none());
    }
}
