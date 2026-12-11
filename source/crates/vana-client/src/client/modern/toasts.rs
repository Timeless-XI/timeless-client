//! Timeless XI: chat pop-ups (owner 2026-12-10, "Chat window ideas" 5): a tell, a line naming us or a party invite
//! also shows near the top of the screen for about five seconds, fading steadily the whole time until it is gone (the
//! pointer over one holds it). The invite's has Accept and Decline (prtyjoin's answer).

use super::super::World;
use super::Modern;
use egui::{Color32, FontId, Id, Order, Rect, Sense, pos2, vec2};

/// How long one shows.
const LIFE: f64 = 5.0;
/// The most shown at once (the newest).
const MOST: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Tell,
    Mention,
    Invite { alliance: bool },
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub kind: Kind,
    pub who: String,
    pub text: String,
    pub at: f64,
}

#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
    /// The invite already shown (its inviter): one pop-up per invite.
    invite: Option<String>,
}

impl Toasts {
    pub fn push(&mut self, t: Toast) {
        self.list.push(t);
        if self.list.len() > 8 {
            self.list.remove(0);
        }
    }

    /// The pending invite (World::invite) shows once; gone, its pop-up goes too.
    pub fn watch_invite(&mut self, invite: Option<(&str, bool)>, now: f64) {
        match invite {
            Some((name, alliance)) if self.invite.as_deref() != Some(name) => {
                self.invite = Some(name.to_string());
                let text = if alliance { "invites you to an alliance." } else { "invites you to a party." };
                self.push(Toast { kind: Kind::Invite { alliance }, who: name.to_string(), text: text.into(), at: now });
            }
            Some(_) => {}
            None => {
                self.invite = None;
                self.list.retain(|t| !matches!(t.kind, Kind::Invite { .. }));
            }
        }
    }

    /// Its opacity at `now`: full when it comes, down to nothing over its life.
    pub fn alpha(t: &Toast, now: f64) -> f32 {
        (1.0 - (now - t.at) / LIFE).clamp(0.0, 1.0) as f32
    }

    fn prune(&mut self, now: f64) {
        self.list.retain(|t| now - t.at < LIFE);
    }
}

/// The pop-ups for this frame; an invite answered here goes to the server.
pub fn draw(ctx: &egui::Context, m: &Modern, w: &mut World, now: f64) {
    let inv = w.invite.as_ref().map(|i| (i.name.clone(), i.alliance));
    w.chat_toast_list.watch_invite(inv.as_ref().map(|(n, a)| (n.as_str(), *a)), now);
    w.chat_toast_list.prune(now);
    if !w.chat_toasts || w.chat_toast_list.list.is_empty() {
        return;
    }
    let dt = ctx.input(|i| i.stable_dt) as f64;
    let screen = ctx.content_rect();
    let (wd, mut y) = (380.0_f32.min(screen.width() * 0.6), screen.min.y + screen.height() * 0.11);
    let mut answer = None;
    let n = w.chat_toast_list.list.len();
    for t in w.chat_toast_list.list.iter_mut().skip(n.saturating_sub(MOST)).rev() {
        let a = Toasts::alpha(t, now);
        let accent = match t.kind {
            Kind::Tell => super::chatlook::TELL,
            Kind::Mention => m.theme.color("gold"),
            Kind::Invite { .. } => Color32::from_rgb(0x7f, 0xd1, 0xff),
        };
        let invite = matches!(t.kind, Kind::Invite { .. });
        let h = if invite { 66.0 } else { 44.0 };
        let r = Rect::from_min_size(pos2(screen.center().x - wd / 2.0, y), vec2(wd, h));
        y += h + 6.0;
        let id = Id::unique(("chat toast", t.who.as_str(), t.at.to_bits()));
        let area = egui::Area::new(id).order(Order::Foreground).fixed_pos(r.min).interactable(true);
        area.show(ctx, |ui| {
            let (rr, resp) = ui.allocate_exact_size(r.size(), Sense::hover());
            // The pointer over it holds it where it is.
            if resp.hovered() {
                t.at = (t.at + dt).min(now);
            }
            let p = ui.painter();
            p.rect_filled(rr, 8.0, m.theme.color("charcoal").gamma_multiply(0.94 * a));
            p.rect_stroke(rr, 8.0, egui::Stroke::new(1.0, accent.gamma_multiply(0.7 * a)), egui::StrokeKind::Inside);
            p.rect_filled(
                Rect::from_min_max(pos2(rr.min.x + 6.0, rr.min.y + 8.0), pos2(rr.min.x + 9.0, rr.max.y - 8.0)),
                1.5,
                accent.gamma_multiply(a),
            );
            let label = match t.kind {
                Kind::Tell => "Tell",
                Kind::Mention => "Mentioned you",
                Kind::Invite { alliance: true } => "Alliance invite",
                Kind::Invite { alliance: false } => "Party invite",
            };
            let x = rr.min.x + 18.0;
            let top = rr.min.y + 7.0;
            let head = p.layout_no_wrap(
                format!("{}  \u{b7}  {label}", t.who),
                super::chatlook::strong(m.theme.small),
                accent.gamma_multiply(a),
            );
            p.galley(pos2(x, top), head, accent);
            let body = super::kit::elide(ui, &t.text, &FontId::proportional(m.theme.small), rr.max.x - 12.0 - x);
            p.text(
                pos2(x, top + m.theme.small + 5.0),
                egui::Align2::LEFT_TOP,
                body,
                FontId::proportional(m.theme.small),
                m.theme.color("text").gamma_multiply(a),
            );
            if let Kind::Invite { .. } = t.kind {
                let by = rr.max.y - 26.0;
                for (k, (name, yes)) in [("Accept", true), ("Decline", false)].into_iter().enumerate() {
                    let b = Rect::from_min_size(pos2(x + k as f32 * 92.0, by), vec2(84.0, 20.0));
                    let br = ui.interact(b, id.with(name), Sense::click());
                    let c = if yes { accent } else { m.theme.color("muted") };
                    let fill = if br.hovered() { 0.38 } else { 0.2 };
                    ui.painter().rect_filled(b, 4.0, c.gamma_multiply(fill * a));
                    ui.painter().text(
                        b.center(),
                        egui::Align2::CENTER_CENTER,
                        name,
                        FontId::proportional(m.theme.small),
                        Color32::WHITE.gamma_multiply(a),
                    );
                    if br.clicked() {
                        answer = Some(yes);
                    }
                }
            }
        });
    }
    if let Some(yes) = answer {
        super::super::partymenu::answer_invite(w, yes);
        w.chat_toast_list.list.retain(|t| !matches!(t.kind, Kind::Invite { .. }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_over_five_seconds() {
        let t = Toast { kind: Kind::Tell, who: "Tera".into(), text: "hi".into(), at: 10.0 };
        assert_eq!(Toasts::alpha(&t, 10.0), 1.0);
        assert!((Toasts::alpha(&t, 12.5) - 0.5).abs() < 1e-6);
        assert_eq!(Toasts::alpha(&t, 15.0), 0.0);
    }

    #[test]
    fn one_popup_per_invite() {
        let mut ts = Toasts::default();
        ts.watch_invite(Some(("Koru", false)), 1.0);
        ts.watch_invite(Some(("Koru", false)), 2.0);
        assert_eq!(ts.list.len(), 1);
        ts.watch_invite(None, 3.0);
        assert!(ts.list.is_empty());
    }
}
