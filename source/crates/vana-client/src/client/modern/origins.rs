use super::*;
use crate::client::tl_studio::{Studio, workbench::Palette};

pub(super) fn tools(
    ui: &mut Ui,
    m: &Modern,
    c: &Page,
    mut look: Option<&mut Settings>,
    has: looks::Has,
    stage: &mut Studio,
) {
    let race = c.view.race as u8 + 1;
    let face = c.view.face as u16 * 2;
    let small=ui.ctx().content_rect().height()<752.;
    let tight=ui.ctx().content_rect().height()<711.;
    let w = ui.available_width();
    let name = looks::RACES[c.view.race.min(7)].1;
    panel_heading(ui,m,&format!("{name}   ·   Style {}",c.view.face+1),None);
    caption(ui, m, "Lighting");
    toggles(
        ui,
        m,
        "preview light",
        &mut stage.session.light,
        &[(0,"Portrait"), (1,"Hall"), (4,"Day"), (2,"Warm"), (3,"Night")],
        (w - 18.) / 5.,
    );
    ui.add_space(7.);
    if !small {caption(ui, m, "Camera");}
    let mut angle=stage.view_index();
    toggles(
        ui,
        m,
        "preview turn",
        &mut angle,
        &[(1,"Front"),(2,"Angle"),(3,"Left"),(4,"Right"),(5,"Back")],
        (w-18.)/5.,
    );
    if angle != 0 && angle != stage.view_index() {
        stage.view_angle([0.,0.,36.,90.,-90.,180.][angle]);
    }
    let frames=[0.,1.25,1.,0.78,0.];
    let current=(1..=4).find(|&i|(stage.zoom_wanted()-frames[i]).abs()<0.002).unwrap_or(0);
    let mut shot=current;
    toggles(
        ui,
        m,
        "framing",
        &mut shot,
        &[(1, "Detail"), (2, "Face"), (3, "Bust"), (4, "Body")],
        (w - 15.) / 4.,
    );
    if shot != 0 && shot!=current {
        stage.set_zoom(frames[shot]);
    }
    let Some(s) = look.as_mut() else { return };
    if s.retail {
        ui.add_space(8.);
        words(
            ui,
            m,
            "Your HD edits are kept while you try the original faces.",
            m.theme.color("muted"),
        );
        return;
    }
    ui.add_space(9.);
    if !small {caption(ui, m, "Current draft");}
    let draft = stage.session.draft(race, face);
    draft.record(s, ui.input(|i| i.pointer.primary_down()));
    // Use the modifiers on the key event. A complete chord can be
    // pressed and released between frames, including on the test driver.
    let (undo, redo) = ui.input(|i| {
        i.events.iter().find_map(|event| {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = event
                && modifiers.command && !modifiers.alt
            {
                return match key {
                    egui::Key::Z => Some((!modifiers.shift, modifiers.shift)),
                    egui::Key::Y => Some((false, true)),
                    _ => None,
                };
            }
            None
        }).unwrap_or_default()
    });
    ui.horizontal(|ui| {
        let half = (w - ui.spacing().item_spacing.x - 2.) / 2.;
        if button(ui, m, "Undo", half, false, !draft.can_undo()) || undo {
            draft.step(s, false);
        }
        if button(ui, m, "Redo", half, false, !draft.can_redo()) || redo {
            draft.step(s, true);
        }
    });
    let mut peek = false;
    ui.horizontal(|ui| {
        let half = (w - ui.spacing().item_spacing.x - 2.) / 2.;
        if button(
            ui,
            m,
            if draft.pin.is_some() {
                "Update pin"
            } else {
                "Pin look"
            },
            half,
            false,
            false,
        ) {
            draft.pin = Some((**s).clone());
        }
        if button(ui, m, "Restore pin", half, false, draft.pin.is_none()) {
            if let Some(pinned) = &draft.pin {
                **s = pinned.clone();
            }
        }
    });
    if let Some(pin) = draft.pin.as_ref() {
        let (rect, response) = ui.allocate_exact_size(vec2(w, 34.), Sense::click_and_drag());
        peek = response.is_pointer_button_down_on();
        let edge = m.theme.color(if peek || response.hovered() {
            "focus"
        } else {
            "muted"
        });
        ui.painter()
            .rect_filled(rect, 3., edge.gamma_multiply(0.12));
        ui.painter()
            .rect_stroke(rect, 3., Stroke::new(1., edge), egui::StrokeKind::Inside);
        for (i, c) in [pin.hair, pin.eyes, pin.lips].into_iter().enumerate() {
            ui.painter().circle_filled(
                pos2(rect.left() + 15. + i as f32 * 16., rect.center().y),
                6.,
                c32(c),
            );
        }
        ui.painter().text(
            pos2(rect.center().x + 22., rect.center().y),
            Align2::CENTER_CENTER,
            if peek {
                "Showing pinned look"
            } else {
                "Hold to compare"
            },
            FontId::proportional(m.theme.ui),
            m.theme.color("text"),
        );
    } else {
        words(
            ui,
            m,
            "Pin your look to compare edits.",
            m.theme.color("muted"),
        );
    }
    stage.session.compare = peek;
    ui.add_space(8.);
    if !tight {caption(ui, m, "Hair, eyes & lips");}
    ui.horizontal(|ui| {
        let half = (w - ui.spacing().item_spacing.x - 2.) / 2.;
        if button(ui, m, "Copy colors", half, false, false) {
            stage.session.palette = Some(Palette::from(s, has));
        }
        if button(
            ui,
            m,
            "Apply colors",
            half,
            false,
            stage.session.palette.is_none(),
        ) {
            if let Some(pal) = &stage.session.palette {
                pal.apply(s, has);
            }
        }
    });
    ui.add_space(5.);
    let columns=if small {3}else{2};
    for row in SCHEMES.chunks(columns) {
        ui.horizontal(|ui| {
            let half = (w - ui.spacing().item_spacing.x*(columns-1)as f32 - 2.) / columns as f32;
            for entry in row {
                let (r, resp) = ui.allocate_exact_size(vec2(half, 33.), Sense::click());
                let p = ui.painter();
                let chosen = entry.active(s, has);
                let color = m.theme.color(if chosen {
                    "gold"
                } else if resp.hovered() {
                    "focus"
                } else {
                    "muted"
                });
                p.rect_filled(r, 3., Color32::from_black_alpha(70));
                p.rect_stroke(
                    r,
                    3.,
                    Stroke::new(
                        1.,
                        color.gamma_multiply(if chosen || resp.hovered() { 1. } else { 0.28 }),
                    ),
                    egui::StrokeKind::Inside,
                );
                if small {
                    for (j,x) in entry.colors.iter().enumerate() {
                        let step=(r.width()-6.)/4.;
                        let start=r.min+vec2(3.+j as f32*step,3.);
                        p.rect_filled(egui::Rect::from_min_size(start,vec2(step,7.)),0.,c32(*x));
                    }
                    p.text(r.center()+vec2(0.,5.),Align2::CENTER_CENTER,entry.name,
                        FontId::proportional(m.theme.small),m.theme.color(if chosen {"gold"}else{"text"}));
                } else {
                for (j, x) in entry.colors.iter().enumerate() {
                    let pt = pos2(r.left() + 13. + j as f32 * 12., r.center().y);
                    p.circle_filled(pt, 5.8, c32(*x));
                    p.circle_stroke(pt, 5.8, Stroke::new(0.7, color));
                }
                p.text(
                    pos2(r.left() + 62., r.center().y),
                    Align2::LEFT_CENTER,
                    entry.name,
                    FontId::proportional(m.theme.small),
                    m.theme.color(if chosen { "gold" } else { "text" }),
                );
                }
                if resp.clicked() {
                    entry.apply(s, has);
                }
            }
        });
    }
    if !small {
        ui.add_space(4.);
        words(ui,m,"Drafts last until you leave creation.",m.theme.color("muted"));
    }
}

struct Scheme {
    name: &'static str,
    colors: [[u8; 3]; 4],
}
const SCHEMES: [Scheme; 6] = [
    Scheme {
        name: "Chestnut",
        colors: [[64, 36, 25], [159, 96, 57], [96, 104, 58], [151, 86, 73]],
    },
    Scheme {
        name: "Frost",
        colors: [
            [92, 89, 112],
            [229, 224, 236],
            [77, 120, 137],
            [136, 78, 87],
        ],
    },
    Scheme {
        name: "Ember",
        colors: [[114, 32, 30], [227, 118, 51], [140, 93, 44], [164, 62, 55]],
    },
    Scheme {
        name: "Lagoon",
        colors: [[23, 38, 51], [63, 162, 153], [64, 129, 120], [148, 85, 78]],
    },
    Scheme {
        name: "Wheat",
        colors: [
            [174, 123, 62],
            [247, 223, 164],
            [77, 101, 131],
            [170, 102, 89],
        ],
    },
    Scheme {
        name: "Dusk",
        colors: [[34, 22, 43], [143, 91, 127], [116, 91, 139], [135, 60, 85]],
    },
];
impl Scheme {
    fn apply(&self, s: &mut Settings, has: looks::Has) {
        let [hair, tip, eyes, lips] = self.colors;
        s.hair = hair;
        if (has.race, has.style) != (1, 5) && looks::TWO_TONE {
            s.tip = tip;
            s.two_tone = true;
            s.tip_start = looks::gradient_center(has);
            s.tip_blend = 0.33;
        }
        if has.iris {
            s.eyes = eyes;
        }
        if has.lips {
            s.lips = lips;
        }
    }
    fn active(&self, s: &Settings, h: looks::Has) -> bool {
        let [root, tip, eyes, lips] = self.colors;
        s.hair == root
            && (!h.iris || s.eyes == eyes)
            && (!h.lips || s.lips == lips)
            && ((h.race, h.style) == (1, 5) || (s.two_tone && s.tip == tip))
    }
}
#[cfg(test)]
mod origins_tests {
    use super::*;
    #[test]
    fn palette_preserves_manual_placement_and_resets_both_stops() {
        for race in 1..=8 {
            for style in 1..=8u16 {
                let f=2*(style-1);
                let has=looks::layers_of(race,f);
                for b in 0..=1 {
                    let mut old=looks::start_for(race,f+1-b).unwrap();
                    let next=looks::start_for(race,f+b).unwrap();
                    old.two_tone=true;
                    old.tip_start=0.91; old.tip_blend=0.43;
                    old.blush=0.38;
                    if race==7 && style>1 {
                        old.native_ink[0]=0;
                        old.marks.resize(MARKS.len(),0);
                        old.marks[style as usize-2]=LEFT;
                    }
                    let marks=old.marks.clone();
                    use_base(&mut old,next.clone(),has);
                    assert_eq!(old.palette_b,b==1);
                    assert_eq!(old.hair,next.hair);
                    assert!(!old.two_tone);
                    assert_eq!(old.tip_start,next.tip_start);
                    assert_eq!(old.tip_blend,next.tip_blend);
                    assert_eq!(old.marks,marks);
                    assert_eq!(old.blush,0.38);
                    if race==7 && style>1 {assert_eq!(old.native_ink[0],0);}
                }
            }
        }
    }
    #[test]
    fn camera_follows_the_actual_turn() {
        let mut stage=Studio::default();
        for (key,a) in [(1,0.),(2,36.),(3,90.),(4,-90.),(5,180.)] {
            stage.view_angle(a);
            assert_eq!(stage.view_index(),key);
            stage.turn_by(720.);
            assert_eq!(stage.view_index(),key);
            stage.turn_by(5.);
            assert_eq!(stage.view_index(),0);
        }
    }
    #[test]
    fn schemes_on_all_styles() {
        for race in 1..=8 {
            for style in 1..=8 {
                let f = 2 * (style as u16 - 1);
                let h = looks::layers_of(race, f);
                let mut s = looks::start_for(race, f).unwrap();
                s.brows = Some([37, 14, 16]);
                s.blush = 0.2;
                let original = s.clone();
                for sc in &SCHEMES {
                    sc.apply(&mut s, h);
                    assert!(sc.active(&s, h));
                    assert_eq!(s.native_ink, original.native_ink);
                    assert_eq!(s.marks, original.marks);
                    assert_eq!(s.brows, original.brows);
                    assert_eq!(s.blush, original.blush);
                    assert_eq!(s.two_tone, (race, style) != (1, 5));
                    let mut copy = original.clone();
                    Palette::from(&s, h).apply(&mut copy, h);
                    assert_eq!(s, copy);
                    assert!((0.15..=0.95).contains(&s.tip_start));
                }
            }
        }
    }

    #[test]
    fn appearance_round_trip_all_models() {
        use crate::client::timeless::lookcode::{decode, encode};
        for r in 1..=8 {
            for i in 0..8 {
                let mut s = looks::start_for(r, 2 * i).unwrap();
                let h = looks::layers_of(r, 2 * i);
                let (brow, beard) = looks::groom::available(r, h.style);
                if brow {
                    s.brows = Some([65, 31, 18]);
                }
                if beard {
                    s.beard = Some([42, 20, 9]);
                }
                s.native_ink = match (r, i) {
                    (7, 1..=7) | (1, 4) => [2, 0, 0],
                    (1, 5) => [0, 1, 2],
                    _ => [0; 3],
                };
                s.mark_colours.resize(MARKS.len(), None);
                if r == 7 && i > 0 {
                    s.mark_colours[i as usize - 1] = Some([44, 110, 125]);
                }
                s.mark_levels.resize(MARKS.len(), None);
                for (k, v) in s.marks.iter_mut().enumerate() {
                    if let Some(kind) = h.detail(k) {
                        if k % 4 == 1 && kind != looks::Kind::Ink {
                            *v = BOTH;
                            s.mark_levels[k] = Some(1.50);
                        }
                    }
                }
                for scheme in SCHEMES.iter() {
                    scheme.apply(&mut s, h);
                    let code = encode(&s);
                    let back = decode(&code).unwrap();
                    assert_eq!(encode(&back), code);
                    assert_eq!(back.native_ink, s.native_ink);
                    assert_eq!(back.brows, s.brows);
                    assert_eq!(back.beard, s.beard);
                    if r == 7 && i > 0 {
                        assert_eq!(looks::ancestral_tint(&back, i as usize - 1), [44, 110, 125]);
                    }
                }
            }
        }
    }
    #[test]
    fn shuffle_only_uses_listed_details() {
        for r in 1..=8 {
            for i in 0..8 {
                let mut s = looks::start_for(r, 2 * i).unwrap();
                let h = looks::layers_of(r, 2 * i);
                for n in 1..=80 {
                    s.two_tone = true;
                    super::super::surprise(&mut s, h, n, r == 7);
                    assert_eq!(s.two_tone, (r, i) != (1, 4));
                    assert!((0.15..=0.95).contains(&s.tip_start));
                    for (k, side) in s.marks.iter().copied().enumerate() {
                        if side != 0 {
                            assert!(h.detail(k).is_some(), "{r} {i} {k}");
                            assert!(side <= BOTH);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn same_style_paste_keeps_custom_gradient() {
        let mut a=looks::start_for(7,8).unwrap();
        let h=looks::layers_of(7,8);
        a.two_tone=true;
        a.tip_start=0.86;
        a.tip_blend=0.37;
        let clip=Palette::from(&a,h);
        let mut b=looks::start_for(7,9).unwrap();
        clip.apply(&mut b,h);
        assert_eq!((b.tip_start,b.tip_blend),(0.86,0.37));
        let other=looks::layers_of(2,2);
        clip.apply(&mut b,other);
        assert_eq!(b.tip_start,looks::gradient_center(other));
    }

    #[test]
    fn copy_across_faces_preserves_unsupported_colors() {
        let a = looks::start_for(5, 0).unwrap();
        let mut b = looks::start_for(2, 0).unwrap();
        b.lips = [118, 63, 68];
        Palette::from(&a, looks::layers_of(5, 0)).apply(&mut b, looks::layers_of(2, 0));
        assert_eq!(b.lips, [118, 63, 68]);
        let mut c = looks::start_for(1, 8).unwrap();
        b.two_tone = true;
        Palette::from(&b, looks::layers_of(2, 0)).apply(&mut c, looks::layers_of(1, 8));
        assert!(!c.two_tone);
    }
}
