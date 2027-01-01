//! Race rows and style tiles use the same lossless Hall of Origins portraits.
//! The normal updater replaces the executable, so every release carries its own set.
use super::*;

const SIDE: usize = 192;
const RGBA_LEN: usize = SIDE * SIDE * 4;
const PORTRAITS: &[u8] = include_bytes!("../../../assets/timeless/stylecards.zip");

fn bundled(name: &str) -> Option<Vec<u8>> {
    use std::io::{Cursor, Read};

    // Modern::texture caches the result. Inflate just the selected card on a cache miss.
    let mut pack = zip::ZipArchive::new(Cursor::new(PORTRAITS)).ok()?;
    let card = pack.by_name(name).ok()?;
    if card.size() != RGBA_LEN as u64 {
        return None;
    }
    let mut pixels = Vec::with_capacity(RGBA_LEN);
    card.take(RGBA_LEN as u64 + 1).read_to_end(&mut pixels).ok()?;
    (pixels.len() == RGBA_LEN).then_some(pixels)
}

fn portrait(race: usize, style: usize, override_dir: Option<&std::path::Path>) -> Option<Vec<u8>> {
    if race >= 8 || style >= 8 {
        return None;
    }
    let name = format!("{}{}.rgba", race + 1, style + 1);
    // An explicit studio override may supply a subset of the thumbnails.
    // Ignore stale sidecar folders on player machines after an update.
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        let path = dir.join(&name);
        if std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() == RGBA_LEN as u64)
            && let Ok(bytes) = std::fs::read(path)
            && bytes.len() == RGBA_LEN
        {
            return Some(bytes);
        }
    }
    bundled(&name)
}

pub(super) fn thumb(ui: &Ui, m: &Modern, race: usize, style: usize) -> Option<egui::TextureId> {
    let key = format!("tl face {}-{}", race, style);
    m.texture(ui.ctx(), &key, || {
        let dir = std::env::var_os("TIMELESS_STYLE_SHEET").map(std::path::PathBuf::from);
        let bytes = portrait(race, style, dir.as_deref())?;
        Some(egui::ColorImage::from_rgba_unmultiplied([SIDE, SIDE], &bytes))
    })
}

#[cfg(test)]
mod portrait_tests {
    use super::*;

    #[test]
    fn all_eight_rows_have_eight_distinct_portraits_without_external_files() {
        let mut seen = std::collections::HashSet::new();
        for race in 0..8 {
            for style in 0..8 {
                let card = portrait(race, style, None).expect("missing style portrait");
                assert_eq!(card.len(), RGBA_LEN);
                assert!(card.chunks_exact(4).any(|px| px[3] != 0));
                assert!(seen.insert(card), "repeated portrait at {race}/{style}");
            }
        }
        assert!(portrait(8, 0, None).is_none());
        assert!(portrait(0, 8, None).is_none());
    }
}

pub(super) fn photo(p: &egui::Painter, tex: egui::TextureId, rect: Rect) {
    p.image(
        tex,
        rect,
        Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
        Color32::WHITE,
    );
}
pub(super) fn race(
    ui: &mut Ui,
    m: &Modern,
    k: usize,
    label: &str,
    on: bool,
    live: bool,
) -> egui::Response {
    let Some(tex) = thumb(
        ui,
        m,
        k,
        [0, 1, 0, 0, 1, 0, 4, 0].get(k).copied().unwrap_or(0),
    ) else {
        return choice(ui, m, label, None, on, live);
    };
    let w = ui.available_width();
    let (rect, res) = ui.allocate_exact_size(
        vec2(w, 48.),
        if live { Sense::click() } else { Sense::hover() },
    );
    let p = ui.painter();
    let panel = if on {
        "controls/list_row_selected"
    } else if live && res.hovered() {
        "controls/list_row_hover"
    } else {
        "controls/list_row_normal"
    };
    super::super::rows::face_with(p, m, rect, panel, Color32::WHITE, true);
    photo(
        p,
        tex,
        Rect::from_min_size(rect.min + vec2(3., 2.), vec2(44., 44.)),
    );
    p.text(
        pos2(rect.left() + 61., rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(
            m.theme.ui * 1.06,
            FontFamily::Name(super::super::STRONG.into()),
        ),
        m.theme.color(if on { "gold" } else { "text" }),
    );
    if on {
        diamond(
            p,
            pos2(rect.right() - 18., rect.center().y),
            4.,
            m.theme.color("focus"),
        );
    }
    ui.add_space(2.);
    res
}
pub(super) fn tile(ui: &Ui, m: &Modern, tile: Rect, race: usize, i: usize, on: bool) -> bool {
    let Some(tex) = thumb(ui, m, race, i) else {
        return false;
    };
    let p = ui.painter();
    let sz = tile.width().min(tile.height() - 19.) - 4.;
    let portrait = Rect::from_center_size(
        pos2(tile.center().x, tile.top() + 2. + sz * 0.5),
        vec2(sz, sz),
    );
    photo(p, tex, portrait);
    p.text(
        pos2(tile.center().x, tile.bottom() - 11.),
        Align2::CENTER_CENTER,
        format!("Style {}", i + 1),
        FontId::proportional(m.theme.small),
        m.theme.color(if on { "gold" } else { "text" }),
    );
    true
}
pub(super) fn recap(
    ui: &mut Ui,
    m: &Modern,
    gu: Option<&GameUi>,
    c: &Page,
    s: Option<&Settings>,
    live: bool,
    out: &mut Pointer,
) {
    let v = c.view;
    let w = ui.available_width();
    caption(ui, m, "Your adventurer");
    let at = |k: usize, i: usize| rows(gu, k).get(i).cloned().unwrap_or_default();
    let mut swatches = vec![];
    let summary = if let Some(s) = s {
        if s.retail {
            format!("Retail {}", if v.hair == 1 { "B" } else { "A" })
        } else {
            let h = looks::layers_of(v.race as u8 + 1, (v.face * 2) as u16);
            swatches.push(s.hair);
            if s.two_tone {
                swatches.push(s.tip);
            }
            if h.iris {
                swatches.push(s.eyes);
            }
            if h.lips {
                swatches.push(s.lips);
            }
            if s.two_tone {
                "HD   ·   Two-tone".to_string()
            } else {
                "HD".to_string()
            }
        }
    } else {
        "Original".into()
    };
    for (step, title, line) in [
        (0, "Race", at(0, v.race)),
        (
            1,
            "Style",
            format!("{}   ·   {}", v.face + 1, at(3, v.size)),
        ),
        (2, "Look", summary),
        (4, "Job", at(4, v.job)),
        (6, "Nation", at(6, v.nation)),
    ] {
        let (r, resp) = ui.allocate_exact_size(
            vec2(w, 37.),
            if live { Sense::click() } else { Sense::hover() },
        );
        let p = ui.painter();
        if live && resp.hovered() {
            p.rect_filled(r, 3., m.theme.color("focus").gamma_multiply(0.15));
        }
        p.text(
            pos2(r.left() + 6., r.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(m.theme.small),
            m.theme.color("muted"),
        );
        p.text(
            pos2(r.left() + 87., r.center().y),
            Align2::LEFT_CENTER,
            line,
            FontId::proportional(m.theme.ui),
            m.theme.color("text"),
        );
        if step == 2 {
            for (j, x) in swatches.iter().rev().enumerate() {
                let pt = pos2(r.right() - 34. - j as f32 * 17., r.center().y);
                p.circle_filled(pt, 7., c32(*x));
                p.circle_stroke(pt, 7., Stroke::new(0.8, m.theme.color("muted")));
            }
        }
        p.text(
            pos2(r.right() - 8., r.center().y),
            Align2::RIGHT_CENTER,
            "›",
            FontId::proportional(m.theme.ui * 1.2),
            m.theme.color("gold"),
        );
        if resp.clicked() && live {
            out.goto = Some(step);
        }
    }
    ui.add_space(6.);
    words(
        ui,
        m,
        "Select a row to revisit that choice.",
        m.theme.color("muted"),
    );
}
