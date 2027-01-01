//! The route graph and private guide protocol require no server or game data.
use super::*;
use anyhow::Context;
use online::{CITY, HALL, Visitor};
use std::path::Path;

#[test]
fn one_private_answer_cannot_change_the_other_visitor() {
    let mut a = Visitor::default();
    let mut b = Visitor::default();
    let chair = "AV2|1|5|0|301|23.55|-21.9|The Last Letter";
    let cups = "AV2|3|6|0|301|3.80|39.75|Keeper's Rise";
    assert_eq!(a.receive(CITY, chair), Some(((23.55, -21.9), "The Last Letter")));
    assert_eq!(b.receive(CITY, cups), Some(((3.8, 39.75), "Keeper's Rise")));
    assert_eq!((a.port, a.answer, a.light), (1, 1, 5));
    assert_eq!((b.port, b.answer, b.light), (3, 2, 5));
    for wrong in [
        "AV2|1|6|0|300|0|-637|wrong zone",
        "AV2|3|7|0|301|0|0|bad stage",
        "AV2|0|6|1|301|1|1|no port",
        "AV2|2|6|0|301|NaN|2|bad position",
        "AV2|2|6|0|301|2|inf|bad position",
        "AV2|3|6|0|301|0|0|text|extra",
        "AV2|3|6|0|301|0|0|\n",
    ] {
        assert!(a.receive(CITY, wrong).is_none());
    }
    assert!(a.receive(232, cups).is_none());
    assert!(a.receive(HALL, cups).is_none());
    assert_eq!((a.port, a.answer, a.light), (1, 1, 5));
    assert!(a.receive(HALL, "AV2|1|5|0|300|0|-617|Northern ring").is_some());
}

#[test]
fn each_district_is_reachable_and_all_eight_keepers_are_distinct() {
    for (i, (_, at, _)) in town::DISTRICTS.iter().enumerate() {
        let route = town::path_between(0, i);
        assert_eq!(route.first(), Some(&0));
        assert_eq!(route.last(), Some(&i));
        assert_eq!(town::district(*at), i);
    }
    let people = town::points();
    for (i, p) in people.iter().take(8).enumerate() {
        assert!(p.person.is_some() && p.radius > 0.0 && !p.role.is_empty());
        let at = game(p.p);
        let zone = if i == 1 { HALL } else { CITY };
        assert_eq!(keepers::station(zone, p.title, at), Some(i + 1));
        assert_eq!(keepers::station(236, p.title, at), None);
        assert_eq!(keepers::station(zone, "Another resident", at), None);
        assert_eq!(keepers::station(zone, p.title, at + Vec3::X * 20.), None);
    }
}

#[test]
#[ignore = "Uses the caller's installed game data. Set AEVORA_TEST_GAME to the FINAL FANTASY XI folder."]
fn inspect_installed_surfaces() -> Result<()> {
    let root = std::env::var_os("AEVORA_TEST_GAME").context("AEVORA_TEST_GAME is required")?;
    let index = dat::DatIndex::open_stock(Path::new(&root))?;
    everglass::check_source(&index)?;
    for (race, face, body, gear) in [(3, 5, 107, 107), (1, 5, 46, 131), (5, 2, 131, 131)] {
        use dat::character::{Look, load_character};
        let look = Look { race, face, head: 0, body, hands: gear, legs: gear, feet: gear, main: 0, sub: 0, range: 0 };
        let envoy = load_character(&index, &look)?;
        assert!(!envoy.parts.is_empty() && !envoy.textures.is_empty());
        for name in ["sit0", "sit1", "sit2"] {
            assert!(envoy.schedulers.iter().any(|(n, _)| n == name), "missing {name} for {race}");
        }
    }
    let (scene, walk) = islands::make(&index)?;
    collision::verify(&scene, &walk)?;
    for (i, p) in town::points().iter().take(8).enumerate() {
        let body = keepers::load(&index, i + 1)?;
        if i == 1 {
            let gloves = body.parts.iter().find(|p| p.name.starts_with("Watch gloves")).unwrap();
            assert_eq!(body.skeleton.bones.len(), 119);
            assert_eq!(gloves.vertices.len(), 18157);
            assert!(gloves.vertices.iter().flatten().all(|v| matches!(v.bone, 74 | 88 | 99..=118)));
            let pose = dat::character::pose(&body.skeleton, &[]);
            for part in &body.parts {
                assert!(dat::character::skin(part, &pose).iter().all(|(p, n)| p.is_finite() && n.is_finite()));
            }
        }
        let foot = station::seat(&scene, &body, i + 1, p.p, p.person.unwrap().0);
        assert!(foot.distance(p.p) <= 0.08);
        let ahead = walk.step(p.p, Vec3::X * 0.05);
        assert!(walk.camera(ahead, ahead + Vec3::Y * 2., i == 1).is_finite());
        // Rendering can fall back to the base model even when the mesh
        // uses the right texture flags. Exercise the actual portrait lookup.
        let (_, _, race, face, _) = state::cast()[i + 1];
        crate::client::lucent::Plate::prepare(&body, race, face)
            .with_context(|| format!("Missing Keeper material for {}", p.title))?;
        crate::render::check_keeper_material(body);
    }
    Ok(())
}

#[test]
fn raised_boards_do_not_lift_the_market_lane() {
    for p in [vec3(-41., -3.61, -7.3), vec3(-44.5, -3.61, -5.15)] {
        assert!(online::market_platform(p));
        assert!(!online::market_platform(p + Vec3::Y * 0.61));
        assert!(!online::market_platform(p + Vec3::Z * 0.25));
    }
}

#[test]
fn instruments_are_local_and_always_release_the_camera() {
    for (request, pos) in [
        ("AVV|1|Transit", game(study::TRANSIT)),
        ("AVV|1|Atlas", game(study::TABLE)),
        ("AVV|1|Relief", game(gazetteer::stand())),
    ] {
        let mut v = Visitor::default();
        v.inspect(CITY, pos, request);
        v.inspect(HALL, pos + Vec3::X * 8., request);
        v.inspect(HALL, pos, "AVV|1|Unknown");
        assert!(v.view().is_none());
        v.inspect(HALL, pos, request);
        let view = v.view().unwrap();
        assert!((view.target - view.eye).cross(view.up).length() > 0.1);
        v.check_view(HALL, pos, true);
        assert!(v.view().is_some());
        v.check_view(HALL, pos + Vec3::X, true);
        assert!(v.view().is_none());
        v.inspect(HALL, pos, request);
        assert!(v.dismiss() && !v.dismiss());
        v.inspect(HALL, pos, request);
        v.depart();
        assert!(v.view().is_none());
    }
}

#[test]
fn only_the_current_crossing_can_request_a_preload() {
    let mut v = Visitor::default();
    for zone in [232, 236, 240] {
        let p = Vec3::ZERO;
        assert_eq!(v.destination(zone, p, None), None);
        v.inspect(zone, p, "AVV|1|Letter");
        assert_eq!(v.destination(zone, p, None), Some(HALL));
        assert_eq!(v.destination(zone, p + Vec3::Z * 18., Some(HALL)), None);
        v.depart();
    }
    assert_eq!(v.destination(HALL, quartz::CROSSING, None), Some(CITY));
    assert_eq!(v.destination(CITY, islands::QUAY, None), None);
    assert_eq!(v.destination(CITY, vec3(0., 0., -46.9), None), Some(HALL));
}

#[test]
fn keepers_ease_into_a_turn_and_settle_without_restarting() {
    for i in [1, 2] {
        for side in [-1., 1.] {
            let mut b = welcome::Bearing::default();
            let p = state::cast()[i].0;
            let rest = if i == 2 { everglass::CENTRE - p } else { mesh::rad(state::cast()[i].1) };
            let base = rest.x.atan2(rest.z);
            let mut v = Greeting { p: p + mesh::rad(base + side * 1.63) * 3., speaking: true, ..Default::default() };
            let mut last = base;
            let mut gestures = 0;
            let mut raised = false;
            for frame in 0..540 {
                v.time = frame as f32 / 60.;
                let n = b.read(&v, i, p, base, [0.; 3]);
                assert!((n.yaw - last).sin().abs() < 0.030);
                if frame == 0 {
                    assert_eq!(n.focus, 0.);
                }
                if n.greet.is_some() && !raised {
                    gestures += 1;
                }
                raised = n.greet.is_some();
                if i == 2 {
                    for (yaw, lift) in n.feet.pair {
                        assert!(yaw.abs() <= 0.39 && lift <= 0.34);
                    }
                }
                last = n.yaw;
            }
            assert_eq!(gestures, 1);
            assert!((last - base - side * 1.63).cos() > 0.999);
        }
    }
}

#[test]
fn glass_shader_validates() {
    use wgpu::naga::{
        front::wgsl,
        valid::{Capabilities, ValidationFlags, Validator},
    };
    for source in [
        include_str!("veil.wgsl"),
        concat!(include_str!("../render/meridian.wgsl"), "\n", include_str!("sky.wgsl")),
    ] {
    let module = wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module).unwrap();
    }
}
