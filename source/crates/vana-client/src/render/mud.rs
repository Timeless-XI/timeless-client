//! Timeless XI: our custom monsters' own effects (client/timeless/mud.rs and overgrowth.rs decide every bit of them
//! each frame): soft dirt puffs, flung droplets stretched along their flight, the wet patch a wallow leaves on the
//! ground, and motes and glows of light. All drawn here as camera-facing (or, for a patch, ground-flat) quads, shaded
//! procedurally: no textures, nothing borrowed. Blended premultiplied, so the mud covers and the light adds.

use super::{Gpu, Put};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

const WGSL: &str = r#"
struct U {
    view_proj: mat4x4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    // rgb the light on it, a 1 when the target is sRGB
    light: vec4<f32>,
    // rgb the fog colour, a unused
    fog_colour: vec4<f32>,
    // xyz the eye, w unused
    eye: vec4<f32>,
    // x fog start, y fog end
    fog: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

struct In {
    @location(0) pos_size: vec4<f32>,
    @location(1) colour: vec4<f32>,
    // x the kind (0 puff, 1 droplet, 2 ground patch, 3 glow, 4 leaf, 5 sprout, 6 shard), y seed, z age 0..1, w the
    // droplet's stretch (a sprout's or shard's height over its width)
    @location(2) look: vec4<f32>,
    // xyz the droplet's flight (world), w the patch's length along it over its width
    @location(3) dir: vec4<f32>,
};

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) look: vec4<f32>,
    @location(3) world: vec3<f32>,
};

@vertex
fn vs(v: In, @builtin(vertex_index) vi: u32) -> Out {
    var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let c = corners[vi];
    let kind = u32(v.look.x + 0.5);
    let s = v.pos_size.w;
    var q = v.pos_size.xyz;
    var shade = 1.0;
    if (kind == 2u) {
        // Flat on the ground (Y is down): long along its direction, lifted a hair off it.
        var along = vec3<f32>(v.dir.x, 0.0, v.dir.z);
        if (length(along) < 1e-4) { along = vec3<f32>(1.0, 0.0, 0.0); }
        along = normalize(along);
        let across = vec3<f32>(-along.z, 0.0, along.x);
        q = q + along * c.x * s * v.dir.w + across * c.y * s - vec3<f32>(0.0, 0.03, 0.0);
    } else if (kind == 1u || kind == 9u) {
        // Stretched along its flight as the camera sees it.
        let r = u.right.xyz;
        let up = u.up.xyz;
        var f = vec2<f32>(dot(v.dir.xyz, r), dot(v.dir.xyz, up));
        if (length(f) < 1e-4) { f = vec2<f32>(0.0, 1.0); }
        f = normalize(f);
        let a = r * f.x + up * f.y;
        let b = r * -f.y + up * f.x;
        let foreshorten = select(1.0, max(0.22, length(vec2<f32>(dot(v.dir.xyz, r), dot(v.dir.xyz, up)))), kind == 9u);
        q = q + a * c.y * s * v.look.w * foreshorten + b * c.x * s;
    } else if (kind == 4u || kind == 7u) {
        // A leaf: turned by dir.x, its width by dir.y (flipping over as it flutters); dir.z 1 lying on the ground.
        // Wings (kind 7) the same: their spread by dir.y, beating.
        let ca = cos(v.dir.x);
        let sa = sin(v.dir.x);
        let l = vec2<f32>(c.x * v.dir.y, c.y);
        let r2 = vec2<f32>(l.x * ca - l.y * sa, l.x * sa + l.y * ca) * s;
        if (v.dir.z > 0.5) {
            q = q + vec3<f32>(r2.x, -0.025, r2.y);
        } else {
            q = q + u.right.xyz * r2.x + u.up.xyz * r2.y;
        }
    } else if (kind == 6u) {
        // A shard stuck in the ground: stands up from it, leaning by dir.x, turned to the camera about the vertical.
        var r = vec3<f32>(u.right.x, 0.0, u.right.z);
        if (length(r) < 1e-4) { r = vec3<f32>(1.0, 0.0, 0.0); }
        r = normalize(r);
        let h = (c.y * 0.5 + 0.5) * s * v.look.w;
        q = q + r * (c.x * s + v.dir.x * h) - vec3<f32>(0.0, h, 0.0);
    } else if (kind == 8u) {
        // A wing in 3D (owner 2026-12-16: the butterflies "look so flat"): hinged on the body along dir.xz, raised by
        // dir.y (radians: 0 spread flat, about 1.4 closed up over the back, below 0 the downstroke), on the side
        // look.w (+1 / -1). Lit by how it faces the sky, the underside a little darker, light through it when the
        // eye looks up at it against the sky.
        var a = vec3<f32>(v.dir.x, 0.0, v.dir.z);
        if (length(a) < 1e-4) { a = vec3<f32>(1.0, 0.0, 0.0); }
        a = normalize(a);
        let side = vec3<f32>(-a.z, 0.0, a.x) * v.look.w;
        let th = v.dir.y;
        let span = side * cos(th) - vec3<f32>(0.0, 1.0, 0.0) * sin(th);
        q = q + a * c.x * s + span * (c.y * 0.5 + 0.5) * s * 1.1;
        let n = normalize(cross(a, span));
        let sky = abs(n.y);
        let view = normalize(q - u.eye.xyz);
        let under = select(1.0, 0.82, dot(n, view) * v.look.w > 0.0);
        shade = (0.72 + 0.34 * sky) * under + 0.18 * max(-view.y, 0.0) * (1.0 - sky);
    } else if (kind == 5u) {
        // A sprout: stands up from the ground (Y is down), turned to the camera about the vertical only.
        var r = vec3<f32>(u.right.x, 0.0, u.right.z);
        if (length(r) < 1e-4) { r = vec3<f32>(1.0, 0.0, 0.0); }
        r = normalize(r);
        q = q + r * c.x * s - vec3<f32>(0.0, (c.y * 0.5 + 0.5) * s * v.look.w, 0.0);
    } else {
        q = q + (u.right.xyz * c.x + u.up.xyz * c.y) * s;
    }
    var o: Out;
    o.clip = u.view_proj * vec4<f32>(q, 1.0);
    o.uv = c;
    o.colour = vec4<f32>(v.colour.rgb * shade, v.colour.a);
    o.look = v.look;
    o.world = q;
    return o;
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    let kind = u32(i.look.x + 0.5);
    let seed = i.look.y;
    var a = 0.0;
    var rgb = i.colour.rgb;
    if (kind == 2u) {
        // A wet patch: a blob with a ragged edge, darkest and glossiest in the middle, splotches round the rim.
        let ang = atan2(i.uv.y, i.uv.x);
        let rim = 0.78 + 0.12 * sin(ang * 3.0 + seed * 6.28) + 0.07 * sin(ang * 7.0 + seed * 17.0)
            + 0.08 * (noise(i.uv * 4.0 + seed * 9.0) - 0.5);
        let d = length(i.uv);
        let inner = 1.0 - smoothstep(rim - 0.14, rim, d);
        let blots = smoothstep(0.62, 0.8, noise(i.uv * 7.0 + seed * 31.0)) * (1.0 - smoothstep(0.85, 1.0, d));
        a = max(inner, blots * 0.8) * i.colour.a;
        let core = 1.0 - smoothstep(0.0, rim * 0.8, d);
        // Not one smooth brown (owner 2026-12-16: "it looks plain almost like chocolate"): churned mud, lumpy, with
        // smears dragged along the roll, paler drying ridges toward the rim, grit and small stones, bits of torn
        // grass and straw, and in the hollows standing water, dark and catching the sky.
        let p = i.uv;
        let lump = noise(p * 6.0 + seed * 3.0) * 0.6 + noise(p * 15.0 + seed * 7.0) * 0.4;
        let smear = noise(vec2<f32>(p.x * 2.5, p.y * 14.0) + seed * 11.0);
        let ridge = smoothstep(0.55, 0.95, d / rim) * smoothstep(0.45, 0.75, lump);
        var mud = rgb * (0.74 + 0.4 * lump) * (0.9 + 0.2 * smear);
        mud = mix(mud, rgb * vec3<f32>(1.75, 1.7, 1.6), ridge * 0.55);
        // Grit: pale and dark specks; a few small stones with a light top and a dark foot
        let gq = floor(p * 46.0 + seed * 13.0);
        let gh = hash(gq);
        let gf = fract(p * 46.0 + seed * 13.0) - 0.5;
        let speck = 1.0 - smoothstep(0.12, 0.28, length(gf));
        mud = mix(mud, select(rgb * 0.45, rgb * 2.2, gh > 0.5), speck * step(0.9, hash(gq + 3.1)) * 0.7);
        let sq = floor(p * 9.0 + seed * 5.0);
        let sf = fract(p * 9.0 + seed * 5.0) - vec2<f32>(0.5, 0.5) - (vec2<f32>(hash(sq + 1.7), hash(sq + 4.3)) - 0.5) * 0.4;
        let stone = (1.0 - smoothstep(0.13, 0.17, length(sf * vec2<f32>(1.0, 1.3)))) * step(0.9, hash(sq + 8.8));
        mud = mix(mud, vec3<f32>(0.42, 0.4, 0.36) * (0.8 + 0.5 * smoothstep(0.1, -0.1, sf.y)), stone);
        // Torn grass and straw pressed into it: short thin flecks, green and pale gold
        let fq = floor(vec2<f32>(p.x * 7.0, p.y * 22.0) + seed * 9.0);
        let ff = fract(vec2<f32>(p.x * 7.0, p.y * 22.0) + seed * 9.0);
        let fleck = step(0.93, hash(fq + 2.2)) * (1.0 - smoothstep(0.08, 0.2, abs(ff.y - 0.5))) * step(0.15, ff.x) * step(ff.x, 0.85);
        mud = mix(mud, select(vec3<f32>(0.3, 0.36, 0.14), vec3<f32>(0.5, 0.44, 0.24), hash(fq + 6.0) > 0.5), fleck * 0.85 * (1.0 - core * 0.6));
        // Standing water in the hollows: darker, a cool sky sheen across it, a bright glint here and there
        let pool = smoothstep(0.42, 0.3, lump) * (0.4 + 0.6 * core);
        mud = mix(mud, rgb * vec3<f32>(0.55, 0.58, 0.62), pool * 0.7);
        let sky = vec3<f32>(0.1, 0.11, 0.12) * pool * (0.5 + 0.5 * noise(p * 4.0 + seed * 2.0));
        let glint = vec3<f32>(0.22, 0.22, 0.2) * pool * smoothstep(0.82, 0.92, noise(p * 9.0 + seed * 17.0));
        rgb = mud + sky + glint;
    } else if (kind == 1u) {
        // A droplet or clod: a hard-edged, slightly lumpy oval with a small highlight.
        let d = length(i.uv * vec2<f32>(1.0, 1.0 + 0.15 * sin(seed * 40.0)));
        a = (1.0 - smoothstep(0.7, 0.95, d)) * i.colour.a;
        let hl = 1.0 - smoothstep(0.0, 0.3, length(i.uv - vec2<f32>(-0.3, 0.35)));
        let lumpy = 0.8 + 0.35 * noise(i.uv * 5.0 + seed * 23.0);
        rgb = rgb * lumpy + vec3<f32>(0.07, 0.07, 0.065) * hl;
    } else if (kind == 4u) {
        // A leaf: pointed at both ends, a darker midrib, a lighter edge toward the tip.
        let y = i.uv.y;
        let half = 0.55 * pow(max(1.0 - y * y, 0.0), 0.8) * (1.0 + 0.15 * y);
        let edge = 1.0 - smoothstep(half - 0.08, half, abs(i.uv.x));
        a = edge * step(-0.98, y) * i.colour.a;
        let rib = 1.0 - smoothstep(0.0, 0.07, abs(i.uv.x));
        rgb = rgb * (0.9 + 0.25 * (y * 0.5 + 0.5)) * (1.0 - 0.35 * rib) * (0.88 + 0.24 * hash(vec2<f32>(seed, 1.0)));
    } else if (kind == 7u) {
        if (i.look.w < 1.5) {
            // A butterfly seen from above or below: four rounded wings (the fore larger) on a slim dark body, their
            // colour deepest at the root with a darker rim and a pale spot, as a painter would draw one small.
            let x = abs(i.uv.x);
            let y = i.uv.y;
            let fore = length(vec2<f32>(x - 0.48, y - 0.22) * vec2<f32>(1.0, 1.15)) / 0.5;
            let hind = length(vec2<f32>(x - 0.36, y + 0.34)) / 0.36;
            let wing = min(fore, hind);
            let body = abs(i.uv.x) < 0.07 && abs(y) < 0.62;
            if (body) {
                a = i.colour.a;
                rgb = vec3<f32>(0.22, 0.19, 0.15);
            } else if (wing < 1.0) {
                // Soft edges and a little light through them, a gentle rim, no hard spots
                a = (1.0 - smoothstep(0.75, 1.0, wing)) * i.colour.a * 0.92;
                let rim = smoothstep(0.7, 0.95, wing);
                rgb = rgb * (0.9 + 0.12 * (1.0 - wing)) * (1.0 - 0.25 * rim);
            }
        } else {
            // A bird far off: a dark gull-wing V (the spread by the beat), a small body.
            let x = i.uv.x;
            let w = abs(x);
            let line = 0.32 * w - 0.38 * w * w - 0.05;
            let thick = 0.16 * (1.0 - w) + 0.03;
            let body = length(vec2<f32>(x * 2.2, i.uv.y + 0.02)) < 0.22;
            if (body || (abs(i.uv.y - line) < thick && w < 0.98)) {
                a = i.colour.a;
            }
        }
    } else if (kind == 9u) {
        let x = abs(i.uv.x);
        let y = i.uv.y;
        let dragon = i.look.w > 5.0;
        let abdomen = select(0.34, 0.29, dragon) * smoothstep(-1.0, -0.68, y);
        let thorax = 0.64 * (1.0 - smoothstep(0.03, 0.29, abs(y - 0.25)));
        let head = length(vec2<f32>((x - 0.26) * 1.38, (y - 0.49) * 3.8));
        let width = max(abdomen, thorax);
        let body = (1.0 - smoothstep(width * 0.63, width + 0.08, x)) * (1.0 - smoothstep(0.39, 0.55, y));
        let eye = 1.0 - smoothstep(0.40, 0.62, head);
        let feeler = (1.0 - smoothstep(0.025, 0.081, abs(x - (y - 0.37) * 1.45)))
            * smoothstep(0.52, 0.63, y) * (1.0 - smoothstep(0.93, 1.0, y));
        a = max(max(body, eye), select(feeler, 0.0, dragon)) * i.colour.a;
        let bands = 1.0 - 0.38 * smoothstep(0.72, 0.99, cos(y * 46.0));
        rgb *= (1.08 - 0.52 * x) * mix(bands, 1.0, smoothstep(0.0, 0.22, y));
        rgb = mix(rgb, rgb * 0.40 + vec3<f32>(0.13) * (1.0 - smoothstep(0.0, 0.25, head)), eye);
    } else if (kind == 8u) {
        // One wing seen in 3D: uv.x along the body (+1 the head), uv.y out from the body (-1 the root .. 1 the tip).
        let along = i.uv.x;
        let o = i.uv.y * 0.5 + 0.5;
        if (i.look.z < 0.5) {
            // Scalloped hindwing, dark edging, pale marginal spots and a warm root.
            let angle = atan2(o + 0.03, along);
            let fore = length(vec2<f32>((along - 0.03 - 0.45 * o) / 0.52, (o - 0.49) / 0.51));
            let hind = length(vec2<f32>((along + 0.25 + 0.30 * o) / 0.39, (o - 0.4) / 0.40));
            let w = min(fore, hind + 0.035 * sin(angle * 31.0));
            let vein = smoothstep(0.935, 1.0, cos(angle * 17.0 + 0.7 * o));
            let rim = smoothstep(0.69, 0.91, w);
            let spots = (1.0 - smoothstep(0.025, 0.085, abs(w - 0.84))) * smoothstep(0.48, 0.93, sin(angle * 24.0));
            rgb *= mix(vec3<f32>(0.61, 0.46, 0.35), vec3<f32>(1.07), smoothstep(0.0, 0.48, o));
            rgb *= 1.0 - 0.23 * vein;
            rgb = mix(rgb, vec3<f32>(0.19, 0.15, 0.14), rim * 0.88);
            rgb = mix(rgb, vec3<f32>(0.96, 0.89, 0.66), spots * 0.92);
            a = (1.0 - smoothstep(0.91, 1.0, w)) * i.colour.a;
        } else if (i.look.z > 1.5) {
            // Dragonfly wings have separate hinges and a dark patch near the tip.
            let rear = i.look.z > 2.5;
            let axis = select(0.08 + 0.20 * o, -0.06 - 0.32 * o, rear);
            let width = select(0.109, 0.148, rear) * sqrt(max(0.0, 1.0 - pow(abs(o * 2.0 - 1.0), 2.0)));
            let side = (along - axis) / max(0.008, width);
            let rim = smoothstep(0.57, 0.95, abs(side));
            let crossbar = smoothstep(0.88, 1.0, cos(68.0 * o + side * 1.7));
            let mark = smoothstep(0.77, 0.81, o) * (1.0 - smoothstep(0.86, 0.90, o)) * smoothstep(0.1, 0.45, side);
            rgb = mix(rgb, vec3<f32>(0.14, 0.24, 0.22), rim * 0.64 + crossbar * 0.18);
            rgb = mix(rgb, vec3<f32>(0.44, 0.26, 0.12), mark);
            a = i.colour.a * (0.38 + 0.30 * rim + 0.14 * crossbar + 0.18 * mark) * (1.0 - smoothstep(0.88, 1.18, abs(side)));
        } else {
            // A small bird's: pointed, the chord narrowing out to the tip, brown, paler near the body
            let chord = 0.42 * (1.0 - o) + 0.06;
            if (abs(along - 0.12 * o) < chord) {
                a = i.colour.a;
                rgb = rgb * mix(1.15, 0.85, o);
            }
        }
    } else if (kind == 6u) {
        // A splinter of bark: narrowing to a point at the top, ragged along one side, darker at its edges.
        let v = i.uv.y * 0.5 + 0.5;
        let half = 0.9 * (1.0 - v) * (0.85 + 0.15 * sin(v * 23.0 + seed * 40.0));
        let x = i.uv.x + 0.25 * v;
        a = (1.0 - smoothstep(half - 0.12, half, abs(x))) * i.colour.a;
        // Bark on one face, raw pale wood along the torn side, fibres running its length (owner 2026-12-16: the
        // splinters looked flat and patchy)
        let across = x / max(half, 0.05);
        let fibre = 0.85 + 0.15 * noise(vec2<f32>(across * 6.0 + seed * 13.0, v * 1.5));
        let raw = smoothstep(0.2, 0.75, across) * (0.7 + 0.3 * hash(vec2<f32>(seed, 5.0)));
        let wood = vec3<f32>(0.62, 0.48, 0.32) * (0.6 + 0.6 * max(max(rgb.r, rgb.g), rgb.b));
        rgb = mix(rgb * (0.8 + 0.25 * (1.0 - abs(across))), wood, raw * 0.75) * fibre * (0.9 + 0.2 * hash(vec2<f32>(seed, 3.0)));
    } else if (kind == 5u) {
        // A tuft: four blades tapering from the ground, leaning out, some with a small flower at the top.
        let v = i.uv.y * 0.5 + 0.5;
        var cover = 0.0;
        var tone = 0.0;
        for (var k = 0; k < 4; k = k + 1) {
            let h = hash(vec2<f32>(seed * 7.0, f32(k)));
            let tall = 0.55 + 0.45 * hash(vec2<f32>(seed * 3.0, f32(k) + 9.0));
            let lean = (h - 0.5) * 1.2;
            let x0 = (hash(vec2<f32>(seed, f32(k) + 4.0)) - 0.5) * 0.9;
            let xb = x0 + lean * v * v;
            let w = 0.13 * (1.0 - v / tall);
            if (v < tall && abs(i.uv.x - xb) < w) {
                cover = 1.0;
                tone = max(tone, v / tall);
            }
        }
        rgb = rgb * (0.55 + 0.6 * tone);
        let fl = hash(vec2<f32>(seed, 77.0));
        if (fl > 0.55 && i.look.z > 0.6) {
            let fx = (hash(vec2<f32>(seed, 4.0)) - 0.5) * 0.9 + (hash(vec2<f32>(seed * 7.0, 0.0)) - 0.5) * 1.2;
            let d = length(vec2<f32>((i.uv.x - fx) * 1.3, (v - 0.97) * 4.0));
            let open = smoothstep(0.6, 1.0, i.look.z);
            if (d < 0.22 * open) {
                cover = 1.0;
                let pick = hash(vec2<f32>(seed, 91.0));
                rgb = select(select(vec3<f32>(0.95, 0.85, 0.3), vec3<f32>(0.75, 0.6, 0.95), pick > 0.66), vec3<f32>(0.97, 0.97, 0.92), pick < 0.33);
            }
        }
        a = cover * i.colour.a;
    } else if (kind == 3u) {
        // Light: a bright core in a soft glow, added to what is behind (its colour's a is how bright).
        let d2 = dot(i.uv, i.uv);
        let g = exp(-d2 * 9.0) + 0.35 * exp(-d2 * 2.6);
        let edge = 1.0 - smoothstep(0.8, 1.0, sqrt(d2));
        let dist = length(i.world - u.eye.xyz);
        let f = clamp((u.fog.y - dist) / max(u.fog.y - u.fog.x, 0.01), 0.0, 1.0);
        var light = i.colour.rgb * i.colour.a * g * edge * f;
        if (u.light.a > 0.5) {
            light = pow(max(light, vec3<f32>(0.0)), vec3<f32>(2.2));
        }
        if (max(max(light.r, light.g), light.b) < 0.002) { discard; }
        return vec4<f32>(light, 0.0);
    } else {
        // A soft, uneven cloud of dry dirt that thins as it spreads.
        let s = seed * 6.28;
        let off = vec2<f32>(cos(s), sin(s)) * 0.25 * i.look.z;
        let d1 = length(i.uv - off);
        let d2 = length(i.uv + off * 0.8) * 1.15;
        let n = 0.75 + 0.25 * noise(i.uv * 3.0 + seed * 13.0);
        a = i.colour.a * n * max(exp(-d1 * d1 * 3.2), exp(-d2 * d2 * 3.8) * 0.8);
    }
    if (a < 0.004) { discard; }
    rgb = rgb * u.light.rgb;
    let dist = length(i.world - u.eye.xyz);
    let f = clamp((u.fog.y - dist) / max(u.fog.y - u.fog.x, 0.01), 0.0, 1.0);
    rgb = mix(u.fog_colour.rgb, rgb, f);
    if (u.light.a > 0.5) {
        rgb = pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(2.2));
    }
    return vec4<f32>(rgb * a, a);
}
"#;

/// What a bit of mud is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Puff,
    Drop,
    Patch,
    /// A mote or glow of light (its colour's alpha is how bright, added).
    Glow,
    /// A leaf: `dir.x` its turn, `dir.y` its width as it flips (-1..1), `dir.z` 1 lying flat on the ground.
    Leaf,
    /// A splinter stuck upright in the ground at `pos`: `stretch` its height over its width, `dir.x` its lean.
    Shard,
    /// A tuft of grass standing up from the ground (`pos`), `stretch` its height over its width, `age` 0..1 how
    /// open its flowers are.
    Sprout,
    /// Wings beating (client/timeless/wildlife.rs): turned by `dir.x`, spread by `dir.y` (0 closed .. 1 open);
    /// `stretch` 1 a butterfly, 2 a bird far off.
    Wing,
    /// One wing in 3D (client/timeless/wildlife.rs): hinged on the body at `pos` along `dir`'s x / z, raised by
    /// `dir.y` (radians), on the side `stretch` (+1 / -1); `age` 0 a butterfly's, 1 a small bird's.
    Wing3,
    /// Insect body, facing along its flight. Long abdomens distinguish dragonflies.
    Insect,
}

/// One bit of mud to draw this frame.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub kind: Kind,
    pub pos: Vec3,
    /// Half its width (yalms).
    pub size: f32,
    /// Its colour before the light (0..1) and how solid it is.
    pub colour: [f32; 4],
    pub seed: f32,
    /// 0..1 through its life (the puffs' clouds part as they age).
    pub age: f32,
    /// A droplet's flight, or the way a patch is long.
    pub dir: Vec3,
    /// A droplet's length over its width; a patch's.
    pub stretch: f32,
}

/// The light, fog and eye the mud is seen in.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub light: Vec3,
    pub fog_colour: Vec3,
    pub fog: [f32; 2],
    pub eye: Vec3,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    right: [f32; 4],
    up: [f32; 4],
    light: [f32; 4],
    fog_colour: [f32; 4],
    eye: [f32; 4],
    fog: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    pos_size: [f32; 4],
    colour: [f32; 4],
    look: [f32; 4],
    dir: [f32; 4],
}

/// Bits drawn at most at once.
pub const MAX: usize = 1024;

pub struct Mud {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    instances: wgpu::Buffer,
    group: wgpu::BindGroup,
    format: wgpu::TextureFormat,
}

impl Mud {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module =
            device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("mud"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mud"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mud"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mud"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(blend), write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: super::DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mud"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mud bits"),
            size: (std::mem::size_of::<Instance>() * MAX) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mud"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });
        Self { pipeline, uniforms, instances, group, format }
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// The bits into the scene, behind walls by its depth: the patches first (on the ground), then the rest.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        (view, view_proj): (Mat4, Mat4),
        seen: &Seen,
        bits: &[Bit],
    ) {
        let n = bits.len().min(MAX);
        if n == 0 {
            return;
        }
        let row = |k: usize| Vec3::new(view.x_axis[k], view.y_axis[k], view.z_axis[k]);
        let (right, up) = (row(0), row(1));
        let u = Uniforms {
            view_proj: view_proj.to_cols_array_2d(),
            right: [right.x, right.y, right.z, 0.0],
            up: [up.x, up.y, up.z, 0.0],
            light: [seen.light.x, seen.light.y, seen.light.z, self.format.is_srgb() as u32 as f32],
            fog_colour: [seen.fog_colour.x, seen.fog_colour.y, seen.fog_colour.z, 0.0],
            eye: [seen.eye.x, seen.eye.y, seen.eye.z, 0.0],
            fog: [seen.fog[0], seen.fog[1], 0.0, 0.0],
        };
        gpu.queue.put(&self.uniforms, 0, bytemuck::bytes_of(&u));
        let inst = instances(&bits[..n]);
        gpu.queue.put(&self.instances, 0, bytemuck::cast_slice(&inst));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mud"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(..));
        pass.draw(0..6, 0..n as u32);
    }
}

/// The bits as the shader takes them, patches first so the droplets and puffs draw over them.
fn instances(bits: &[Bit]) -> Vec<Instance> {
    let order = |b: &&Bit| match b.kind {
        Kind::Patch => 0,
        Kind::Drop => 1,
        Kind::Sprout => 1,
        Kind::Shard => 1,
        Kind::Leaf => 2,
        Kind::Wing => 2,
        Kind::Wing3 | Kind::Insect => 2,
        Kind::Puff => 3,
        Kind::Glow => 4,
    };
    let mut sorted: Vec<&Bit> = bits.iter().collect();
    sorted.sort_by_key(order);
    sorted
        .into_iter()
        .map(|b| {
            let kind = match b.kind {
                Kind::Puff => 0.0,
                Kind::Drop => 1.0,
                Kind::Patch => 2.0,
                Kind::Glow => 3.0,
                Kind::Leaf => 4.0,
                Kind::Sprout => 5.0,
                Kind::Shard => 6.0,
                Kind::Wing => 7.0,
                Kind::Wing3 => 8.0,
                Kind::Insect => 9.0,
            };
            Instance {
                pos_size: [b.pos.x, b.pos.y, b.pos.z, b.size],
                colour: b.colour,
                look: [kind, b.seed, b.age, b.stretch],
                dir: [b.dir.x, b.dir.y, b.dir.z, b.stretch],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// The mud shader parses and validates (no GPU needed); the buffers are as the shader reads them.
    #[test]
    fn mud_shader_is_valid() {
        let m = wgpu::naga::front::wgsl::parse_str(super::WGSL).expect("parse");
        wgpu::naga::valid::Validator::new(Default::default(), wgpu::naga::valid::Capabilities::all()).validate(&m).expect("valid");
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 64 + 6 * 16);
        assert_eq!(std::mem::size_of::<super::Instance>(), 64);
    }

    /// Patches go down first.
    #[test]
    fn patches_first() {
        use super::{Bit, Kind};
        let b = |kind| Bit { kind, pos: glam::Vec3::ZERO, size: 1.0, colour: [0.0; 4], seed: 0.0, age: 0.0, dir: glam::Vec3::X, stretch: 1.0 };
        let i = super::instances(&[b(Kind::Glow), b(Kind::Puff), b(Kind::Drop), b(Kind::Patch)]);
        assert_eq!(i.iter().map(|x| x.look[0]).collect::<Vec<_>>(), vec![2.0, 1.0, 0.0, 3.0]);
    }
}
