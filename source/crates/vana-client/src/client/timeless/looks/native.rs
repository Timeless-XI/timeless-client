use super::{RaceFace, Settings};
pub(super) struct Patch {
    retail: [Option<[u8;3]>;2],
    index: usize,
    layer: usize,
    base: [u8; 3],
    strength: f32,
    detail: [u8; 3],
    shade: f32,
    coverage: f32,
}
fn ramp(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
// Distances in half-resolution atlas coordinates. Keep the source's light
// rim, diamond openings and studs separate from the recolorable pigment.
fn stroke(x: f32, y: f32, path: &[(f32, f32)]) -> f32 {
    path.windows(2)
        .map(|pair| {
            let (a, b) = pair[0];
            let (dx, dy) = (pair[1].0 - a, pair[1].1 - b);
            let t = (((x - a) * dx + (y - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            (x - a - t * dx).hypot(y - b - t * dy)
        })
        .fold(f32::INFINITY, f32::min)
}
fn pigment(x: f32, y: f32, layer: usize) -> f32 {
    if layer == 1 {
        let x = if x > 490. { x - 512. } else { x };
        let d = stroke(
            x,
            y,
            &[
                (-13., 172.),
                (4., 155.),
                (20., 172.),
                (4., 190.),
                (20., 207.),
                (4., 225.),
                (-13., 207.),
                (4., 190.),
                (-13., 172.),
            ],
        );
        let stud = (x - 25.).hypot((y - 172.).abs().min((y - 207.).abs()));
        ramp((8. - d) / 4.) * ramp((stud - 2.) / 2.)
    } else {
        let d = stroke(
            x,
            y,
            &[
                (54., 290.),
                (86., 290.),
                (98., 301.),
                (114., 286.),
                (123., 286.),
                (138., 271.),
                (154., 289.),
                (138., 305.),
                (121., 289.),
            ],
        );
        let width = 6. - 3.8 * ramp((y - 294.) / 11.) * ramp((x - 114.) / 12.);
        ramp((width + 2. - d) / 4.) * ramp((x - 50.) / 3.)
    }
}
// Scalp and cheek islands in the local HD atlas. Keep the original as the
// default, including the exact texture of the original ink and all alpha.
// Recover the missing spiral in the upper forehead in HD variant A,
// and the blue/umber distinction between the two settings. Use a soft
// isocontour of the original pigment as a stencil on the clean HD skin.
fn spiral(src:&[u8], x:f32, y:f32) -> f32 {
    let u=(x*0.25-0.5).max(0.);
    let v=(y*0.25-0.5).max(0.);
    let i=u as usize;
    let j=v as usize;
    let pen=|a:usize,b:usize| {
        let q=(b*128+a)*4;
        (172.-src[q] as f32)*0.0095
    };
    let scan=|row|pen(i,row)*(1.-u.fract())+pen(i+1,row)*u.fract();
    let sample=scan(j)+(scan(j+1)-scan(j))*v.fract();
    ramp((sample-0.17)/0.66)
}
pub(super) fn prepare(f: &RaceFace, w: u32, h: u32, tex: &[u8]) -> Vec<Patch> {
    let mut patches = Vec::new();
    if f.race != 1 || !matches!(f.style, 5 | 6) || w != 1024 || h != 1024 {
        return patches;
    }
    let original=[f.face&!1,f.face|1].map(|id|crate::dat::character::face_guide(1,id).filter(|a|a.len()==128*128*4));
    // Read a small neighborhood on the clean side of the paint boundary.
    let sample = |x: f32, y: f32| -> [f32; 3] {
        let mut rgb = [0.; 3];
        for d in -4..=4 {
            let a = ((x * 2.) as i32 + d).clamp(0, 1023) as usize;
            let offset = (a + (y * 2.) as usize * 1024) * 4;
            for c in 0..3 {
                rgb[c] += tex[offset + c] as f32 / 9.;
            }
        }
        rgb
    };
    // Clean control points on Hume M 5, away from ink and its compressed
    // outline. The brow, temple and rear have different warmth and falloff.
    let crown = sample(201., 96.);
    let front = sample(25., 206.);
    let side = sample(152., 164.);
    let rear = sample(446., 180.);
    let mix = |a: [f32;3], b: [f32;3], t: f32| -> [f32;3] {
        std::array::from_fn(|k| a[k]+(b[k]-a[k])*t)
    };
    for iy in 0..700usize {
        for ix in 0..1024usize {
            let i = iy * 1024 + ix;
            let x = ix as f32 * 0.5;
            let y = iy as f32 * 0.5;
            let src = &tex[i * 4..i * 4 + 4];
            if src[3] < 77 {
                continue;
            }
            let (r, g, b) = (src[0] as f32, src[1] as f32, src[2] as f32);
            let (layer, skin, mask, ink) = if f.style == 5 {
                if y > 251. || x > 491. || x > 428. + 0.41 * y {
                    continue;
                }
                // Feather perpendicular to the clean skin band. The former
                // two straight cuts met in a visible step above the temple.
                let forehead = ramp((x-96.)/74.);
                let back = ramp((x-320.)/160.);
                let margin = (231.-0.87*x)*(1.-forehead) + 85.*forehead + 83.*back;
                let temple=ramp((x-66.)/117.)*(1.-ramp((x-297.)/76.));
                let margin=margin+38.*temple;
                // Carry the gradient through the low-contrast colour bands
                // over the temple. Stop above the painted brow and socket.
                let stop = 251. - 62.*ramp(x/77.) + 24.*ramp((x-128.)/98.)+31.*temple;
                let width = (23. + 103.*ramp((x-13.)/139.) - 72.*back).min(stop-margin);
                let fade = (1.-ramp((y-margin)/width)) * ramp((491.-x)/6.);
                if fade <= 0. {continue;}
                let m = ramp((78. - (r - b)) / 60.);
                let base = mix(mix(front,side,ramp((x-73.)/121.)),rear,ramp((x-225.)/206.));
                let falloff = ramp((y-79.)/(98. + 17.*back));
                let light = 1.7*(1.-ramp(y/112.)) + 0.9*(0.066*x+0.12*y).sin()
                    + 0.7*(0.17*x-0.053*y).cos();
                // Dither at the same scale as the untreated cheek to avoid
                // a smooth oval where the exposed scalp meets the temple.
                let seed=(i as u32).wrapping_mul(0x947a35f3);
                let grain=((seed^(seed>>13)).wrapping_mul(0x436941ad)>>24) as f32/255.;
                let skin = mix(crown,base,falloff).map(|v| v+light+2.75*(grain-0.5));
                (0, skin, fade, m)
            } else if x<99. && (104.0..145.0).contains(&y) {
                // The upper diamonds on M6 sit on a separate island ABOVE
                // the leather band. The atlas has a blurred patch of colour
                // here. Give it the same mode as the lower forehead diamonds.
                let length=ramp((x-46.)/58.);
                let edge=113. + 18.*length + 1.8*(0.22*x).sin()
                    + 1.1*(1.6*x+0.11*y).sin()+1.6*(2.56*x-0.16*y).sin();
                let span = ramp((99.-x)/43.);
                let inset=ramp((y-edge+6.)/14.)*span;
                let aperture=inset.max(ramp((y-113.)/6.)*ramp((54.-x)/9.))*ramp((144.-y)/5.);
                if aperture<=0. { continue; }
                let distance = y-120.5-0.96*(x-31.5).abs();
                let rim = ramp((distance+4.2)/4.8);
                let dye = ramp((distance-0.6)/4.2);
                let contact = 1.-0.26*ramp((y-132.)/12.)-0.14*(1.-ramp((y-edge)/6.));
                let skin = [172.,117.,85.].map(|v|v*contact*(1.-0.10*length)
                    +1.25*(0.35*x+0.07*y).cos()+1.4*(0.18*y-0.14*x).sin());
                let jitter = (((i as u32).wrapping_mul(2654435761)>>24) as f32/255.-0.5)*3.;
                let true_skin:[f32;3]=std::array::from_fn(|j|skin[j]+jitter);
                let chip=|pigment:[f32;3]| {
                    std::array::from_fn(|j| {
                        let ochre=true_skin[j]+rim*([223.,183.,144.][j]*contact-true_skin[j]);
                        (ochre + dye*(pigment[j]*contact-ochre)).round() as u8
                    })
                };
                let red=chip([132.,50.,40.]);
                let blue=chip([45.,54.,67.]);
                let base=true_skin.map(|v|v.round() as u8);
                patches.push(Patch{index:i,layer:1,retail:[Some(red),Some(blue)],
                    base,detail:red,shade:contact,strength:dye,coverage:aperture});
                continue;
            } else if x >= 33. && x < 181. && y >= 248. && y < 335. {
                // Follow the stripe and its pale border, dipping below the eye socket.
                let outer = ramp((x - 88.) / 41.);
                let upper = 270. - 17. * outer;
                let lower = 310. + 17. * ramp((x - 65.) / 65.);
                let m = ramp((x - 33.) / 11.)
                    * ramp((179. - x) / 12.)
                    * ramp((y - upper) / 8.)
                    * ramp((lower - y) / 9.);
                let u = sample(x, upper);
                let v = sample(x, lower);
                let t = ((y - upper) / (lower - upper)).clamp(0., 1.);
                let upper_weight = (1. - t) * (1. - 0.71 * ramp(t / 0.36));
                let cheek =
                    std::array::from_fn(|c| u[c] * upper_weight + v[c] * (1. - upper_weight));
                (2, cheek, m, 0.)
            } else if (x < 36. || x > 494.) && y >= 158. && y < 250. {
                let dx = x.min(512. - x);
                let m = ramp((36. - dx) / 5.) * ramp((y - 156.) / 5.) * ramp((250. - y) / 10.);
                let light = 0.78 + 0.21 * ramp((y - 158.) / 12.)
                    - 0.27 * ramp((y - 191.) / 44.)
                    - 0.1 * ramp((dx - 10.) / 21.) * ramp((y - 199.) / 32.);
                (
                    1,
                    {
                        let flank = sample(35., y.clamp(161., 210.));
                        let blend = 0.56 * ramp((y - 159.) / 10.) * (1. - ramp((y - 200.) / 22.));
                        std::array::from_fn(|c| {
                            [183., 126., 91.][c] * light * (1. - blend) + flank[c] * blend
                        })
                    },
                    m,
                    0.,
                )
            } else {
                continue;
            };
            if mask < 0.001 {
                continue;
            }
            let grain = (((i as u32).wrapping_mul(2654435761) >> 24) as f32 / 255. - 0.5) * 2.;
            let base = std::array::from_fn(|k| {
                (src[k] as f32 * (1. - mask) + (skin[k] + grain) * mask).round() as u8
            });
            let mut detail = base;
            let mut shade = 1.;
            let mut strength = ink * mask;
            let mut retail=[None,None];
            if layer==0 {for (key,source) in original.iter().enumerate() {
                let Some(src)=source else {continue;};
                // Only the crest belongs to this stencil. The palette
                // guide also contains a dark eyebrow just below it. The
                // last ink follows a diagonal from forehead to temple.
                let brow = 1.-ramp((y - (245.-0.87*x).max(100.))/10.);
                let a=spiral(src,x+0.25,y+0.25)*mask*brow.max(ramp((x-330.)/46.));
                let color=if key==0 {[59.,64.,76.]}else{[60.,45.,37.]};
                let mut d=[0u8;3];
                for k in 0..3 {
                    let clean=base[k] as f32;
                    d[k]=(clean+a*(color[k]-clean)).round() as u8;
                }
                if key==0 {strength=a;detail=d;}
                retail[key]=Some(d);
            }}
            if layer != 0 {
                let coverage = pigment(x, y, layer);
                // Red paint has a smaller green-blue gap than bare skin.
                // Use it only near the traced motif to avoid tinting shadows.
                let red = ramp((26. - (g - b)) / 18.) * ramp((r - g - 29.) / 25.);
                strength = mask * coverage * (0.72 + 0.28 * red);
                shade = (0.80 + (g - 32.) * 0.006).clamp(0.77, 1.18);
                detail = std::array::from_fn(|c| {
                    (base[c] as f32 + (src[c] as f32 - base[c] as f32) * mask).round() as u8
                });
            }
            if layer!=0 && original[1].is_some() {
                // Use the dark blue in B, retaining the pale rim and studs.
                retail[1]=Some(std::array::from_fn(|c|{
                    let v=detail[c] as f32;
                    (v+([45.,54.,67.][c]*shade-v)*strength).round() as u8
                }));
            }
            patches.push(Patch {
                retail,
                index: i,
                layer,
                base,
                strength,
                detail,
                shade,
                coverage: 1.,
            });
        }
    }
    patches
}
pub(super) fn apply(patches: &[Patch], s: &Settings, out: &mut [u8]) {

    for patch in patches {
        let k = patch.layer;
        let mode = s.native_ink[k];
        if mode == 0 {
            if let Some(rgb)=patch.retail[s.palette_b as usize] {
                for (dst,v) in out[patch.index*4..patch.index*4+3].iter_mut().zip(rgb) {
                    *dst=(*dst as f32+(v as f32-*dst as f32)*patch.coverage).round() as u8;
                }
            }
            continue;
        }
        let weight = if mode == 2 {
            s.mark_strength.clamp(0., 1.)
        } else {
            0.
        };
        for channel in 0..3 {
            let clean = patch.base[channel] as f32;
            let source = patch.detail[channel] as f32;
            let dye = source
                + ((s.mark_colour[channel] as f32 * patch.shade).min(255.) - source)
                    * patch.strength;
            let dst=&mut out[patch.index * 4 + channel];
            let pixel=clean+(dye-clean)*weight;
            *dst=(*dst as f32+(pixel-*dst as f32)*patch.coverage).round() as u8;
        }
    }
}

// The original face paint lives on the mirrored half of the face atlas.
// Curves are in the original 128-unit coordinates. The endpoints carry
// separate widths so each stripe tapers in the direction of the source.
#[derive(Clone, Copy)]
pub(super) struct Stripe {
    at: u32,
    coverage: f32,
    ink: [u8; 3],
}

pub(super) fn stripes(f:&RaceFace, side:u32, mask:&[[u8;4]], b:bool) -> Vec<Stripe> {
    let mut list=Vec::new();
    if f.race!=7 || f.face>=16 || side!=1024 || mask.len()!=1024*1024 {return list;}

    // x0, x1, y0, mid y, y1, start radius, mid radius, end radius
    let (ink,lines):([u8;3],&[[f32;8]])=match f.style {
        2 => ([145,126,120],&[
            [34.,54.,69.,71.,70.,0.,3.1,5.2],
            [32.7,53.,76.,82.8,84.,0.,4.1,4.8],
            [27.5,49.,84.,94.,99.,0.,4.1,3.2],
        ]),
        3 => (if b {[147,73,41]} else {[123,115,137]},&[
            [2.,13.,64.,51.,43.,0.,4.6,3.5],
            [29.,54.,76.5,69.8,56.,0.,2.3,4.],
            [32.,55.,84.,78.3,68.,0.,2.5,4.1],
        ]),
        4 => ([73,45,31],&[
            [1.,22.,53.,43.,34.,0.,3.6,4.4],
            [8.,39.,54.,47.,38.,0.,2.9,4.2],
            [31.,54.,76.,70.7,64.,0.,2.1,3.3],
        ]),
        5 => ([93,55,39],&[
            [5.6,48.,66.,76.3,77.,0.,2.85,3.5],
            [7.,45.,61.,49.,40.,0.,3.6,4.],
        ]),
        6 => ([100,63,44],&[
            [2.5,19.5,60.,47.,36.,0.,3.5,3.2],
            [10.,43.,57.,46.,36.,0.,3.2,4.],
            [28.,54.,80.,74.,69.,0.,2.8,3.6],
            [35.,54.,90.,85.,81.,0.,1.5,2.2],
        ]),
        7 if b => ([54,37,27],&[
            [34.,54.,84.,73.,58.,0.,3.4,5.],
            [39.,54.,89.,82.,75.,0.,1.85,3.3],
        ]),
        8 => ([97,65,48],&[
            [0.,15.,51.,43.,34.,2.2,2.9,3.],
            [12.,39.,51.,43.,35.,0.,2.65,3.1],
        ]),
        _ => return list,
    };
    for j in 272..804usize {
        let y=(j as f32+0.5)*0.125;
        for i in 0..428 {
            let at=j*1024+i;
            let m=mask[at];
            if m[0]>110 || m[2]>80 || m[3]>80 {continue;}
            let x=(i as f32+0.5)*0.125;
            let mut best=0f32;
            for &[x0,x1,y0,ym,y1,r0,rm,r1] in lines {
                if x<x0 || x>x1 {continue;}
                let t=(x-x0)/(x1-x0);
                let arc=4.*t*(1.-t);
                let curve=|a:f32,h:f32,b:f32|a+t*(b-a)+arc*(h-0.5*(a+b));
                let d=curve(r0,rm,r1)-(curve(y0,ym,y1)-y).abs();
                best=best.max(ramp((d+0.98)/1.96));
            }
            best*=ramp((53.-x)/4.)*ramp((100.-y)/3.)*ramp((y-34.)/2.);
            if best>0.002 {list.push(Stripe{at:at as u32,coverage:best,ink});}
        }
    }
    list
}

pub(super) fn paint(lines:&[Stripe], s:&Settings, slot:usize, out:&mut[u8]) {
    if s.native_ink[0]==0 || lines.is_empty() {return;}
    let tint=s.native_ink[0]==2;
    let pick=super::ancestral_tint(s,slot);
    for line in lines {
        let k=line.at as usize*4;
        let l=out[k] as f32*0.299+out[k+1] as f32*0.587+out[k+2] as f32*0.114;
        let light=(1.+(l-105.)*0.0052).clamp(0.59,1.18);
        let amount=line.coverage*if tint {s.mark_strength.clamp(0.,1.)} else {0.88};
        let ink=if tint {pick} else {line.ink};
        for c in 0..3 {
            let skin=out[k+c] as f32;
            out[k+c]=(skin+amount*(ink[c] as f32*light-skin)).round() as u8;
        }
    }
}
