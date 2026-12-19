//! Keep scene colour continuous across a map swap. Work after daylight and
//! night grading so changing the renderer's light history can't reset the tint.
//! Sky, fog, weather animation, shadow direction and draw distance stay independent.
use crate::dat::weather::Lighting;
use glam::Vec3;

const SECONDS: f32 = 3.0;

// Morning mist and distance haze are post-processing, independent of DAT fog.
// Carry the displayed density, but always settle the mist on the current ground.
type Air = (f32, f32, f32, Vec3, f32);
#[derive(Default)]
pub struct GateAir {
    pending: Option<(u16, Air, f32)>,
}
impl GateAir {
    pub fn arrive(&mut self, from: Option<u16>, to: u16, last: Option<Air>) {
        self.pending = last
            .filter(|_| from.is_some_and(|z| super::seamless::ronfaure_gate(z, to)))
            .map(|a| (to, a, 0.0));
    }
    pub fn frame(&mut self, zone: u16, target: Air, dt: f32) -> Air {
        let Some((to, a, elapsed)) = self.pending else { return target };
        if zone != to {
            self.pending = Some((to, target, 0.0));
            return target;
        }
        if elapsed >= super::seamless::MORPH_SECS {
            self.pending = None;
            return target;
        }
        let x = elapsed / super::seamless::MORPH_SECS;
        let k = x * x * (3.0 - 2.0 * x);
        self.pending = Some((to, a, elapsed + dt.clamp(0.0, 0.1)));
        let mix = |old: f32, new: f32| old + (new - old) * k;
        (mix(a.0, target.0), target.1, mix(a.2, target.2), a.3.lerp(target.3, k), mix(a.4, target.4))
    }
}

#[test]
fn crossing_colour_gate_air() {
    let clear = (0., 0., 0., Vec3::ZERO, 0.);
    let fog = (1., -62., 0.5, Vec3::ONE, 1.);
    for (city, field) in [(230, 100), (230, 101), (231, 100)] {
        let mut a = GateAir::default();
        a.arrive(Some(city), field, Some(clear));
        assert_eq!(a.frame(city, clear, 0.1), clear);
        for i in 0..=20 {
            let current = a.frame(field, fog, 0.1);
            assert_eq!(current.1, fog.1);
            if i == 0 { assert_eq!(current.0, 0.); }
            if i == 20 {
                assert!((current.0-0.5).abs()<0.001);
                a.arrive(Some(field), city, Some(current));
                let reverse = a.frame(city, clear, 0.1);
                assert_eq!(reverse.1, clear.1);
                assert_eq!(reverse.2, current.2);
            }
        }
        for _ in 0..41 { a.frame(city, clear, 0.1); }
        assert_eq!(a.frame(city, clear, 0.1), clear);
    }
    let mut a = GateAir::default();
    for from in [Some(101), Some(230), None] {
        a.arrive(from, 231, Some(fog));
        assert_eq!(a.frame(231, clear, 0.1), clear);
    }
}
#[derive(Clone, Copy)]
pub struct Colours([Vec3; 7]);

impl Colours {
    fn read(l: &Lighting) -> Self {
        Self([l.diffuse, l.ambient, l.actor_diffuse, l.actor_ambient, l.area, l.two[1], l.two[3]])
    }

    // Shift local lights by the same amount as the outdoor light, retaining
    // their contrast instead of flattening every interior to one colour.
    pub fn apply(self, l: &mut Lighting) {
        let add = |x: Vec3, i: usize| (x + self.0[i]).max(Vec3::ZERO);
        l.diffuse = add(l.diffuse, 0);
        l.ambient = add(l.ambient, 1);
        l.actor_diffuse = add(l.actor_diffuse, 2);
        l.actor_ambient = add(l.actor_ambient, 3);
        l.area = add(l.area, 4);
        l.two[1] = add(l.two[1], 5);
        l.two[3] = add(l.two[3], 6);
    }
}

#[derive(Default)]
pub struct Fade {
    last: Option<(u16, Colours)>,
    active: Option<(u16, Colours, f32)>,
}
impl Fade {
    pub fn arrive(&mut self, from: Option<u16>, to: u16) {
        // A return during the fade starts at what was actually visible.
        self.active = self.last.take().and_then(|(z, c)| {
            (from == Some(z)
                && matches!(
                    (z, to),
                    (238 | 240, 115) | (115, 238 | 240) | (100, 101) | (101, 100) | (106, 107) | (107, 106)
                        | (230 | 231, 100) | (100, 230 | 231)
                ))
            .then_some((to, c, 0.0))
        });
    }

    fn blend(&mut self, zone: u16, target: Colours, dt: f32) -> Option<Colours> {
        self.last = Some((zone, target));
        let (to, source, time) = self.active?;
        // The outgoing renderer can draw again after ZoneIn. It must not
        // cancel the fade or consume any of the destination's three seconds.
        if zone != to {
            self.active = Some((to, target, 0.0));
            return None;
        }
        if time >= SECONDS {
            self.active = None;
            return None;
        }
        let t = time / SECONDS;
        let remaining = 1.0 - t * t * (3.0 - 2.0 * t);
        let delta = Colours(std::array::from_fn(|i| (source.0[i] - target.0[i]) * remaining));
        self.last = Some((zone, Colours(std::array::from_fn(|i| target.0[i] + delta.0[i]))));
        self.active = Some((to, source, time + dt.max(0.0)));
        Some(delta)
    }

    pub fn frame(&mut self, zone: u16, light: &mut Lighting, dt: f32) -> Option<Colours> {
        let delta = self.blend(zone, Colours::read(light), dt)?;
        delta.apply(light);
        Some(delta)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grey(v: f32) -> Colours {
        Colours([Vec3::splat(v); 7])
    }
    #[test]
    fn crossing_colour_duration() {
        for (a, b) in [(238, 115), (240, 115), (100, 101), (106, 107), (230, 100), (231, 100)] {
            for (z, to) in [(a, b), (b, a)] {
                let mut f = Fade::default();
                f.blend(z, grey(1.), 0.1);
                f.arrive(Some(z), to);
                assert_eq!(f.blend(to, grey(0.), 1.5).unwrap().0[0].x, 1.);
                assert_eq!(f.blend(to, grey(0.), 1.5).unwrap().0[0].x, 0.5);
                assert!(f.blend(to, grey(0.), 0.1).is_none());
            }
        }
    }
    #[test]
    fn crossing_colour_delayed_renderer() {
        let mut f = Fade::default();
        f.blend(100, grey(0.75), 0.1);
        f.arrive(Some(100), 101);
        assert!(f.blend(100, grey(0.6), 0.9).is_none());
        assert_eq!(f.blend(101, grey(0.), 0.1).unwrap().0[0].x, 0.6);
    }
    #[test]
    fn crossing_colour_reverse_and_reset() {
        let mut f = Fade::default();
        f.blend(100, grey(1.), 0.1);
        f.arrive(Some(100), 101);
        f.blend(101, grey(0.), 1.5);
        f.blend(101, grey(0.), 0.1);
        f.arrive(Some(101), 100);
        assert_eq!(f.blend(100, grey(1.), 0.1).unwrap().0[6].x, -0.5);
        f.arrive(None, 101);
        assert!(f.blend(101, grey(1.), 0.1).is_none());
        f.arrive(Some(101), 230);
        assert!(f.blend(230, grey(1.), 0.1).is_none());
    }
}
