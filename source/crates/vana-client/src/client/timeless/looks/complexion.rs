//! One texture pass on HD faces, before pigments and ornaments. Work in the
//! source palette and keep the nose, freckles, ears and jaw responsive to light.
use super::{smoothstep, RaceFace};

// Base of the nose in each 1024-pixel half face, in half-resolution units.
// Do not place a universal highlight on a race-independent UV coordinate.
const BRIDGE: [[usize; 8]; 8] = [
    [363, 345, 392, 397, 364, 348, 365, 377],
    [376, 352, 346, 376, 384, 311, 380, 347],
    [365, 353, 349, 387, 354, 386, 359, 356],
    [359, 356, 371, 375, 357, 351, 363, 375],
    [372, 371, 372, 373, 372, 372, 372, 373],
    [373, 373, 374, 373, 373, 374, 373, 374],
    [342, 342, 342, 352, 344, 342, 353, 342],
    [312, 314, 313, 313, 315, 314, 315, 314],
];

// Half-face atlas landmarks measured on the source plates. Values give
// the nostril centre relative to the model's own nose base. U begins
// four units in from the gutter. Never borrow skin across that cut.
#[rustfmt::skip]
const NARES: [[(i8, i8); 8]; 4] = [
    [(21,1), (24,-3), (24,0), (21,-1), (21,0), (26,-2), (18,2), (24,-1)],
    [(24,0), (29,-6), (26,-1), (24,0), (25,0), (24,1), (23,-1), (24,1)],
    [(23,-1), (29,-4), (27,-2), (24,1), (21,2), (28,-2), (21,0), (24,-1)],
    [(24,-4), (21,-1), (21,1), (21,-4), (24,-3), (23,1), (28,-4), (21,1)],
];

fn nose_relief(f: &RaceFace, u: f32, dv: f32, lum: f32) -> f32 {
    let x=(u-4.).max(0.);
    let oval=|a:f32,b:f32,s:f32,t:f32| (-((x-a)/s).powi(2)-((dv-b)/t).powi(2)).exp();
    let mask=(1.-smoothstep(43.,55.,u))*smoothstep(-89.,-66.,dv)*(1.-smoothstep(11.,20.,dv));
    if f.race >= 7 {
        // Preserve the darker pigment of Mithra nose leather and the
        // much wider Galka muzzle. Keep the reflection off the nostril.
        let cat=f.race==7;
        let breadth=if cat{16.}else{21.};
        let fold=if cat{22.}else{30.};
        let roll=if cat{-10.}else{-14.};
        let tip=oval(0.,roll,breadth,7.);
        let base=oval(0.,1.,19.,6.);
        let pad=oval(fold+6.,-7.,8.,5.);
        let dark=smoothstep(72.,23.,lum);
        // The Galka pigment turns up at each corner of the muzzle.
        let wing = if !cat { 12.*oval(24.,-14.,6.,5.)*dark } else { 0. };
        // Let the upper pad roll toward the centre, leaving a small
        // concave opening under each side. Preserve the darker base.
        let leather = if cat {
            7.6*oval(0.,-6.4,13.,6.)+6.2*oval(10.,-5.5,10.,3.)
                +7.4*oval(23.,-4.,6.,4.)-5.7*oval(17.,-0.7,7.5,2.3)
                -5.3*oval(0.,-9.,4.,4.)
        }else{
            6.1*oval(4.,-6.,16.,4.8)+7.4*oval(26.,-8.7,8.,5.)
                -6.9*oval(23.,-3.5,8.5,2.9)-3.6*oval(33.,-6.,3.,5.)
        };
        return mask*(leather+wing+2.8*oval(0.,-38.,13.,27.)+tip*(2.+8.5*dark)
            + 5.1*pad + 2.9*base - 6.7*oval(fold,0.,8.,3.6)
            - 2.3*oval(0.,8.,10.,4.)- 3.3*oval(fold+12.,-2.,4.,7.));
    }
    let (a,b)=NARES[f.race as usize-1][f.style as usize-1];
    let k=a as f32-4.;
    let h=b as f32;
    let wing=if f.race%2==0{8.3}else{9.4};
    let offset=x-k;
    let arch=(h-0.14*offset+0.035*offset*offset).min(h+8.);
    let opening=oval(k+0.5,arch,6.4,2.7);
    let root=oval(k+11.,h-3.,10.,7.);
    let curve=oval(k+12.,h-6.,wing,5.);
    let center=oval(0.,-1.,10.,7.);
    let tip=oval(0.,-13.,13.,10.);
    let bridge=oval(0.,-40.,10.,27.);
    let side=oval(15.,-29.,11.,20.);
    let roll=oval(0.,5.-0.021*x*x,15.,3.5);
    // Soften the straight dark band on the original texture while
    // maintaining a small, recessed opening under the wing.
    let weight=if f.race>=3 {0.83}else{1.};
    let relief=9.8*tip+3.9*bridge-3.1*side+15.1*center-4.1*roll
        +9.1*curve+10.9*root-3.9*oval(k+19.,h-3.,3.6,6.)
        -12.2*opening;
    let ink=if (f.race,f.style)==(3,8){1.-0.92*oval(k,h,16.,11.)}else{1.};
    let lip=if (f.race,f.style)==(1,7){1.-smoothstep(-8.,2.,dv)}else{1.};
    mask*weight*relief*ink*lip
}


// Fit the original alar shadow to a short arched opening. The original
// atlas often has a hard triangular area extending right to the cheek.
// Estimate the local palette from the same half-face and fade the older
// pigmentation only inside the nasal footprint.
fn alar_shading(f:&RaceFace, u:f32, dv:f32) -> (f32,f32) {
    if f.race>=7 {
        // Measured at the point where the short leather ends on the
        // cheek island. Leave the surrounding muzzle and spots alone.
        let x=(u-4.).max(0.);
        let cat=f.race==7;
        let w=if cat{27.0}else{39.0};
        let top=if cat{-10.5}else{-11.5};
        let bottom=if cat{6.5-0.010*x*x}else{4.8-0.0044*x*x};
        let radius=if cat{6.0}else{9.0};
        let d=(dv-top).min(bottom-dv);
        let wing=smoothstep(w-radius-4.,w-1.,x)*(1.-smoothstep(w+0.5,w+radius,x));
        let edge=smoothstep(-6.,0.,d)*(1.-smoothstep(1.,5.,d));
        let fade=smoothstep(-6.0,2.0,d)*(1.-smoothstep(w-4.,w+4.,x));
        let power=if cat{0.44}else{0.28};
        return (power*(wing*smoothstep(-5.,1.,d)+0.54*edge*(1.-smoothstep(w-6.,w+1.,x))).min(1.),
            0.78-0.57*fade);
    }
    if f.race>4 || (f.race,f.style)==(1,7) {return (0.,1.);}
    let (k,h)=NARES[f.race as usize-1][f.style as usize-1];
    let a=(u-4.).max(0.);
    let side=(k as f32-4.).max(13.);
    let h=h as f32;
    let d=a-side;
    let oval=|x:f32,y:f32,w:f32,b:f32| (-((a-x)/w).powi(2)-((dv-y)/b).powi(2)).exp();
    let female=f.race%2==0;
    let (span,depth,lip)=match (f.race,f.style) {
        (2,1|4|7) => (7.8,3.25,0.86),
        (3,5|6) => (8.6,3.65,0.94),
        (3,8) => (7.3,3.2,0.86),
        (1,5|6) => (7.5,3.2,0.65),
        (1,_) => (8.1,3.15,0.70),
        (2,_) => (7.45,3.2,0.80),
        (3,_) => (8.5,3.2,0.76),
        _ => (7.45,3.1,0.75),
    };
    let arch=h+0.035*d*d-0.129*d;
    let nostril=oval(side,arch,span,depth);
    let cavity=oval(side-0.6,arch+0.6,span*1.65,depth*1.85);
    let roll=oval(side+8.7,h-6.0,9.0,6.4);
    let outer=(side+15.3-0.04*(dv-h+6.0).powi(2)).max(side+6.);
    let fold=oval(outer,h-5.7,3.4,6.8);
    let bridge=oval(0.,-14.,13.0,8.5);
    let columella=oval(0.,0.2,8.7,6.2);
    let under=oval(0.,6.7-0.024*a*a,18.6,5.3);
    let shade=oval(9.,-1.8,27.,13.3);
    let transition=oval(21.,-16.,13.,9.);
    let ledge=oval(side+0.45,arch-4.25,9.2,1.8);
    let tone=1.0+0.11*bridge+0.045*roll+0.076*columella
        -0.245*shade-0.099*fold-0.078*transition-0.195*under
        +0.035*ledge-0.139*cavity-(if female{0.343}else{0.369})*nostril;
    let softness=if f.race==3{(39.,57.)}else{(33.,52.)};
    let footprint=smoothstep(-26.,-12.,dv)*(1.-smoothstep(8.0,17.,dv))
        *(1.-smoothstep(softness.0,softness.1,a));
    (lip*footprint,tone.clamp(0.245,1.08))
}


fn value(rgb: &[u8]) -> f32 {
    rgb[0] as f32 * 0.28 + rgb[1] as f32 * 0.59 + rgb[2] as f32 * 0.13
}

pub(super) fn prepare(f: &RaceFace, w: usize, tex: &mut [u8], a: &[[u8; 4]]) {
    if !matches!(w, 1024 | 2048)
        || a.len() != w * w
        || !(1..=8).contains(&f.race)
        || !(1..=8).contains(&f.style)
    {
        return;
    }
    let y0 = BRIDGE[f.race as usize - 1][f.style as usize - 1] as f32;
    let taru = matches!(f.race, 5 | 6);
    let pixels = tex.to_vec();
    let read = |i: usize| &pixels[i * 4..i * 4 + 4];
    let usable =
        |i: usize| a[i][0] < 10 && a[i][2] == 0 && a[i][3] < 12 && pixels[i * 4 + 3] >= 240;
    // Cheek and bridge samples stay on their own half of the plate.
    // Neither the eye mask nor hair and lip pixels may supply pigment.
    let mut skin_refs=[[0.0f32;4];2];
    if f.race<=4 || f.race>=7 {
        for (half, ink) in skin_refs.iter_mut().enumerate().take(w/1024){
            for (u,dy)in [(12,27),(24,28),(33,23),(43,29),(50,21),(54,13)]{
                let i=(y0 as usize-dy)*2*w+1024*half+u*2;
                let p=read(i);
                if usable(i)&& ((p[0]>p[2].saturating_add(14)&&p[1]>=p[2]) || (f.race==8&&value(p)>96.)){
                    for k in 0..3{ink[k]+=p[k] as f32;}
                    ink[3]+=1.;
                }
            }
            if ink[3]>0.{for k in 0..3{ink[k]/=ink[3];}}
        }
    }
    for y in 12..w.min(1012) {
        for x in 0..w {
            let i = y * w + x;
            if !usable(i) {
                continue;
            }
            let src = read(i);
            let r = src[0] as f32;
            let g = src[1] as f32;
            let b = src[2] as f32;
            let u = (x % 1024) as f32 * 0.5;
            let v = y as f32 * 0.5;
            let dv = v - y0;
            // Native ink stays unmodified until its own optional layer.
            if (f.race, f.style) == (1, 5) && v < 237. && u < 427. + 0.41 * v {
                continue;
            }
            if (f.race, f.style) == (1, 6) && (v < 249. || (v < 334. && u < 184.)) {
                continue;
            }
            // These HD faces use two UV islands for each eye. The lid
            // sits over a dark rectangular patch on the cheek island.
            let orbit = taru && (40.0..116.0).contains(&u) && (248.0..347.0).contains(&v);
            // Retain the native Tarutaru nose silhouette and pigment on both
            // halves, including the small underside UV island.
            if taru && u < 31. && (321.0..398.0).contains(&v) {
                // Retain the broad base. Ease only the rim at the cheek UV cut
                // and the hard black line where the underside meets the lip.
                let cheek = read(i + 76);
                // Keep the native bridge and widen the arc just above the
                // tip. Work from the centre seam, not the padding at U=0.
                let x = (u - 4.).max(0.);
                let y = dv + 2.;
                let width = 8.08 + 14.75 * smoothstep(-34., -5., y)
                    - 7.1 * smoothstep(-2., 15., y);
                let edge = smoothstep(width - 4.75, width + 3.9, u);
                // M2 and M6 share an older split underside. Soften the
                // dark strip just below the outer corners of the button.
                let tuck = if f.race == 5 && matches!(f.style,2|6) {
                    2.6 * smoothstep(2., 10., x)
                } else { 0. };
                let under = smoothstep(9.5 - x * x * 0.022, 16. - x * x * 0.022, y+tuck);
                let bulb = (-(x/6.65).powi(2) - ((y+4.9)/8.6).powi(2)).exp();
                let round = (-(x/3.2).powi(2) - ((y+5.7)/5.1).powi(2)).exp();
                let fold = (-((x-11.9)/4.6).powi(2) - ((y-2.1)/3.8).powi(2)).exp();
                let low = (-(x/12.).powi(2) - ((y-4.2)/3.1).powi(2)).exp();
                let border = smoothstep(12., 20., x) * smoothstep(-24., -3., y);
                let region = smoothstep(328., 347., v) * (1. - smoothstep(388., 398., v))
                    * (1. - smoothstep(25., 31., u));
                let mix = (edge + (1. - edge) * under) * region;
                for k in 0..3 {
                    // Some mirrored plates carry a pale line at column 7,
                    // half a texel outside the centre UV. Mips sample that
                    // line. Borrow adjacent leather only at the bridge seam.
                    let mut original = src[k] as f32;
                    if u < 5.5 && (-40.0..-16.0).contains(&dv) {
                        let aligned = i - i % 1024 + 12;
                        if usable(aligned) && usable(aligned+1) {
                            let edge = 0.5*(read(aligned)[k] as f32 + read(aligned+1)[k] as f32);
                            let band = (1.-smoothstep(3.8,5.5,u))*smoothstep(-40.,-35.,dv)
                                *(1.-smoothstep(-22.,-16.,dv));
                            original -= (original-edge-4.).max(0.)*band;
                        }
                    }
                    let warm = cheek[k] as f32;
                    // Bring the dark leather down to a curved base. Compress the
                    // old white spot to a broad, muted reflection in the tip.
                    let rolloff = smoothstep(361., 383., v);
                    let core = 1. - smoothstep(4., 17., x);
                    let soft = original * (0.66 - 0.135 * rolloff)
                        + warm * (0.023 + 0.035 * core * (1. - rolloff))
                        + 12.3 * bulb + 16.7 * round - 2.5 * low + 2.8 * border - 3.4*fold;
                    let roll = 0.78 + 0.20 * smoothstep(17.,26.,u).max(under);
                    let value = original + (soft-original)*region + (warm*roll-soft)*mix;
                    tex[4*i+k] = value.round().clamp(0.,255.) as u8;
                }
                continue;
            }
            let nose = !taru && u < 59. && dv > -95. && dv < 26.;
            let muzzle = f.race == 8 && u < 151. && v > 160. && v < 389.;
            let mouth = (taru && v > 405. && v < 472. && u < 67.) || (muzzle && v > 333.);
            // Exclude equipment, the painted whites, and deep ink. Keep
            // Mithra nose leather within the smoothing pass.
            let skin = r - b > 17. && r >= g && g + 3. >= b && g > 29.;
            if !(orbit || skin || muzzle || mouth || nose) {
                continue;
            }
            let lum = value(src);
            let mut lo = [0.; 3];
            let mut hi = [0.; 3];
            let mut sum = [0.; 2];
            let left = x - (x % 1024);
            for (k, d) in [(0, 3usize), (1, 10)] {
                let xl = left + (x % 1024).abs_diff(d);
                let xr = (x + d).min(left + 1023);
                for j in [
                    y * w + xl,
                    y * w + xr,
                    i - w * d,
                    i + w * d,
                    (y - d) * w + xl,
                    (y + d) * w + xr,
                    (y + d) * w + xl,
                    (y - d) * w + xr,
                ] {
                    if !usable(j) {
                        continue;
                    }
                    let q = read(j);
                    let dc = (value(q) - lum) / if k == 0 { 28. } else { 20. };
                    let hue = ((q[0] as f32 - q[2] as f32) - (r - b)) / 23.;
                    let ww = 1. / (1. + dc * dc + 0.67 * hue * hue);
                    sum[k] += ww;
                    for n in 0..3 {
                        let diff = (q[n] as f32 - src[n] as f32) * ww;
                        if k == 0 {
                            hi[n] += diff;
                        } else {
                            lo[n] += diff;
                        }
                    }
                }
            }
            // Pigment transitions stay sharper than the compressed
            // plateaus on the cheeks. Restore a little fine surface variation.
            let mut key = (i as u32).wrapping_mul(0x86fa3f4d);
            key = (key ^ (key >> 13)).wrapping_mul(0x931e8875);
            let grain = ((key >> 24) as f32 / 255. - 0.5) * 3.4;
            let lift = if nose { nose_relief(f,u,dv,lum) } else { 0. };
            let ink=skin_refs[x/1024];
            let (strength,target)=if nose && ink[3]>=3. && dv>=-26. && dv<=17. {
                alar_shading(f,u,dv)
            }else{(0.,1.)};
            for k in 0..3 {
                let fine = hi[k] / (sum[0] + 1.35);
                let broad = lo[k] / (sum[1] + 1.65);
                let weight = if mouth {
                    0.34
                } else if nose {
                    0.60
                } else {
                    0.51
                };
                let filtered = (weight * fine + 0.33 * broad).clamp(-8., 8.);
                let keep = if skin && v < 212. { 0.45 } else { 1. };
                let detail = (grain * (0.22 + 0.78 * smoothstep(24., 112., lum)) + filtered) * keep;
                let mut val = src[k] as f32 + detail + lift;
                if strength>0. {
                    let color=ink[k]*target + if k==0 {3.2*(1.-target)} else {0.};
                    val+=(color-val)*strength+0.72*strength*detail;
                }
                if orbit {
                    let dx = (u - 77.) / 21.;
                    let dy = (v - 297.) / 25.;
                    let distance = (dx*dx + dy*dy).sqrt();
                    // Use neighbouring skin on both sides of the socket.
                    // Retain a thin occlusion line under the upper lid.
                    let inner = read(y*w+74);
                    let outer = read(y*w+222);
                    let across = smoothstep(45.,108.,u);
                    let tone = inner[k] as f32 * (1.-across) + outer[k] as f32 * across;
                    let lower = smoothstep(-0.84,0.82,dy);
                    let contact = 0.55 + lower * 0.09 + 0.38*smoothstep(0.41,1.07,distance);
                    let weight = (1.-smoothstep(1.08,1.56,distance))*0.95;
                    val += (tone*contact-val).max(0.) * weight;
                }
                // M5's HD cheek plate skews orange against the neck.
                // Recover the soft red-brown half tones. Fade before the
                // edges of the plate, the lips and the dark nose leather.
                if (f.race,f.style)==(7,5) && skin && !mouth {
                    let cheek = smoothstep(-157.,-54.,dv)*(1.-smoothstep(30.,104.,dv))
                        *(1.-smoothstep(112.,191.,u))*smoothstep(48.,113.,r);
                    val += [-3.,-1.,4.5][k]*cheek;
                }
                tex[4 * i + k] = val.round().clamp(0., 255.) as u8;
            }
        }
    }
}
