//! Art, geometry and presentation for the two networked Meridian Isles.
//! The character and all stateful interactions belong to the ordinary game world.
mod armillary;
mod asterism;
mod atelier;
mod attic;
mod bakehouse;
mod basin;
mod bearing;
mod bindery;
mod bloom;
mod caliper;
mod carillon;
mod casements;
pub(crate) mod charts;
mod clockwork;
mod cloister;
mod collision;
mod court;
mod courtesy;
mod crag;
mod doorstone;
mod enamel;
mod everglass;
mod festivals;
mod filament;
mod fit;
mod footway;
mod garden;
mod gazetteer;
mod ginnel;
mod grotto;
mod gulls;
mod haberdashery;
mod havens;
mod hearth;
mod hills;
mod horizon;
mod houses;
mod illumination;
mod ingleside;
mod interior;
mod islands;
pub(crate) mod keepers;
mod keepsakes;
mod kiln;
mod kindle;
mod late_boat;
mod library;
mod loom;
mod mail;
mod mantles;
mod market;
mod masonry;
mod mesh;
mod observance;
mod observatory;
pub(crate) mod online;
mod orbital;
mod orchard;
mod oriel;
mod ornament;
mod pastimes;
pub(crate) mod pigments;
mod pivot;
mod port;
mod portico;
mod postmaster;
mod quartz;
mod raceway;
mod refuge;
mod regalia;
mod relic;
mod relief;
mod remains;
mod residents;
mod returning;
mod ridge;
mod rigging;
mod scriptorium;
mod selene;
mod shadow;
mod shrine;
mod silk;
mod silversmith;
mod stairs;
mod state;
#[cfg(test)]
mod station;
mod stills;
mod stock;
mod stonecut;
mod study;
mod sundial;
mod taproom;
mod tendons;
#[cfg(test)]
mod tests;
mod textiles;
mod towers;
mod town;
mod vault;
mod veil;
mod vesture;
mod village;
mod welcome;
mod wrights;
use crate::{dat, render};
use anyhow::Result;
use glam::{Mat4, Vec3, vec3};
use mesh::game;
use state::Greeting;
use std::sync::Arc;

fn weather(dusk: f32, dark: f32) -> dat::weather::Lighting {
    use dat::weather::Lighting;
    let blend = |a: Vec3, b: Vec3, c: Vec3| a.lerp(b, dusk).lerp(c, dark);
    let sky = blend(vec3(0.83, 0.91, 0.97), vec3(1., 0.72, 0.57), vec3(0.21, 0.32, 0.52));
    let sun = blend(vec3(0.78, 0.67, 0.51), vec3(0.914, 0.52, 0.313), vec3(0.28, 0.32, 0.49));
    let ambient = blend(vec3(0.48, 0.555, 0.63), vec3(0.433, 0.405, 0.497), vec3(0.242, 0.286, 0.427));
    let dir = -blend(vec3(0.57, -0.78, 0.35), vec3(0.5, -0.25, 0.83), vec3(0.4, -0.48, 0.76)).normalize();
    Lighting {
        dir,
        diffuse: sun,
        ambient,
        actor_dir: dir,
        actor_diffuse: sun,
        actor_ambient: ambient + Vec3::splat(0.26),
        fog: sky,
        fog_start: 8.,
        fog_end: 150.,
        clear: sky,
        sky: Some(([sky; 8], [0.; 8])),
        area: Vec3::ONE,
        draw_dist: 720.,
        two: [dir, sun, Vec3::ZERO, Vec3::ZERO],
        fixed: false,
    }
}
