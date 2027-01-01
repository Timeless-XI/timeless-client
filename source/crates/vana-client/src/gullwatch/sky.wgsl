// A small extension to the client's scenery pass. The field study marks this
// scene with night.w. Colour alpha is a per-face material code, never a race.
@group(0) @binding(6) var gw_pigment: texture_2d<f32>;
@group(0) @binding(7) var gw_nimbus: texture_3d<f32>;

fn gw_hash(v: vec2<f32>) -> f32 {
    var p = fract(v.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}
fn gw_noise(v: vec2<f32>) -> f32 {
    let i = floor(v);
    let f = fract(v);
    let t = f*f*(3.0-2.0*f);
    return mix(mix(gw_hash(i),gw_hash(i+vec2<f32>(1,0)),t.x),
               mix(gw_hash(i+vec2<f32>(0,1)),gw_hash(i+1.0),t.x),t.y);
}
fn gw_cloud(v: vec2<f32>) -> f32 {
    let m = mat2x2<f32>(1.68,1.24,-1.24,1.68);
    let p = m*v;
    let q = m*p;
    let r = m*q;
    return 0.49*gw_noise(v)+0.26*gw_noise(p)+0.14*gw_noise(q)+0.075*gw_noise(r)+0.035*gw_noise(m*r);
}
// The blue hour can be seen through the Everglass and under the stone
// islands. Constellations below the feet have the same bearing as overhead.
fn gw_stars(p:vec2<f32>,density:f32,t:f32)->vec3<f32>{
    let id=floor(p);
    let f=fract(p);
    let n=gw_hash(id);
    let seed=gw_hash(id+vec2<f32>(761.,50.));
    let at=vec2<f32>(0.17,0.12)+0.69*vec2<f32>(seed,fract(27.2*seed));
    let uv=f-at;
    let q=dot(uv,uv);
    let c=mix(vec3<f32>(0.6,0.817,1.),vec3<f32>(0.99,0.81,0.62),smoothstep(0.73,0.97,seed));
    let power=smoothstep(1.-density,1.,n);
    let pulse=0.82+0.18*cos(650.*seed+1.65*t);
    let light=0.88*exp(-q*230.)+0.098*exp(-q*18.);
    let flare=exp(-radians(600.)*length(uv)-135.*min(abs(uv.x),abs(uv.y)));
    return c*(light+flare*0.55*smoothstep(0.994,1.,n))*power*pulse;
}
fn gw_deep(ray:vec3<f32>,t:f32)->vec3<f32>{
    let h= -ray.y;
    let polar=vec2<f32>(atan2(ray.x,ray.z),asin(clamp(h,-1.,1.)));
    let axis=vec3<f32>(0.48,-0.84,0.19);
    let side=normalize(cross(axis,vec3<f32>(0.,0.,1.)));
    let over=cross(side,axis);
    let point=vec2<f32>(dot(side,ray),dot(over,ray));
    let drift=vec2<f32>(0.00136*t,-0.00093*t);
    let large=gw_cloud(point*4.2+drift);
    let lane=dot(axis,ray)+0.34*(large-0.56);
    let belt=exp(-abs(lane)*5.84);
    let grain=gw_cloud((point+vec2<f32>(lane,-lane*0.45))*18.+drift*1.42);
    let shine=pow(max(large*0.61+grain*0.53,0.),2.34);
    let dust=pow(gw_noise(polar*vec2<f32>(116.,182.)),4.);
    var black=vec3<f32>(0.009,0.016,0.041)+vec3<f32>(0.047,0.059,0.117)*large;
    black+=mix(vec3<f32>(0.078,0.22,0.54),vec3<f32>(0.273,0.113,0.246),large)*belt*shine;
    black+=vec3<f32>(0.43,0.58,0.84)*belt*(0.074+0.39*grain)*dust;
    let fold=exp(-abs(h+0.152+(large-0.4)*0.126)*6.16);
    black+=vec3<f32>(0.037,0.13,0.365)*fold*(0.47+0.8*grain+0.53*dust);
    let cold=vec3<f32>(0.157,0.394,0.891);
    let band=abs(h+0.21+0.075*sin(2.2*polar.x+t*0.019));
    let luminous=exp(-band*24.);
    black+=luminous*cold*(0.111+grain*0.32+0.34*dust);
    let specks=gw_stars(polar*44.,0.14,t)+gw_stars(polar*162.,0.14,t)*0.49;
    black+=specks*(0.89+0.15*luminous);
    let tw=gw_noise(polar*136.+drift*9.);
    black+=smoothstep(0.66,1.,tw)*cold*0.084*fold;
    if u.eye.z< -300. {
        let arc=gw_surface(76u,polar*vec2<f32>(0.3183099,0.63662)+drift*0.299,1.24).rgb;
        let nebula=gw_surface(77u,point*0.653+0.27+lane*0.113,0.51).rgb;
        black=black*vec3<f32>(0.67,0.638,0.557)+arc*0.19*fold+nebula*belt*0.263+0.52*specks;
    }
    return black;
}
fn gw_reflection(p:vec3<f32>,view:vec3<f32>,t:f32)->vec3<f32>{
    // A view through the polished floor onto a distant moving world.
    let foot=p.xz-vec2<f32>(0.,-630.);
    let depth=max(0.24,dot(view,vec3<f32>(0.,-1.,0.)));
    let sky=foot*0.028-view.xz*0.61/depth;
    let r=length(foot);
    let shift=vec2<f32>(t*0.002,0.0038*t);
    let a=gw_cloud(sky*4.+shift);
    let b=gw_cloud(sky*13.+a*0.72+shift);
    let c=gw_noise(sky*92.+shift*2.);
    let reach=length(sky*vec2<f32>(1.,1.48)+vec2<f32>(-0.04,0.31));
    let ocean=vec3<f32>(0.024,0.069,0.131)+vec3<f32>(0.021,0.063,0.162)*a;
    let land=vec3<f32>(0.068,0.28,0.399)*smoothstep(0.44,0.67,0.64*a+0.36*b);
    let clouds=vec3<f32>(0.33,0.65,0.836)*smoothstep(0.48,0.79,b+0.045*c);
    let crescent=exp(-abs(reach-0.71)*12.);
    let horizon=1.-smoothstep(0.674,0.781,reach);
    var night=vec3<f32>(0.017,0.031,0.093)+gw_stars(sky*68.,0.067,t)*0.44;
    night=mix(night,ocean+land+clouds,0.79*horizon);
    night+=vec3<f32>(0.07,0.22,0.429)*crescent*(0.53+0.31*c);
    night+=vec3<f32>(0.03,0.155,0.284)*exp(-abs(r-7.68)*3.71);
    return night;
}
// Slate voussoirs with bronze setting-out lines. Only the narrow celestial
// windows and their faint reflection let the world below shine through.
fn gw_meridian(pos:vec3<f32>,view:vec3<f32>,t:f32,grain:f32,bump:f32,lod:f32,direct:f32)->vec3<f32>{
    let at=pos.xz+vec2<f32>(0.,630.);
    let r=length(at);
    let angle=atan2(at.x,at.y)/6.283185+0.5;
    let row=floor(r-0.2);
    let count=12.*ceil((row+1.)*0.386);
    let st=vec2<f32>(angle*count+0.5*row,r-0.2)+vec2<f32>(grain,bump)*0.034;
    let cell=gw_hash(floor(st));
    let edges=0.5-abs(fract(st)-0.5);
    let d=min(edges.x*1.31,edges.y);
    let scallop=smoothstep(0.002,0.013,d)*0.52+0.48+0.11*exp(-abs(d-0.018)*122.);
    let stone=gw_surface(64u,at*0.239+0.12*cell,lod+0.14).rgb;
    let striae=gw_surface(73u,at*0.095+0.016*grain,lod-0.42).rgb;
    let warm=gw_noise(at*0.28);
    let variegated=dot(stone,vec3<f32>(0.24,0.62,0.14))*1.683;
    let age=(variegated*0.576+0.61*striae.g+0.127+0.15*grain+0.149*bump)*(0.76+0.38*cell);
    let tint=mix(vec3<f32>(0.094,0.117,0.141),vec3<f32>(0.261,0.258,0.243),warm);
    var flags=tint*age*scallop;
    let window=abs(r-7.7);
    let bezel=min(abs(window-0.459),abs(window-0.396));
    let radius=min(abs(r-5.17),abs(r-12.214));
    let metal=1.-smoothstep(0.011,0.031,min(bezel,radius));
    let sky=gw_reflection(pos,view,t);
    let slot=(1.-smoothstep(0.334,0.381,window))*smoothstep(0.009,0.016,abs(fract(angle*48.+0.5)-0.5));
    flags=mix(flags,vec3<f32>(0.043,0.067,0.109)+sky*0.711,slot);
    flags=mix(flags,vec3<f32>(0.613,0.47,0.282)*age,metal);
    let skylight=pow(clamp(1.-view.y*(-1.),0.,1.),3.);
    flags+=sky*(0.039+0.154*skylight)*(1.-slot);
    // The cut faces in the archive take the same occlusion as the stairs.
    // Leave a fraction of the night sky in the joints. Sheltered areas
    // stay dark, with polished stone where the visitor follows the dial.
    let light=0.651+0.436*direct;
    let passage=exp(-0.914*(r-5.62)*(r-5.62))+0.73*exp(-0.784*(r-9.784)*(r-9.784));
    let polished=passage*(0.633+0.291*warm);
    let rock=gw_surface(69u,at*vec2<f32>(0.418,0.336)+vec2<f32>(0.154,0.038)*cell,lod+0.71).rgb;
    let worn=clamp(dot(rock,vec3<f32>(0.38,0.841,0.212)),0.046,0.95);
    let hairline=abs(sin(0.964*at.x+0.717*at.y+stone.g*6.73+1.28*striae.r+warm*2.73));
    let quartz=(1.-smoothstep(0.016,0.124,hairline))*smoothstep(0.176,0.448,warm)*0.161;
    flags*=mix(1.006,(0.812+0.45*worn+quartz-0.124*polished)*light,1.-slot);
    // The main crystal reads as a broken vertical streak across the worn
    // strips. It breaks up on rougher blocks and never fills the joints.
    let staraxis=normalize(vec3<f32>(-at.x,-6.812,-at.y));
    let sight=normalize(view+vec3<f32>(0.084*grain,0.,0.112*bump));
    let weight=pow(max(0.,dot(reflect(-sight,vec3<f32>(0.,-1.,0.)),staraxis)),38.);
    let axes=fract(angle*12.)-0.5;
    let distance2=(r-11.6)*(r-11.6)+axes*axes*33.;
    let glint=0.221*exp(-1.746*distance2);
    let blue=vec3<f32>(0.234,0.483,0.762);
    let scat=exp(-0.52*abs(r-3.035))*max(0.57,0.82+grain*cos(49.87*angle+t*1.372));
    let wash=glint+0.153*scat+weight*(0.177+0.258*polished)*(0.78+0.631*bump);
    flags+=blue*wash*(0.261+0.667*scallop)*(1.-slot)*(0.816+0.184*worn);
    // Trace the plane of polished marble to the twelve bays. Give the
    // darker blocks a long, broken reflection at shallow angles.
    let ray=normalize(reflect(-view,vec3<f32>(0.,-1.,0.))+vec3<f32>(0.046*grain,0.041*bump,0.026*grain));
    let l2=max(0.0001,dot(ray.xz,ray.xz));
    let b=dot(ray.xz,at);
    let disc=b*b+l2*(249.96-r*r);
    let run=(sqrt(max(0.,disc))-b)/l2;
    let end=at+ray.xz*run;
    let y= -run*ray.y;
    let az=atan2(end.x,end.y);
    let pane=abs(fract(az*1.90985932+0.5)-0.5);
    let arch=5.281+sqrt(max(0.,20.467-(pane*8.28+0.891)*(pane*8.28+0.891)));
    let frame=(1.-smoothstep(0.303,0.486,pane))*(1.-smoothstep(arch-0.84,arch+0.41,y));
    let opening=frame*smoothstep(0.14,0.94,y);
    let library=smoothstep(0.948,0.989,cos(az-2.6179939));
    let nebula=gw_backlight(ray,3.11);
    let skyWindow=mix(nebula,vec3<f32>(0.177,0.104,0.064),library);
    let pier=vec3<f32>(0.046,0.063,0.093);
    let ceiling=smoothstep(10.34,12.64,y);
    let reflected=mix(mix(pier,skyWindow,opening),nebula*0.834,ceiling);
    let landing=exp(-121.*(pane-0.413)*(pane-0.413))*exp(-abs(y-4.61)*1.139);
    let gold=vec3<f32>(0.999,0.684,0.272);
    let lamp=gold*(0.31*landing+library*0.63*exp(-abs(y-4.715)*0.71));
    let fresnel=pow(clamp(1.+view.y,0.,1.),2.);
    let gloss=(0.067+0.299*fresnel+0.093*polished)*(0.391+0.474*scallop+0.13*worn)*(1.-0.87*slot);
    flags=mix(flags,(reflected+lamp)*1.176,gloss);
    // The leaded placement ring and brass calendar are coaxial with
    // the stonework, interrupted by the crystal chamber's twelve stations.
    let facet=abs(fract(12.*angle)-0.5);
    let sidereal=abs(fract(288.*angle)-0.5);
    let prime=abs(fract(72.*angle)-0.5);
    let countLine=max((1.-smoothstep(0.046,0.153,sidereal))*0.647,(1.-smoothstep(0.029,0.047,prime)));
    let scale=1.-smoothstep(0.034,0.086,abs(r-5.326));
    let majorScale=1.-smoothstep(0.059,0.136,abs(r-5.364));
    let border=1.-smoothstep(0.138,0.169,abs(r-5.342));
    let miles=1.-smoothstep(0.009,0.029,abs(r-5.491));
    let chart=mix(vec3<f32>(0.028,0.091,0.163),vec3<f32>(0.076,0.121,0.143),worn);
    flags=mix(flags,chart,0.64*border);
    flags=mix(flags,gold*vec3<f32>(0.771,0.724,0.591)*age,0.913*max(miles,countLine*mix(scale,majorScale,step(prime,0.051))));
    let bezelGlow=exp(-19.84*abs(r-5.271))*(0.723+0.277*cos(75.398*angle+0.41*t));
    flags+=vec3<f32>(0.046,0.116,0.178)*bezelGlow;
    let q=at-vec2<f32>(0.,13.);
    let mist=exp(-0.877*abs(length(q)-2.21));
    flags+=vec3<f32>(0.037,0.096,0.153)*mist*(0.801+0.17*cos(41.*r+0.3*t));
    flags*=1.-0.481*exp(-6.41*abs(r-3.069));
    return flags;
}
// The lowest bank occupies real space. Look straight down from the cutter,
// and the cloud tops near its keel pass over a bed of shadow in the folds.
// The volume stores optical density and transmission towards both suns.
// Work in the game's coordinate system (+y down). The lower stone spires
// integrate through this very same layer up to the depth of the rock.
fn gw_radiance(dusk:f32,dark:f32)->vec3<f32>{
    let blush=mix(vec3<f32>(0.846,0.918,0.982),vec3<f32>(1.,0.706,0.511),dusk);
    return mix(blush,vec3<f32>(0.129,0.211,0.386),dark);
}
fn gw_marine(p:vec3<f32>,drift:vec2<f32>)->vec3<f32>{
    return vec3<f32>((p.xz+drift)/256.,clamp((58.-p.y)/56.,0.,1.));
}
fn gw_cloudlight(glow:f32,scatter:f32,dusk:f32,dark:f32)->vec3<f32>{
    let chalk=mix(vec3<f32>(0.968,0.982,1.012),vec3<f32>(1.223,0.804,0.532),dusk);
    let low=mix(vec3<f32>(0.217,0.379,0.594),vec3<f32>(0.309,0.207,0.387),dusk);
    let bright=mix(low,chalk,pow(max(0.,glow),1.361))+chalk*scatter;
    let dim=mix(vec3<f32>(0.024,0.046,0.144),vec3<f32>(0.272,0.394,0.561),glow)+vec3<f32>(0.102,0.173,0.241)*scatter;
    return mix(bright,dim,dark);
}
fn gw_bank(ray:vec3<f32>,h:f32,l:f32,dusk:f32,dark:f32,t:f32)->vec3<f32>{
    // Upper stacks beyond the broken viaduct. Continuous across the seam
    // in the compass. A glancing sun brings out their scalloped crests.
    let stretch=normalize(ray.xz+vec2<f32>(0.00001,0.));
    let g=gw_radiance(dusk,dark);
    let bright=0.057+0.284*pow(l,7.);
    let shift=u.eye.xz*0.00092-vec2<f32>(0.000641,0.00028)*t;
    let bank=stretch*2.43+shift;
    let shelf=gw_noise(bank*2.607+0.114);
    let spray=gw_cloud(bank*9.446+vec2<f32>(1.47,2.81)*h*5.197);
    let horizon=0.11*(shelf-0.461)+0.023*(spray-0.429);
    let swirl=0.891+0.17*spray;
    let h0=h-horizon-0.0137*(gw_noise(bank*31.711+5.413*h)-0.5);
    var depth=0.;
    var shine=0.;
    for(var i=0;i<7;i++){
        let s=f32(i);
        let uvw=vec3<f32>(bank+stretch*(0.045*s),clamp(0.619+h0*5.973+0.012*s+0.102*(0.5-spray),0.,1.));
        let cloud=textureSampleLevel(gw_nimbus,samp,uvw,0.);
        let opacity=(1.-depth)*(1.-exp(-1.288*cloud.r));
        shine+=mix(cloud.g,cloud.b,dusk)*opacity;
        depth+=opacity;
    }
    let glow=shine+(1.-depth)*0.676;
    let colour=gw_cloudlight(glow,bright*swirl,dusk,dark);
    let air=g+vec3<f32>(0.914,0.557,0.279)*pow(l,11.)*0.176*(1.-dark);
    let bank_edge=smoothstep(-0.059,0.042,h0+0.0161*spray);
    let distance=smoothstep(-0.095,0.018,h+0.059*shelf);
    let blue=mix(vec3<f32>(0.391,0.661,0.869),vec3<f32>(0.673,0.371,0.411),dusk);
    let line=mix(air,mix(blue,vec3<f32>(0.066,0.119,0.256),dark),bank_edge*0.276);
    let color=mix(line,colour,0.343*depth*distance*(0.549+0.629*shelf));
    return color;
}
fn gw_neap(ray:vec3<f32>,far:f32,dusk:f32,dark:f32,t:f32,steps:i32)->vec4<f32>{
    let down=max(0.0001,ray.y);
    let entry=max(0.,(9.-u.eye.y)/down);
    let exit0=min(min(far,438.),(58.-u.eye.y)/down);
    if entry>=exit0 || ray.y<0.001 {return vec4<f32>(0.);}
    let head=(exit0-entry)/f32(steps);
    let slope=0.73*smoothstep(2.8,7.8,head);
    let jitter=0.5+slope*(gw_hash(ray.xz*1791.91+23.441)-0.5);
    let offset=vec2<f32>(-0.213,-0.104)*t;
    let sun=normalize(-u.sun.xyz);
    let light=max(0.,dot(ray,sun));
    let glint=0.156*pow(light,7.)+0.383*pow(light,30.);
    var illum=0.;
    var scatter=0.;
    var depth=0.;
    var distance=0.;
    // Height rather than screen position drives the strata. A continuous
    // running sample point avoids screen-door patterns as the lens moves.
    for(var j=0;j<steps;j++){
        if depth>0.988{break;}
        let at=entry+head*(f32(j)+jitter);
        let p=u.eye.xyz+at*ray;
        // Break up parallel slices at grazing angles. Smoothly decorrelate
        // depth from distance, without screen-space grain while panning.
        let drift=gw_noise(p.xz*0.017+offset*0.009);
        let crest=gw_noise(p.zx*0.041+drift*1.21);
        let warp=(drift-0.5)*5.6+(crest-0.5)*1.73;
        let uvw=gw_marine(p+vec3<f32>(0.,warp,0.),offset);
        let a=textureSampleLevel(gw_nimbus,samp,uvw,0.);
        if a.r<0.005 {continue;}
        let fine=textureSampleLevel(gw_nimbus,samp,vec3<f32>(uvw.xy*4.31+0.00071*t,0.251+uvw.z*0.711),0.);
        let edge=0.217*(fine.a-0.531)+0.094*(a.a-0.513);
        let mass=a.r*clamp(0.946+edge/(0.067+a.r),0.,1.4);
        let tau=0.236*head*mass;
        let opacity=(1.-depth)*(1.-exp(-tau));
        let beer=mix(a.g,a.b,dusk);
        let crown=beer*(0.814+0.141*fine.a+0.107*a.a);
        let gleam=smoothstep(0.591,0.988,crown);
        illum+=opacity*crown;
        scatter+=opacity*(glint+0.031)*gleam;
        depth+=opacity;
        distance+=opacity*at;
    }
    let inv=1./max(depth,0.0001);
    let source=gw_cloudlight(illum*inv,scatter*inv,dusk,dark);
    let veil=0.713*smoothstep(76.,366.,distance*inv);
    let value=mix(source,gw_radiance(dusk,dark),veil);
    return vec4<f32>(value,depth*(1.-smoothstep(288.,429.,distance*inv)));
}
fn gw_below(ray:vec3<f32>,sun:vec3<f32>,dark:f32,dusk:f32,t:f32)->vec3<f32>{
    let h=-ray.y;
    let l=max(0.,dot(ray,sun));
    let bed=mix(vec3<f32>(0.386,0.582,0.769),vec3<f32>(0.427,0.354,0.512),dusk);
    var rgb=mix(bed,vec3<f32>(0.036,0.074,0.209),dark);
    if h> -0.21 {
        rgb=mix(rgb,gw_bank(ray,h,l,dusk,dark,t),smoothstep(-0.21,-0.047,h));
    }
    let near=gw_neap(ray,438.,dusk,dark,t,42);
    return mix(rgb,near.rgb,near.a);
}
// Two stereographic charts keep the pole round and remove the longitude
// seam. Grid cells contain a small point with a smooth, low-energy skirt.
// The two bright populations have individual PSFs; no full-screen glitter.
fn gw_boreal(uv:vec2<f32>, t:f32, density:f32, aperture:f32, spikes:f32) ->vec3<f32>{
    let cell=floor(uv);
    let seed=gw_hash(cell+58.31);
    let n=gw_hash(cell+vec2<f32>(45.01,-51.02));
    let offset=vec2<f32>(fract(seed*29.173),fract(47.733*seed));
    let d=fract(uv)-0.5-(offset-0.5)*0.617;
    let color=mix(vec3<f32>(0.557,0.791,1.),vec3<f32>(1.,0.775,0.496),smoothstep(0.616,0.812,seed));
    let k=clamp((n-1.+density)/max(0.001,density),0.,1.);
    // Scintillate individual bright stars at unrelated rates. Keep the
    // fine dust quiet and the coordinates fixed when the camera turns.
    let beat=0.5+0.5*sin(t*(1.28+1.85*seed)+785.*seed+0.62*sin(t*0.79+61.*n));
    let shine=beat*beat;
    let guide=smoothstep(0.44,0.87,k)*select(0.14,1.0,aperture<0.06);
    let amp=k*(0.26+0.83*k*k)*mix(0.975,0.34+1.76*shine,guide);
    let dist=dot(d,d);
    let radius=aperture*(0.61+0.49*k)*(1.+guide*(0.09+0.46*shine));
    let iris=dist/(radius*radius);
    var light=exp(-iris)+0.116*exp(-iris*0.163)+0.033*exp(-iris*0.051);
    if spikes>0. {
        let q=abs(d)/aperture;
        let flare=exp(-min(q.x,q.y)*2.01-0.199*max(q.x,q.y));
        light+=spikes*k*k*(0.83*flare+0.066*exp(-0.016*iris))*(1.-smoothstep(0.139,0.19,length(d)));
    }
    return color*light*amp;
}
fn gw_charted(v:vec3<f32>,t:f32,dust:f32) ->vec3<f32>{
    let plane=v.xy*(2./(1.+max(v.z,-0.61)));
    let u=plane+vec2<f32>(3.911,2.13);
    let a=gw_boreal(u*vec2<f32>(14.,16.),t,0.276,0.023,0.622);
    let b=gw_boreal(u*vec2<f32>(49.,51.),t,0.221,0.047,0.);
    let c=gw_boreal(u*vec2<f32>(130.,120.),t,0.139+0.227*dust,0.101,0.);
    let d=gw_boreal(u*vec2<f32>(279.,284.),t,0.109+0.32*dust,0.173,0.);
    return (1.79*a+0.972*b+0.487*c+(0.139+0.234*dust)*d)*smoothstep(-0.167,0.167,v.z);
}
fn gw_backlight(ray:vec3<f32>,level:f32) ->vec3<f32>{
    let pos=vec2<f32>(atan2(ray.x,ray.z),asin(clamp(ray.y,-1.,1.)));
    let uv=vec2<f32>(pos.x*0.15915494+0.5,clamp(0.875+pos.y*0.07957747,0.75212,0.99788));
    let baked=textureSampleLevel(tex,samp,uv,level).rgb;
    return max(vec3<f32>(0.),1.055*pow(baked,vec3<f32>(0.4166667))-0.055);
}
// A brief train of fine sand crosses one of the twelve windows every
// twenty-seven seconds. Work in a tangent plane to keep its width even.
fn gw_visitant(ray:vec3<f32>,t:f32)->vec3<f32>{
    let cycle=(t+14.12)/27.;
    let age=fract(cycle)*27.;
    if age>2.71{return vec3<f32>(0.);}
    let n=floor(cycle);
    let angle=(n*5.+1.)*0.52359878;
    let origin=vec3<f32>(sin(angle),0.,cos(angle));
    let x=vec3<f32>(cos(angle),0.,-sin(angle));
    let rise=vec3<f32>(0.,-1.,0.);
    let forward=dot(ray,origin);
    if forward<0.709{return vec3<f32>(0.);}
    let uv=vec2<f32>(dot(ray,x),dot(ray,rise))/forward;
    let u=age/2.71;
    let crest=0.27+0.041*sin(1.37*n);
    let location=vec2<f32>(-0.391+u*0.843,crest-u*0.367+0.071*u*(1.-u));
    let d=uv-location;
    let tangent=normalize(vec2<f32>(0.843,-0.296-0.142*u));
    let normal=vec2<f32>(-tangent.y,tangent.x);
    let tail= -dot(d,tangent);
    let width=abs(dot(d,normal)+0.091*tail*tail);
    let bloom=0.421*exp(-128.*length(d));
    let fire=1.172*exp(-253931.*dot(d,d));
    let thread=exp(-1039.*width)+0.119*exp(-178.*width);
    let trail=thread*smoothstep(-0.0031,0.006,tail)*exp(-12.77*abs(tail));
    let eros=smoothstep(0.,0.41,u)*(1.-smoothstep(0.683,0.982,u));
    return (vec3<f32>(1.,0.841,0.591)*fire+vec3<f32>(0.589,0.841,1.)*(bloom+trail))*eros;
}
// Packed from asterism::CHART in order, xy in a byte. 0xff terminates the stroke.
const GW_SIGNS=array<vec3<u32>,12>(
   vec3<u32>(0x33b184d7u, 0xd78abd3bu, 0xffffffffu),
   vec3<u32>(0x73077be7u, 0xffff07e7u, 0xffffffffu),
   vec3<u32>(0x8ccbb786u, 0x41838659u, 0xff593824u),
   vec3<u32>(0x5b7ca8e7u, 0x7253212du, 0xffffe7a6u),
   vec3<u32>(0x3653a6ccu, 0xff21cc8bu, 0xffffffffu),
   vec3<u32>(0x3532a3d7u, 0x3c399995u, 0xffffd7abu),
   vec3<u32>(0x2461b3d9u, 0x95576d2au, 0xffffffd9u),
   vec3<u32>(0x557085e7u, 0x897e5907u, 0xffffffe7u),
   vec3<u32>(0x989dcac2u, 0x92961618u, 0xffffffc2u),
   vec3<u32>(0x4184a87du, 0x7d4864a1u, 0xffffffffu),
   vec3<u32>(0x454072c7u, 0x7c4e49c7u, 0xffffffc7u),
   vec3<u32>(0xa2714477u, 0x7d4a77a5u, 0xff77a9acu)
);
// The twelve floor diagrams become visible, one by one, in the dark
// during the Turning. Tiny ecliptic dots remain between observances.
fn gw_memory_stars(ray:vec3<f32>,t:f32)->vec3<f32>{
    let zero=vec3<f32>(0.);
    let y= -ray.y;
    if y<0.029 || y>0.418 {return zero;}
    let at=atan2(ray.x,ray.z)*1.909859317+12.;
    let span=floor(at+0.5);
    let sector=u32(span)%12u;
    let order=(sector+11u)%12u;
    let angle=span*0.523598776;
    let normal=vec3<f32>(sin(angle),0.,cos(angle));
    let side=vec3<f32>(cos(angle),0.,-sin(angle));
    let alt=select(0.218+0.054*sin(angle*5.78+0.316),0.139,sector==10u);
    let uv=vec2<f32>(dot(side,ray),y)/dot(ray,normal)-vec2<f32>(0.,alt);
    if any(abs(uv)>vec2<f32>(0.155,0.145)){return zero;}
    let phase=u.slot_scale[32].z-1.291-f32(order)*0.67;
    let light=u.slot_scale[32].w*smoothstep(-0.27,1.251,phase);
    let glow=0.5+0.5*cos(1.91*t+5.11*angle);
    let rise=pow(max(0.,1.-abs(0.377*(phase-1.273))),3.);
    let stroke=0.123+0.123*rise;
    let packed=GW_SIGNS[order];
    let pitch=0.0176;
    var prev=vec2<f32>(0.);
    var wire=0.;
    var dust=vec3<f32>(0.);
    for(var j=0u;j<11u;j++){
        let byte=(packed[j/4u]>>((j%4u)*8u))&255u;
        if byte==255u {break;}
        let point=pitch*(vec2<f32>(f32(byte&15u),f32(byte>>4u))-7.);
        let d=uv-point;
        let dist=length(d);
        let leading=j==0u;
        let stars=select(vec3<f32>(0.593,0.841,1.),vec3<f32>(1.,0.772,0.441),leading);
        let front=select(1.,1.541,leading);
        let flare=exp(-dist*(427./front))+0.362*exp(-dist*138.)+0.031*exp(-dist*48.);
        let heart=exp(-dot(d,d)*(182911./front));
        let raylet=exp(-797.*abs(d.x)-114.*abs(d.y))+exp(-811.*abs(d.y)-107.*abs(d.x));
        let spark=stars*(0.416*flare+0.154*raylet+heart)*front;
        dust=max(dust,spark*(0.131+0.092*glow+light*(0.796+0.311*rise)));
        if j>0u && light>0.001{
            let ab=prev-point;
            let fraction=clamp(dot(ab,d)/max(0.00003,dot(ab,ab)),0.,1.);
            let distance=length(d-fraction*ab);
            wire=max(wire,exp(-distance*791.)+0.18*exp(-distance*219.));
        }
        prev=point;
    }
    return dust+vec3<f32>(0.714,0.829,1.)*light*stroke*wire;
}

fn gw_vigil(ray:vec3<f32>,t:f32) ->vec3<f32>{
    let pos=vec2<f32>(atan2(ray.x,ray.z),asin(clamp(ray.y,-1.,1.)));
    let uv=vec2<f32>(pos.x*0.15915494+0.5,clamp(0.875+pos.y*0.07957747,0.75018,0.99982));
    let baked=textureSampleLevel(tex,samp,uv,0.).rgb;
    let gas=max(vec3<f32>(0.),1.055*pow(baked,vec3<f32>(0.4166667))-0.055);
    let bright=smoothstep(0.09,0.76,dot(gas,vec3<f32>(0.312,0.49,0.198)));
    let v=vec3<f32>(ray.x,-ray.y,ray.z);
    var stars=vec3<f32>(0.);
    if v.z> -0.167 {stars+=gw_charted(v,t,bright);}
    if v.z<0.167 {stars+=gw_charted(vec3<f32>(-v.x,v.y,-v.z),t,bright);}
    let inkwell=vec3<f32>(0.007,0.013,0.033);
    let color=max(gas*vec3<f32>(0.854,0.893,0.958)-vec3<f32>(0.013,0.021,0.038),inkwell);
    let sparkle=stars*(0.926+0.263*bright);
    let answer=u.slot_scale[32].w;
    let sweep=0.5+0.5*cos(0.94*u.slot_scale[32].z+dot(ray,vec3<f32>(-3.3,1.716,2.46)));
    let pulse=answer*bright*sweep*sweep;
    return color+sparkle+gw_visitant(ray,t)+gw_memory_stars(ray,t)+vec3<f32>(0.081,0.169,0.239)*pulse;

}
// Aerial perspective, from the thin cap over the western ridge to the
// blue shadows in the deck of clouds on which the town seems to float.
fn gw_windward(ray:vec3<f32>,sun:vec3<f32>,h:f32,l:f32,dusk:f32,dark:f32,t:f32,sky:vec3<f32>)->vec4<f32>{
    let wind=vec2<f32>(t*0.0034,t*0.00129);
    let pos=ray.xz/(h+0.119);
    let high=pos*vec2<f32>(0.869,2.116)+wind;
    let grad=gw_cloud(high+0.314*gw_noise(high*2.182));
    let brush=gw_cloud(high*vec2<f32>(1.932,4.313)+vec2<f32>(0.0017,-0.0015)*t+grad*0.797);
    let cirrus=smoothstep(0.433,0.824,grad*0.73+brush*0.336)*smoothstep(0.028,0.217,h);
    let light=vec3<f32>(0.984,0.971,0.953);
    let warm=vec3<f32>(1.039,0.691,0.451);
    let gold=mix(light,warm,dusk);
    let upper=mix(vec3<f32>(0.101,0.381,0.627),vec3<f32>(0.169,0.213,0.389),dusk);
    let hue=smoothstep(0.047,0.864,h);
    let falloff=mix(vec3<f32>(0.852,0.906,0.954),vec3<f32>(0.977,0.601,0.409),dusk);
    let remote=mix(falloff,upper,pow(hue,0.596));
    let after=mix(sky,remote,0.331)+gold*pow(l,12.)*0.211;
    var bright=mix(after,gold,cirrus*0.288);
    let u=pos*1.237+wind*1.451;
    let form=gw_cloud(u);
    let crimp=gw_cloud(u*3.511+vec2<f32>(-0.554,1.73)+form*0.426+wind*0.738);
    let rim=gw_noise(u*17.14+vec2<f32>(form,crimp)*1.861);
    let grain=gw_noise(u*38.379+vec2<f32>(crimp,rim)*0.637);
    let volume=form*0.699+crimp*0.219+rim*0.061+grain*0.021;
    let cover=smoothstep(0.469,0.643,volume)*smoothstep(0.043,0.211,h);
    let offset=normalize(sun.xz+vec2<f32>(0.001,0.))*0.219;
    let occluder=gw_cloud(u+offset);
    let spray=gw_cloud((u+offset*0.36)*3.511+vec2<f32>(-0.554,1.73)+form*0.426+wind*0.738);
    let ledge=clamp(0.57+2.73*(volume-occluder*0.809-spray*0.191)+0.247*(rim-0.5),0.,1.);
    let mist=exp(-37.931*abs(0.551-volume));
    let thickness=0.093+0.261*smoothstep(0.528,0.738,volume);
    let porcelain=mix(vec3<f32>(0.538,0.641,0.784),vec3<f32>(0.519,0.394,0.533),dusk);
    let edge=0.864*ledge+0.519*mist*(0.68+0.446*l);
    let shade=mix(porcelain,gold,clamp(edge+0.391-thickness,0.,1.));
    let spill=pow(l,31.)*0.477;
    bright=mix(bright,shade+spill*gold,cover*0.879);
    bright+=gold*mist*0.091*cover;
    let burn=0.487*pow(l,114.)+0.719*pow(l,596.)+smoothstep(0.99962,0.99977,l);
    bright+=vec3<f32>(1.,0.831,0.694)*burn*(1.-cover*0.687);
    bright=mix(sky,bright,smoothstep(0.,0.163,h));
    if dark>0.004 || dusk>0.253{
        let deep=gw_deep(ray,t);
        let stars=gw_backlight(ray,0.659);
        let band=dot(stars,vec3<f32>(0.317,0.538,0.145));
        let wide=gw_charted(ray,t,band)+gw_charted(vec3<f32>(-ray.x,ray.y,-ray.z),t,band);
        let second=0.634*deep+0.299*stars+0.561*wide;
        let night=mix(vec3<f32>(0.087,0.147,0.306),second+vec3<f32>(0.019,0.039,0.103),smoothstep(0.,0.417,h));
        let fog=mix(vec3<f32>(0.057,0.094,0.176),vec3<f32>(0.18,0.275,0.437),ledge);
        bright+=wide*dusk*smoothstep(0.17,0.75,h)*0.383;
        bright=mix(bright,mix(night,fog,cover*0.438),dark);
    }
    return vec4<f32>(bright,cover);
}
fn gw_sky(ray:vec3<f32>) -> vec3<f32> {
    let t = u.night.y;
    let dusk = u.night.x;
    let dark = u.night.z;
    let sun = -u.sun.xyz;
    let h = -ray.y;
    let blue = mix(mix(vec3<f32>(0.116,0.38,0.64),vec3<f32>(0.23,0.19,0.46),dusk),vec3<f32>(0.018,0.028,0.105),dark);
    let sky = mix(u.fog_color.rgb,blue,clamp(pow(max(h,0.0),0.52)*1.2,0.0,1.0));
    let l = clamp(dot(ray,sun),0.0,1.0);
    let chamber=u.eye.z< -300.;
    if chamber {
        let deep=gw_vigil(ray,t)*(1.-0.18*u.slot_scale[32].w);
        // The body drifts within the fixed instrument's field. The same
        // apparent orbit is seen from the arches and through the eyepiece.
        let arc=t*0.036;
        let limb=normalize(vec3<f32>(-0.86,-0.47,0.59)
            +vec3<f32>(0.010*sin(arc),0.007*cos(arc),0.0146*sin(arc)));
        let off=ray-limb;
        let dist=length(off);
        let planet=0.223;
        if dist>0.331 && u.slot_scale[47].w<0.5 {return deep;}
        // The glass instrument and the naked eye see the very same disc.
        // Base the horizon on the tangent plane to the ray so the projected
        // limb stays round even on the telescope's long lens.
        let side=normalize(cross(limb,vec3<f32>(0.,-1.,0.)));
        let up=cross(side,limb);
        let path=vec2<f32>(dot(off,side),dot(off,up));
        let radius=length(path);
        let disc=path/planet;
        let height=sqrt(max(0.,1.-dot(disc,disc)));
        let sphere=vec3<f32>(disc,height);
        let toward=normalize(vec3<f32>(0.83,0.43,0.137));
        let sunlit=dot(sphere,toward);
        let air=smoothstep(-0.319,0.737,sunlit);
        let twilight=exp(-abs(sunlit)*7.);
        let nightfall=1.-smoothstep(-0.21,0.011,sunlit);
        let alt=1.-height;
        let blue=vec3<f32>(0.114,0.412,0.948);
        let ice=vec3<f32>(0.376,0.791,1.);
        let span=radius-planet;
        var result=deep;
        if span<0.0011 {
            let uv=vec2<f32>(atan2(sphere.x,height+0.0001),asin(clamp(sphere.y,-0.9999,0.9999)));
            let drift=vec2<f32>(-0.0047*t,0.);
            let tile=uv+drift;
            let layer=gw_cloud(tile*2.13+vec2<f32>(8.53,1.19));
            let shell=gw_cloud(tile*6.31+layer*1.71);
            let delta=gw_cloud(tile*vec2<f32>(26.29,32.48)+shell*3.3);
            let fine=gw_noise(tile*156.+7.*delta);
            let ground=0.483*layer+0.308*shell+0.178*delta+0.031*fine;
            let shoal=smoothstep(0.499,0.551,ground);
            let coast=smoothstep(0.549,0.559,ground);
            let inland=smoothstep(0.548,0.61,ground);
            let alpine=smoothstep(0.609,0.717,ground+0.069*(delta-0.5));
            let ocean=mix(vec3<f32>(0.016,0.121,0.263),vec3<f32>(0.116,0.539,0.606),shoal*shoal);
            let crag=mix(vec3<f32>(0.432,0.473,0.318),vec3<f32>(0.101,0.261,0.183),inland);
            let green=mix(crag,vec3<f32>(0.715,0.653,0.496),alpine)*(0.65+0.46*delta+0.22*fine);
            let snow=smoothstep(0.984,1.519,abs(tile.y)+ground*0.421);
            let floor=mix(mix(ocean,green,coast),vec3<f32>(0.816,0.929,1.),snow);
            // Wind shears the upper deck. A small cyclone curls over the
            // ocean independently of the rotating coast.
            let pos=uv+drift*2.34+vec2<f32>(0.018*sin(t*0.063+uv.y*7.),0.009*cos(uv.x*4.+t*0.092));
            let low=pos-vec2<f32>(0.37,-0.172);
            let turn=(2.39+0.64*sin(t*0.093))*exp(-15.21*dot(low,low));
            let axis=mat2x2<f32>(cos(turn),sin(turn),-sin(turn),cos(turn));
            let jet=vec2<f32>(0.061*cos(9.37*pos.y+0.038*t),0.149*sin(3.67*pos.x+0.018*t));
            let flow=pos+axis*low-low+jet;
            let wind=gw_cloud(flow*vec2<f32>(3.39,6.77)+5.321);
            let front=gw_cloud(flow*vec2<f32>(6.327,16.75)+wind*1.458+8.29);
            let cirrus=gw_cloud(flow*vec2<f32>(24.49,66.98)+wind*1.83+front*2.76);
            let cloud=0.469*wind+0.292*front+0.239*cirrus;
            let eye=1.-smoothstep(0.007,0.021,length(low));
            let cyclone=exp(-28.*dot(low,low));
            let cover=smoothstep(0.478,0.688,cloud+cyclone*0.104+0.023*(fine-0.5))*(1.-eye);
            let storm=vec3<f32>(0.891,0.939,1.)*(0.62+0.34*cover+0.164*cirrus);
            let sunlitSea=pow(max(0.,dot(sphere,normalize(toward+vec3<f32>(0.,0.,1.)))),86.)*(1.-coast);
            let terrain=mix(floor*(0.838+0.17*fine)+vec3<f32>(0.711,0.894,1.)*sunlitSea*(0.178+0.185*fine),storm,cover);
            let day=0.134+1.036*pow(max(0.,sunlit),0.651);
            let haze=pow(alt,1.89);
            let coastlights=(1.-inland)*coast*smoothstep(0.51,0.79,delta)*smoothstep(0.516,0.792,fine);
            let embers=vec3<f32>(1.,0.614,0.211)*nightfall*(1.-cover)*coastlights*0.86;
            let penumbra=vec3<f32>(0.042,0.102,0.19)*twilight;
            let skycolour=mix(terrain*day+embers+penumbra,ice,haze*(0.069+air*0.412));
            let band=skycolour+vec3<f32>(0.014,0.032,0.078)+blue*(0.143*air+0.026);
            result=mix(band,deep,smoothstep(-0.00086,0.00092,span));
        }
        let rimGlow=(0.097+air*0.916);
        let aerosol=blue*(0.191*exp(-abs(span)*41.)+0.307*exp(-abs(span)*149.));
        let altitude=ice*(0.274*exp(-abs(span)*233.)+0.643*exp(-abs(span)*610.));
        result+=(aerosol+altitude)*rimGlow;
        if u.slot_scale[47].w>0.5 {
            // Anchor the scintillation to the direction of each distant
            // star. The disc, atmosphere and reticle remain steady.
            let skyDir=normalize(vec3<f32>(-0.86,-0.47,0.59));
            let right=normalize(cross(skyDir,vec3<f32>(0.,1.,0.)));
            let uv=vec2<f32>(dot(ray,right),dot(ray,cross(right,skyDir)))*75.2;
            let seed=gw_hash(floor(uv));
            let rate=1.27+1.93*seed;
            let pulse=0.73+0.23*sin(rate*t+96.*seed)+0.11*cos(0.37*rate*t+27.*seed);
            let aperture=smoothstep(0.002,0.022,span);
            let twinkle=gw_boreal(uv, t, 0.315, 0.041, 0.29);
            result+=aperture*twinkle*(0.51+0.92*pulse);
            // Project the brass measurements into angular space so that they
            // remain circular at every window aspect ratio.
            let r=length(path);
            let mask=smoothstep(0.295,0.298,r);
            let ring=abs(r-0.2896);
            let mark=atan2(path.x,path.y);
            let tick=abs(fract(72.*mark/6.2831853+0.5)-0.5);
            let ruler=abs(fract(12.*mark/6.2831853+0.5)-0.5);
            let q=abs(path);
            let meridian=min(q.x,q.y);
            let reticle=1.-smoothstep(0.0001,0.00056,meridian);
            let ink=vec3<f32>(0.98,0.795,0.46);
            result*=1.-0.371*smoothstep(0.224,0.306,r);
            result=mix(result,vec3<f32>(0.008,0.013,0.031),mask);
            result+=ink*0.63*(1.-smoothstep(0.00021,0.00074,ring));
            result+=ink*0.311*exp(-641.*abs(r-0.303));
            if r<0.29 && ((tick<0.019 && r>0.285) || (ruler<0.006 && r>0.272)){result+=ink*0.71;}
            result+=ink*reticle*smoothstep(0.205,0.274,r)*(1.-mask)*0.712;
        }
        return result;
    }
    var rgb = sky + (1.0-dark)*pow(l,9.0)*vec3<f32>(0.42,0.24,0.08);
    if (h<0.0) {
        rgb=gw_below(ray,sun,dark,dusk,t);
    } else {
        let atmosphere=gw_windward(ray,sun,h,l,dusk,dark,t,sky);
        rgb=atmosphere.rgb;
        if h<0.131 {
            rgb=mix(gw_bank(ray,h,l,dusk,dark,t),rgb,smoothstep(0.,0.131,h));
        }
        // The moon follows the preview's Vana'diel clock.
        let centre = normalize(vec3<f32>(0.245,-0.421,1.0));
        let off = ray - centre;
        let radius = length(off);
        {
            let uv=vec2<f32>(off.x-0.245*off.z,off.y+0.421*off.z)/0.047;
            let disc=1.-smoothstep(0.96,1.0,length(uv));
            let projected=sqrt(max(0.,1.-dot(uv,uv)));
            let angle=u.slot_scale[32].x;
            let face=smoothstep(-0.1,0.1,sin(angle)*uv.x-cos(angle)*projected);
            let relief=0.218*gw_cloud(uv*4.8)+0.071*gw_noise(uv*26.1)-0.084;
            let corona=exp(-radius*radius*47.)*dark;
            rgb+=vec3<f32>(0.113,0.168,0.241)*corona*(1.-0.53*atmosphere.a);
            let haze=(0.77*dark+0.31*dusk)*(1.-0.716*atmosphere.a);
            return rgb+haze*vec3<f32>(1.,0.96,0.79)*(disc*face*(0.85+relief)+0.06*exp(-8.*radius));
        }
    }
    return rgb;
}
fn gw_dial(p:vec3<f32>,m:u32,normal:bool)->vec3<f32>{
    let base=16u+2u*((m-32u)/4u);
    let pivot=u.slot_scale[base];
    let axis=u.slot_scale[base+1u];
    var anchor=select(pivot.xyz,vec3<f32>(0.),normal);
    if base==30u && !normal {
        // The eighth axle has three mates, equidistant from the centre.
        // Their ten-leaf wheels share the angle, never the translation.
        anchor.x*=sign(p.x);
        anchor.z=-630.+(anchor.z+630.)*sign(p.z+630.);
    }
    let d=p-anchor;
    return anchor+pivot.w*d+axis.w*cross(axis.xyz,d)+(1.-pivot.w)*axis.xyz*dot(axis.xyz,d);
}
fn gw_gate_normal(n:vec3<f32>)->vec3<f32>{
    let a=u.night.y*0.396;
    return vec3<f32>(cos(a)*n.x-sin(a)*n.z,n.y,sin(a)*n.x+cos(a)*n.z);
}
fn gw_vessel(p:vec3<f32>)->vec3<f32>{
    let d=p.xz-vec2<f32>(0.,-630.);
    if length(d)<5. {return vec3<f32>(0.,-4.87,-630.);}
    let a=floor(atan2(d.x,d.y)*1.9098593)*0.52359877+0.2617994;
    return vec3<f32>(11.6*sin(a),-1.792,11.6*cos(a)-630.);
}
fn gw_wicket(p:vec3<f32>)->vec3<f32>{
    let a=u.slot_scale[50].z;
    return vec3<f32>(p.x,p.y*cos(a)+p.z*sin(a),p.z*cos(a)-p.y*sin(a));
}
// Local, counter-rotating screws. The pivot is in cutter space.
fn gw_propeller(p:vec3<f32>,st:vec2<f32>,direction:bool)->vec3<f32>{
    if abs(st.x+153.)>0.451 {return p;}
    let side=sign(st.y);
    let pivot=select(vec3<f32>(-6.824,-0.31,-73.+4.566*side),vec3<f32>(0.),direction);
    let a=side*(3.06*u.night.y+0.11*sin(0.571*u.night.y));
    let q=p-pivot;
    return pivot+vec3<f32>(q.x,cos(a)*q.y-sin(a)*q.z,sin(a)*q.y+cos(a)*q.z);
}
fn gw_orientation(n:vec3<f32>,colour:vec4<f32>,uv:vec2<f32>)->vec3<f32>{
    if uv.x== -166. && uv.y==8. {return gw_wicket(n);}
    let m=u32(round(colour.a*255.));
    if m==244u {return gw_gate_normal(n);}
    if (m>=32u && m<64u) {return gw_dial(n,m,true);}
    if (m>=64u && m<112u) {
        let a=u.night.w-32.;
        let local=gw_propeller(n,uv,true);
        return vec3<f32>(cos(a)*local.x-sin(a)*local.z,local.y,sin(a)*local.x+cos(a)*local.z);
    }
    return n;
}
fn gw_motion(p:vec3<f32>,colour:vec4<f32>,uv:vec2<f32>)->vec3<f32>{
    let m = u32(round(colour.a*255.));
    let t=u.night.y;
    var q=p;
    if abs(uv.x+177.) < 0.092 {
        // A pair of watch hands on the letter desk. Store the offset
        // relative to the spindle, so this works on any of the four desks.
        let minute=uv.y>0.;
        let offset=vec2<f32>(uv.x+177.,uv.y-select(-1.,1.,minute));
        let arc=u.slot_scale[43].w*select(6.2831853/1728.,6.2831853/144.,minute);
        let c=cos(arc);
        let s=sin(arc);
        let rot=vec2<f32>(c*offset.x+s*offset.y,c*offset.y-s*offset.x);
        return p+vec3<f32>(rot.x-offset.x,0.,rot.y-offset.y);
    }
    if uv.x< -160. && uv.x> -172. {
        if uv.y==8. {
            let hinge=vec3<f32>(0.,-2.336,-615.483);
            return hinge+gw_wicket(p-hinge);
        }
        let base=u.slot_scale[43];
        let pin=vec3<f32>(base.y,-5.290,base.z);
        let kind=round(uv.y);
        let a=select(select(-base.w*6.2831853/1728.,-base.w*6.2831853/144.,kind>1.5),0.123*sin(t*3.813),kind>2.5);
        let mid=pin+vec3<f32>(0.,select(0.,0.568,kind>2.5),0.);
        let x=vec3<f32>(0.8823329,0.,-0.4706259);
        let y=vec3<f32>(0.,-1.,0.);
        let dx=dot(p-mid,x);
        let dy=dot(p-mid,y);
        return p+x*(cos(a)*dx+sin(a)*dy-dx)+y*(cos(a)*dy-sin(a)*dx-dy);
    }
    if (m>=32u && m<64u) {return gw_dial(p,m,false);}
    if (m>=64u && m<112u) {
        let a=u.night.w-32.;
        let axis=vec3<f32>(cos(a),0.,sin(a));
        let beam=vec3<f32>(-sin(a),0.,cos(a));
        let h=4.+9.*(1.-cos(a))+4.*sin(a)+6.*sin(a)*sin(a)+0.31*sin(0.79*t);
        let centre=vec3<f32>(73.*sin(a),-h,-73.*cos(a));
        let flying=gw_propeller(p,uv,false);
        return centre+axis*flying.x+beam*(flying.z+73.)+vec3<f32>(0.,flying.y,0.);
    }
    if m==129u || m==130u {
        let o=u.slot_scale[48u+m-129u].xyz;
        let d=q-o;
        let time=t*1.371+f32(m)*4.17;
        let a=0.762*sin(time+0.81*sin(time*2.17));
        let dip=0.024*pow(max(0.,sin(time*0.86)),7.);
        return o+vec3<f32>(d.x*cos(a)-d.z*sin(a),d.y+dip,d.x*sin(a)+d.z*cos(a));
    }
    if (m>=132u && m<192u) {
        let id=f32((m-132u)/3u);
        let a=0.18*id+0.093*t;
        let radius=18.+id*1.87;
        let centre=vec3<f32>(radius*cos(a),-8.-id*0.74-2.*sin(t*0.47+id),radius*sin(a));
        let beat=smoothstep(0.061,0.843,sin(t*0.781+id*2.849));
        let flap=beat*sin((8.523+0.832*sin(id))*t+id*2.91-max(0.,abs(p.x)-0.38)*1.87);
        let wing=select(0.,1.,(m-132u)%3u!=0u);
        let bank=0.211+0.216*sin(t*0.614+id);
        let reach=wing*max(0.,abs(p.x)-0.062);
        let xx=p.x-sign(p.x)*reach*(1.-cos(flap*0.771));
        let primary=max(0.,abs(p.x)-0.337)*wing;
        let flex=0.277*primary*beat*cos((8.523+0.832*sin(id))*t+id*2.91-0.772);
        let yy=p.y+0.201-sin(flap*0.771)*reach+flex;
        let turned=cos(bank)*xx+sin(bank)*yy;
        let local=vec3<f32>(turned,cos(bank)*yy-sin(bank)*xx,p.z+66.);
        return centre+vec3<f32>(cos(a)*local.x-sin(a)*local.z,local.y,sin(a)*local.x+cos(a)*local.z);
    }
    // Leaves, tufts, petals and trailing ivy stay anchored to their authored surfaces.
    if m==121u && colour.b<0.72{ let k=uv.y*uv.y; q.x+=k*0.083*sin(1.91*t+1.91*p.y+p.x+p.z);q.z+=k*0.032*cos(t*1.31+2.48*p.x+p.y); }
    if m==253u{
        // A loose figure eight and a faster wing beat. UV.y is signed
        // distance to the joint. Turn round the root, keeping the tips aligned.
        let a=uv.x+0.961*t;
        let lift=0.31+0.824*sin(39.11*t+6.2*sin(a*2.33)+uv.x*13.);
        let drift=vec3<f32>(sin(a)*0.971+0.39*cos(a*2.3),-0.261*cos(a*2.+1.)-0.107*cos(t*5.3),cos(a*2.)*0.536);
        q.x-=uv.y*(1.-cos(lift));
        q.y-=abs(uv.y)*sin(lift);
        return q+drift;
    }
    if m==254u{
        let a=fract(uv.x+t*(0.107+0.069*fract(uv.x*8.31)));
        let v=t+uv.x*42.851;
        let drift=vec3<f32>(0.31*sin(v*1.987)+a*1.217, -uv.y*(1.-a)+0.106*sin(v*3.196),0.724*sin(v*1.144));
        return q+drift;
    }
    if m==249u && p.z> -300.{
        let a=uv.x*56.+t*uv.y;
        return q+vec3<f32>(0.66*cos(a),0.257*sin(a*1.531)+0.07*cos(a*1.349),0.531*cos(a*0.724));
    }
    if m==244u {
        let centre=gw_vessel(p);
        return centre+gw_gate_normal(p-centre);
    }
    if m==246u {
        let seed=uv.x;
        // The old quiet spiral and thread, still moving down during the Turning.
        if seed>=23. {
            let phase=u.slot_scale[32].y;
            let a=fract(phase*0.1247+fract(seed));
            let angle=seed*7.113+2.47*a+0.129*t;
            let basin=abs(a-0.5)*2.;
            let rad=2.019-1.792*pow(1.-basin,1.419)+0.182*sin(a*9.71+seed*19.);
            return p+vec3<f32>(rad*cos(angle),6.541*(a-0.5),rad*sin(angle));
        }
        if seed>=21. {
            // Fine continuous stream, broken by a few tiny motes bouncing at the foot.
            let f=fract(seed);
            let step=fract(f+u.slot_scale[32].y*(0.2971+0.0081*sin(131.14*f)));
            let drop=pow(step,1.359);
            let rebound=max(0.,(drop-0.946)/0.054);
            let y=12.37-74.199*min(drop/0.946,1.)+rebound*(1.-rebound)*3.12;
            let a=f*734.29+2.26*drop+0.391*t;
            let r=(0.103+0.42*fract(f*29.723))*(0.48+drop)+rebound*2.516;
            return p+vec3<f32>(cos(a)*r,-y,sin(a)*r)*uv.y;
        }
        let thread=seed<1.;
        let rate=select(0.187+0.043*fract(19.*seed),0.231+0.007*cos(61.*seed),thread);
        let a=fract(seed+u.slot_scale[32].y*rate);
        let start=select(21.,12.51,thread);
        let y=start-(start+62.)*pow(a,1.179);
        let sway=clamp((abs(y)-3.)/19.,0.,1.);
        let spiral=vec2<f32>(sin(seed*14.+t*0.43),cos(seed*14.+t*0.43));
        let d=spiral*select(0.521+sway*(1.63+4.13*fract(seed*14.21)),0.244+0.151*sin(seed*32.+t*1.2),thread);
        return p+vec3<f32>(d.x,-y,d.y)*uv.y;
    }
    if (m==240u) {
        let a=u.slot_scale[34].y;
        let centre=vec3<f32>(-52.04,-4.89,-26.);
        let d=p-centre;
        return centre+vec3<f32>(d.x,d.y*cos(a)+d.z*sin(a),d.z*cos(a)-d.y*sin(a));
    }
    if m==251u && uv.x>20.{
        let age=fract(uv.x*0.81419+t*(0.71+0.331*cos(uv.x*31.)));
        let wiggle=0.086*age*sin(t*8.19+2.94*uv.x+age*7.17);
        return q+vec3<f32>(wiggle,-age*(0.687+0.461*fract(uv.x*5.362)),wiggle*0.38);
    }
    if m==247u && uv.x>1.81 {
        if uv.x>=3.95 {
            let surf=sin(uv.y*12.78-9.721*t+2.147*p.z)*sin(43.713*p.z+7.324*t+uv.y*5.7);
            let chop=cos(18.7*p.z-8.079*t-10.3*uv.y);
            q.y-=0.051*surf+0.033*chop;
            q.x+=0.055*chop;
        } else {
            let v=sqrt(max(0.,uv.y));
            let wav=sin((v-2.123*t)*8.329+18.21*p.z);
            q.x+=smoothstep(0.,0.719,v)*0.024*wav;
        }
    }
    if m==248u {
        let time=select(t,u.slot_scale[32].y,length(p.xz)<3.1);
        let age=fract(uv.x*10.517+time*(1.431+uv.x*1.04));
        let jitter=sin(165.3*uv.x);
        if length(p.xz)<3.1{
            let edge=normalize(p.xz);
            let shift=(edge*0.419+vec2<f32>(edge.y,-edge.x)*0.481*jitter)*age;
            q+=vec3<f32>(shift.x,-4.*age*(1.-age)*uv.y,shift.y);
        }else{
            q+=vec3<f32>(-0.35-0.26*jitter,-4.*(1.-age)*uv.y,0.34*jitter)*age;
        }
    }
    if m==250u {return p+u.slot_scale[35].xyz;}
    if m==242u {q.y+=0.018*cos(1.71*t+2.73*p.x+p.z);}
    if (m==227u && p.z> -300.) {
        q.x+=uv.y*0.052*sin(1.74*t+p.z+p.x*2.11);
        q.z+=uv.y*0.062*sin(1.29*t+p.x*1.72+p.y*2.59);
    }
    if m==131u && uv.y< -19. && uv.y > -29.{
        let k=uv.x;
        let rate=0.503+0.227*fract(k*2.323);
        let age=1.-fract(k+t*rate);
        let spin=age*(1.541+0.97*sin(k*56.14))+23.79*k;
        let contact=age*age;
        let r=(0.062+0.347*fract(k*48.71))*contact;
        let x=cos(spin)*r+0.025*contact;
        let z=sin(spin)*r;
        return q+vec3<f32>(x,0.922*contact,z);
    }
    if m==20u && uv.y>15.99 && uv.y<17.1{
        let w=uv.y-16.;
        let gust=0.131*sin(t*1.737+0.89*p.x)+0.046*cos(2.917*t+3.49*p.x+p.y);
        return q+w*w*vec3<f32>(0.23*gust,-abs(gust)*0.34,1.31*gust);
    }

    if (m==11u) { q.y+=0.12*sin(t*1.25); }
    if (m==28u || m==29u) {
        let sky=u.slot_scale[34].x;
        let origin=vec3<f32>(0.,-8.82,0.);
        let dais=vec3<f32>(0.,-11.56,0.);
        q=mix(p,dais+(p-origin)*(9.28/6.64),sky);
        q.y+=mix(0.115,0.188,sky)*sin(t*0.79);
    }
    if (m==30u || m==31u) {
        let pivot=u.slot_scale[33].xyz;
        let d=p-pivot;
        let a=t*0.149;
        return pivot+vec3<f32>(cos(a)*d.x-sin(a)*d.y,sin(a)*d.x+cos(a)*d.y,d.z);
    }
    if m==6u && uv.x < -16. {
        let wind=sin(t*4.53+3.1*p.x)+0.436*sin(t*10.79+2.76*p.z);
        q.x+=0.0091*wind*uv.y*uv.y;
        q.z+=0.0053*sin(t*4.79+p.z)*uv.y*uv.y;
        q.y+=0.0068*(sin(8.41*t+p.z)-0.71*wind)*uv.y;
    }
    if m==16u && uv.x>=202. && uv.x<=203. {
        let seed=uv.x-202.;
        let phase=615.18*seed;
        let drift=t*(0.174+0.326*fract(4.17*seed));
        let height=0.64*sin(phase+drift)+0.125*cos(2.13*drift+phase);
        let travel=vec3<f32>(0.294*sin(drift*0.782+phase),height,0.431*cos(drift+7.221*phase));
        var offset=vec3<f32>(0.);
        let k=u32(round(uv.y));
        if k<4u {
            let a=1.57079632679*f32(k);
            offset=vec3<f32>(cos(a),0.,sin(a));
        }else {offset.y=select(-1.,1.,k==5u);}
        let twinkle=0.5+0.5*sin(2.6*drift+phase);
        let near=smoothstep(0.66,1.786,length(p+travel-u.eye.xyz));
        let diameter=(0.0019+0.0048*pow(twinkle,2.96)+0.0021*fract(37.63*seed))*near;
        return p+travel+offset*(diameter-0.006);
    }
    if (m==16u) { q.y-=0.63*sin(0.38*t+p.x); q.x+=0.14*sin(p.z+t*0.81); }
    return q;
}
// With the original actors and palettes kept intact, tie their fill and
// separation light to the room. Avoid using the matte of the face mesh as
// a silhouette. A diagonal key and reflected floor light soften shadowed grey.
fn gw_person(i:VertexOut,rgb:vec3<f32>,n:vec3<f32>)->vec3<f32>{
    let hall=i.world.z< -300.;
    let viewer=normalize(u.eye.xyz-i.world);
    let normal=dot(n,viewer);
    let lit=clamp(dot(n,-u.sun.xyz),0.,1.);
    let low=clamp(0.543+0.451*n.y,0.,1.);
    let cheek=(i.piece&256u)!=0u;
    let weight=select(1.,0.16,cheek);
    let grazing=pow(clamp(1.-abs(normal),0.,1.),3.5)*weight*(1.-smoothstep(0.49,0.876,abs(n.y)));
    let l=dot(rgb,vec3<f32>(0.283,0.543,0.174));
    let open=clamp((1.-l)*(l+0.12)*2.47,0.,1.);
    let gold=vec3<f32>(0.844,0.596,0.311);
    let blue=vec3<f32>(0.186,0.613,1.);
    var colour=rgb;
    if hall {
        let sky=max(0.,dot(n,normalize(vec3<f32>(-0.861,-0.470,0.59))));
        let fall=normalize(vec3<f32>(0.,-6.824,-630.)-i.world);
        let glass=max(0.,dot(n,fall));
        let silvery=vec3<f32>(0.674,0.817,1.);
        let key=normalize(vec3<f32>(0.324,-0.679,-0.731));
        let cursor=pow(clamp(dot(n,key),0.,1.),3.1);
        let lantern=exp(-0.291*abs(length(i.world.xz+vec2<f32>(0.,630.))-14.42));
        let glint=lantern*gold*(cursor*0.114+0.037*low);
        let white=0.916+0.079*lit+0.051*glass;
        let pool=0.21*low*low;
        let turn=u.slot_scale[32].w;
        let halo=blue*grazing*(0.117+0.14*sky+0.187*glass+0.131*turn);
        let silver=silvery*(0.048*sky+0.076*glass+0.081*pool+0.011);
        colour=rgb*white+(glint+halo+silver)*open;
        if cheek {colour=mix(colour,vec3<f32>(dot(colour,vec3<f32>(0.281,0.586,0.133)))*vec3<f32>(0.934,0.966,1.068),0.084);}
    } else {
        let sundown=u.night.x;
        let dark=u.night.z;
        let home=length(vec2<f32>(abs(i.world.x)-27.31,i.world.z+26.));
        let fire=1.-smoothstep(3.1,5.21,home);
        let approach=1.-smoothstep(0.,14.,length(i.world.xz));
        let key=mix(mix(vec3<f32>(1.,0.954,0.832),gold*1.231,sundown),blue*0.784,dark);
        let edge=key*grazing*(0.087+0.237*lit);
        let sand=gold*(0.046-0.037*dark+0.063*fire)*low;
        let fill=vec3<f32>(0.226,0.533,0.853)*(0.044+0.064*dark)*(1.-low);
        let rim=blue*approach*(0.083+0.13*grazing)*(0.5+dark*0.52);
        colour=rgb*(0.901+0.081*lit+0.021*dark)+(edge+fill+sand+rim)*open;
    }
    return clamp(colour,vec3<f32>(0.),vec3<f32>(1.));
}
fn gw_lamps(world:vec3<f32>,n:vec3<f32>)->vec3<f32>{
    var warm=0.0;
    var cool=0.0;
    for (var j=0u;j<12u;j++){
        let l=u.slot_scale[j];
        let to=l.xyz-world;
        let d=dot(to,to);
        if (d<l.w*l.w){
            let k=1.-sqrt(d)/abs(l.w);
            let power=k*k*(0.4+0.6*max(0.,dot(n,normalize(to))));
            if l.w>0. {warm+=power;}else{cool+=power;}
        }
    }
    return (warm*vec3<f32>(1.,0.52,0.17)*(0.94+0.06*sin(u.night.y*3.3))+cool*vec3<f32>(0.19,0.69,0.97))*(0.21+0.67*u.night.z+0.31*u.night.x);
}
fn gw_local_shadow(w:vec3<f32>,sun:vec3<f32>,hall:bool)->f32{
    let origin=select(vec2<f32>(0.),vec2<f32>(0.,-630.),hall);
    let span=select(52.,86.,hall);
    let proj=(w.xz-origin+w.y*sun.xz/max(0.1,-sun.y))/span+0.5;
    if any(abs(proj-0.5)>vec2<f32>(0.497)){return 1.;}
    let pixel=proj*1024.-0.5;
    let pos=vec2<i32>(floor(pixel))+vec2<i32>(select(0,1024,hall),768);
    let fractal=fract(pixel);
    var shadow=0.;
    for(var j= -1;j<=2;j++){
        for(var k= -1;k<=2;k++){
            let h=textureLoad(tex,pos+vec2<i32>(k,j),0);
            let height=select(h.r,h.g,!hall && u.night.x>0.5)*select(13.,24.,hall)-1.;
            let weight=max(vec2<f32>(0.),2.-abs(vec2<f32>(f32(k),f32(j))-fractal));
            shadow+=weight.x*weight.y*smoothstep(0.093,0.293,height+w.y);
        }
    }
    return 1.-shadow*(0.826/16.);
}
fn gw_sunlight(world:vec3<f32>,n:vec3<f32>,sun:vec3<f32>)->f32{
    if world.z< -300. {return gw_local_shadow(world+n*0.087,sun,true);}
    if (u.night.z>0.5 || abs(world.z)>61. || abs(world.x)>56. || world.y>0.16){return 1.;}
    let w=world+n*0.055;
    let proj=(w.xz+w.y*sun.xz/max(0.1,-sun.y))/130.+0.5;
    if any(abs(proj-0.5)>vec2<f32>(0.497)){return 1.;}
    let pixel=proj*2048.-0.5;
    let pos=vec2<i32>(floor(pixel));
    let f=fract(pixel);
    let evening=u.night.x>0.5;
    // Estimate the separation to the nearest screen. A handrail may cast a
    // narrow shadow onto its own seat. The boughs several yalms above the
    // same seat have a much broader penumbra.
    let centre=textureLoad(tex,pos,0);
    let sample_h=select(centre.b,centre.a,evening)*52.-1.;
    let shadow_edge=mix(0.553,0.938,smoothstep(0.082,5.145,sample_h+w.y));
    let bias=0.111+0.111*(1.-abs(dot(n,sun)));
    var lit=0.;
    var sum=0.;
    let steps=select(0,1,distance(w,u.eye.xyz)<54.);
    for(var j=-steps;j<=1+steps;j++){
        for(var k=-steps;k<=1+steps;k++){
            let h=textureLoad(tex,pos+vec2<i32>(k,j),0);
            let sampled=select(h.b,h.a,evening)*52.-1.;
            let delta=sampled+w.y;
            let offset=vec2<f32>(f32(k),f32(j))-f;
            let weight=exp(-dot(offset,offset)/(2.*shadow_edge*shadow_edge));
            lit+=weight*smoothstep(bias,bias+0.294,delta);
            sum+=weight;
        }
    }
    lit/=sum;
    var stone=1.;
    if u.slot_scale[34].x>0.5 && abs(w.x)<25. && abs(w.z)<25. {stone=gw_local_shadow(w,sun,false);}
    return min(stone,1.-lit*0.876);
}
// Material numbers 0–31 are looked up in the local client's art library.
// 32–47 are the original woven, pierced, and gilded designs of the village.
fn gw_surface(tile:u32,uv:vec2<f32>,lod:f32)->vec4<f32>{
    let x=select(tile%4u+select(0u,4u,tile<32u),tile%8u,tile>=48u);
    let y=select(select(tile/4u,4u+(tile-32u)/4u,tile>=32u),8u+(tile-48u)/8u,tile>=48u);
    let origin=vec2<f32>(f32(x),f32(y))*512.+16.;
    let sample=textureSampleLevel(tex,samp,(origin+fract(uv)*480.)/vec2<f32>(4096.,8192.),clamp(lod,0.,4.5));
    return vec4<f32>(max(vec3<f32>(0.),1.055*pow(sample.rgb,vec3<f32>(0.41667))-0.055),sample.a);
}
// In addition to the closest live sources, sample the light of the whole
// street. A low frequency field keeps the water and the underside of eaves
// lit by nearby windows on the airship as well as on foot.
fn gw_light_layer(st:vec2<f32>,j:u32)->vec3<f32>{
    let tile=30u+j/9u;
    let row=j%9u;
    let start=vec2<f32>(f32(row%3u),f32(row/3u));
    return gw_surface(tile,(st+start)/3.,0.).rgb;
}
fn gw_glow(p:vec3<f32>)->vec3<f32>{
    let uv=clamp(p.xz/128.+vec2<f32>(0.5),vec2<f32>(0.0034),vec2<f32>(0.9966));
    let h=clamp(1.-p.y,0.,16.99);
    let a=gw_light_layer(uv,u32(floor(h)));
    let b=gw_light_layer(uv,1u+u32(floor(h)));
    let field=mix(a,b,fract(h));
    let warm=field.x+field.z*u.weather.x;
    let cool=field.y;
    let edge=1.-smoothstep(59.,64.,max(abs(p.x),abs(p.z)));
    let fade=(1.-smoothstep(15.,18.,-p.y))*smoothstep(-12.,0.,-p.y);
    return (vec3<f32>(1.,0.544,0.224)*warm+vec3<f32>(0.22,0.61,1.)*cool)*edge*fade;
}
// Distance above the parent terrace, so rain-darkening and repair seams
// restart at the right course in each district of this stepped town.

// A recessed bay, in window-local coordinates. Trace the line of sight
// through the panes, curtain, fittings and back wall as the visitor passes.
// The room key is stable across frames, cuts and changes in the light.
fn gw_lodging(i:VertexOut,n:vec3<f32>,v:vec3<f32>,sun:f32,mip:f32,t:f32)->vec3<f32>{
    let st=i.uv;
    let seed=i.color.r;
    let night=u.night.z;
    let dusk=u.night.x;
    let occupied=smoothstep(0.168,0.261,seed);
    let rear=step(0.5,fract(seed*8.377));
    let lamp=(0.079+night*0.963+0.73*dusk)*occupied;
    let h=0.921+0.034*sin(t*2.019+seed*37.13)+0.025*sin(t*3.85+seed*41.18);
    let x=normalize(vec3<f32>(n.z,0.00001,-n.x));
    let normal_view=abs(dot(v,n));
    let slope=vec2<f32>(-dot(x,v),-v.y)/max(normal_view,0.13);
    let pt=st-0.5;
    let wall_hit=(vec2<f32>(1.211,0.967)-sign(slope)*pt)/max(abs(slope),vec2<f32>(0.002));
    let length0=min(1.473,min(wall_hit.x,wall_hit.y));
    let q=pt+length0*slope;
    let p=select(q,vec2<f32>(length0,q.y),wall_hit.x<min(1.473,wall_hit.y));
    let wood=gw_surface(59u,p*vec2<f32>(0.713,0.613),mip+0.347).rgb;
    let plaster=gw_surface(64u,p*0.419,mip-0.173).rgb;
    let edge=step(0.896,abs(p.y));
    let timber=1.-smoothstep(0.041,0.069,abs(fract(p.x*1.411+seed)-0.5));
    let wainscot=smoothstep(0.281,0.322,p.y);
    var back=mix(plaster,wood*0.719,max(edge,max(wainscot,timber)));
    let sky=vec3<f32>(0.764,0.859,0.916)+0.166*seed;
    let candle=vec3<f32>(1.,0.596,0.237);
    let tan=vec3<f32>(1.,0.794,0.498);
    let ambient=mix(sky*0.632,vec3<f32>(0.142,0.184,0.242),night+0.36*dusk);
    let distant=vec2<f32>(0.734*seed-0.293,-0.136);
    let halo=exp(-length(p-distant)*1.577);
    var room=back*(ambient+lamp*(0.561+1.596*halo)*tan);
    let shadow=vec3<f32>(0.08,0.056,0.03);
    let pane=pt+0.611*slope;
    if length0>0.638{
        // Dining table and a vase, or stacks of linen in a raised cabinet.
        let vase=pane-vec2<f32>(-0.411+seed*0.287,0.169);
        let vase_shape=length(vase*vec2<f32>(1.,0.841));
        let jug=vase_shape<0.086 || (abs(vase.x)<0.031 && vase.y<0. && vase.y> -0.156);
        let stack=(abs(pane.x-0.341)<0.166 && pane.y>0.138 && pane.y<0.253 && rear>0.5);
        if jug || stack || (pane.y>0.25 && pane.y<0.323 && abs(pane.x)<0.612) {
            room=shadow+vec3<f32>(0.069,0.059,0.038)*sun;
        }
        let lum=pane-distant;
        let line=1.-smoothstep(0.003,0.013,abs(lum.x));
        if lum.y< -0.095 {room=mix(room,shadow,line);}
        let wick=length(lum*vec2<f32>(1.,0.771));
        if wick<0.091 && lamp>0.167 {room=mix(tan,candle,wick*9.7)*1.756;}
        room+=candle*lamp*h*0.543*exp(-wick*3.97);
    }
    // Gathered linen, drawn to different heights on opposite sides.
    let veil=pt+slope*0.144;
    let crease=sin(veil.x*92.+0.471*veil.y+seed);
    let gap=0.162+0.233*seed+0.053*cos(veil.y*4.31-0.31)+0.031*rear;
    let pulled=smoothstep(gap,gap+0.021,abs(veil.x)+0.033*veil.y+0.031*rear);
    let cloth=mix(vec3<f32>(0.468,0.313,0.225),vec3<f32>(0.777,0.689,0.521),rear);
    room=mix(room,cloth*(0.659+0.23*crease)*(ambient+tan*lamp),0.86*pulled);
    let top=smoothstep(0.,0.163,min(st.y,1.-st.y));
    let reveal=smoothstep(0.001,0.077,min(st.x,1.-st.x));
    let reflectivity=0.071+0.249*pow(clamp(1.-normal_view,0.,1.),2.);
    let glimmer=gw_noise(v.xy*9.237+st*3.741);
    room=room*(0.563+0.437*top*reveal)+sky*reflectivity*(0.263+0.741*glimmer)*(1.-0.762*night);
    // Hand-leaded lozenges above the transom. The jambs are real geometry.
    let k=st*vec2<f32>(4.,4.227);
    let rhombus=min(abs(fract(k.x+k.y)-0.5),abs(fract(k.x-k.y)-0.5));
    let line=(1.-smoothstep(0.019,0.058,rhombus))*(1.-smoothstep(0.291,0.307,st.y));
    return mix(room,shadow+sun*vec3<f32>(0.069,0.093,0.117),line*0.846);
}
// Lapped slate. UV is in courses, scaled by the actual width of each hip.
// Salt in the laps, alternate half offset and missing chips along the toes.
fn gw_slates(uv:vec2<f32>,w:vec3<f32>,base:vec3<f32>,noise:f32,lod:f32)->vec3<f32>{
    let pitch=uv.y-128.;
    let sheet=vec2<f32>(uv.x+floor(pitch)*0.5,pitch);
    let st=fract(sheet);
    let chip=gw_hash(floor(sheet));
    let edge=min(st.x,1.-st.x);
    let damage=gw_noise(w.xz*25.84+1.623*w.y);
    let strake=st.y-0.058*abs(st.x-0.5)-0.051*smoothstep(0.579,0.89,damage);
    let seam=smoothstep(0.,0.037,strake)*smoothstep(0.006,0.031,edge);
    let bevel=0.129*exp(-38.*abs(edge-0.041))+0.115*exp(-32.*abs(strake-0.051));
    let diffuse=0.997+0.222*chip-0.254*st.y*st.y+noise*0.252;
    let oxide=gw_surface(71u,w.xz*0.129+0.018*noise,lod+0.721).rgb;
    let mottled=smoothstep(0.481,0.831,gw_noise(w.xz*0.73+w.y*0.192)+0.209*noise);
    let tile=base*diffuse*(0.653+seam*0.388+bevel);
    return mix(tile,oxide*0.79+tile*0.38,0.438*mottled);
}
fn gw_footing(w:vec3<f32>)->f32{
    let p=vec2<f32>(abs(w.x),w.z);
    var pad=3.;
    if p.y< -17. && p.x<15. {pad=0.;}
    if p.y>27. && p.x<18. {pad=9.;}
    if p.y>16. && p.x>=18. {pad=6.;}
    if p.y< -14. && p.x>=15. {pad=1.;}
    if p.x>35. && p.y< -14. {pad=2.-select(1.,0.,w.x<0.);}
    if p.y>70. {pad= -3.;}
    if w.z< -300. {pad=select(0.,3.46,length(w.xz+vec2<f32>(0.,630.))>24.3);}
    return -w.y-pad;
}

fn gw_ashlar(base:vec3<f32>,m:u32,p:vec2<f32>,w:vec3<f32>,n:vec3<f32>,mip:f32,noise:vec2<f32>,near:f32)->vec3<f32>{
    let salt=gw_surface(64u,p*vec2<f32>(0.462,-0.405)+0.0018*noise,mip+1.279);
    let weather=gw_surface(69u,p*vec2<f32>(0.197,-0.221),mip+0.081);
    let crease=gw_noise(p*vec2<f32>(1.418,0.407)+noise*0.38);
    let stain=clamp(2.41*salt.g-0.394,0.501,1.45);
    let luma=clamp(3.34*weather.g,0.463,1.371);
    let phase=gw_footing(w);
    let wet=1.-smoothstep(0.03,1.096,phase+0.269*(crease-0.41));
    var stone=base*(0.423+0.364*stain+0.228*luma+0.12*noise.y);
    let grass=gw_noise(w.xz*1.139+w.y*0.58+noise*0.247);
    let growth=0.57*grass+0.47*crease+0.25*noise.x+0.071*noise.y;
    let old=smoothstep(0.729,0.936,growth+0.074*wet);
    let streaks=gw_noise(p*vec2<f32>(7.31,0.49));
    let stain_tone=vec3<f32>(0.541,0.627,0.513)*(0.88+0.32*grass);
    stone*=1.026-0.102*streaks-0.193*wet+0.073*crease;
    let weathering=smoothstep(0.48,0.871,growth)*0.47+old*0.317;
    let cool=vec3<f32>(0.834,0.914,0.823);
    let salt_white=vec3<f32>(0.081,0.076,0.061)*smoothstep(0.612,0.866,streaks+0.52*noise.y)*near;
    stone=mix(stone,stone*mix(cool,stain_tone,wet),weathering);
    stone+=salt_white*0.587;
    if abs(n.y)<0.456 && m==1u {
        let y=phase*1.721+noise.x*0.013;
        let row=floor(y);
        let u=p.x*0.892+0.5*row+0.017*noise.y;
        let c=gw_hash(vec2<f32>(floor(u),row));
        let frac=vec2<f32>(fract(u),fract(y));
        let b=abs(frac-0.5);
        let mortar=min((0.5-b.y)*0.58,0.5-b.x);
        let dk=1.-smoothstep(0.001,0.013,mortar);
        let bevel=(1.-smoothstep(0.009,0.023,mortar))*sign(frac.y-0.5);
        stone*=(0.903+0.149*c)*(1.+near*(0.079*bevel-0.283*dk));
    }
    if m==4u {
        let shale=gw_surface(68u,p*vec2<f32>(0.381,-0.189),mip+0.98).rgb;
        stone*=0.711+shale*1.027;
    }
    return stone;
}
fn gw_alloy(base:vec3<f32>,p:vec2<f32>,mip:f32,noise:vec2<f32>,w:vec3<f32>)->vec3<f32>{
    let oxide=gw_surface(64u,p*vec2<f32>(0.628,0.756),mip+1.917).g;
    let water=gw_noise(p*vec2<f32>(2.247,0.671)+0.261*noise);
    let damage=gw_noise(p*vec2<f32>(2.96,7.44)+noise*0.551);
    let sea=1.-smoothstep(0.22,2.01,gw_footing(w));
    let patina=smoothstep(0.639,0.863,water*0.57+0.61*damage+0.137*noise.y+0.076*sea);
    let metal=base*(0.393+oxide*0.83+0.164*water+noise.y*0.147);
    let copper=vec3<f32>(0.151,0.308,0.268)*(0.83+0.534*damage);
    return mix(metal,copper,0.623*patina);
}
fn gw_boards(base:vec3<f32>,p:vec2<f32>,mip:f32,noise:vec2<f32>,n:vec3<f32>)->vec3<f32>{
    let up=abs(n.y)>0.56;
    let u=select(p,p.yx,up);
    let flute=gw_noise(u*vec2<f32>(18.57,1.87)+0.14*noise);
    let board=gw_surface(78u,u.yx*vec2<f32>(0.194,0.58),mip+1.42).rgb;
    let face=clamp(dot(board,vec3<f32>(0.31,0.521,0.169))*3.31,0.451,1.461);
    let grain=0.46+face*0.419+flute*0.21+noise.x*0.137;
    let oil=gw_noise(u*1.247);
    return base*grain+vec3<f32>(0.087,0.052,0.046)*smoothstep(0.606,0.881,flute*0.61+oil*0.539);
}

// A single circular window on the Green shares a sky with the Observatory.
// Looking through it from different sides reveals different parts of the
// curved horizon. Window dressing and the dial in front cast real silhouettes.
fn gw_borrowed_window(world:vec3<f32>,v:vec3<f32>,uv:vec2<f32>,n:vec3<f32>,t:f32)->vec3<f32>{
    let ray=-v;
    let east=vec3<f32>(0.882333,0.,-0.470626);
    let u0=dot(ray,east);
    let h= -ray.y;
    let shade=uv*2.-1.;
    let glass=gw_noise(world.xy*17.51);
    let yaw=vec2<f32>(u0, h)+shade*0.075;
    let perspective=length(vec2<f32>(yaw.x*0.978-0.193,yaw.y+1.067));
    let altitude=perspective-1.;
    let glint=gw_noise(yaw*94.+t*0.004);
    let frontal=pow(max(0.05,abs(dot(n,v))),2.);
    let c1=gw_cloud(yaw*4.376+vec2<f32>(t*0.006,0.));
    let c2=gw_cloud(yaw*vec2<f32>(15.814,32.58)+c1*1.762+vec2<f32>(t*0.0098,0.));
    let c3=gw_noise(yaw*36.+t*0.0012+3.84*c2);
    let storm=c1*0.313+c2*0.481+0.248*c3+0.074*glint;
    let land=gw_surface(77u,yaw*0.527+c1*0.118+0.674,1.24).rgb;
    let blue=vec3<f32>(0.043,0.214,0.421)+0.48*land;
    let rim=exp(-abs(altitude*6.63));
    let air=vec3<f32>(0.091,0.344,0.668)*pow(rim,1.93);
    let ocean=blue*(0.37+0.68*c1)*smoothstep(-1.03,-0.02,altitude)*0.809;
    let clouds=vec3<f32>(0.456,0.631,0.854)*smoothstep(0.417,0.749,storm)*smoothstep(-0.846,0.01,altitude);
    let far=vec3<f32>(0.016,0.019,0.037)+gw_backlight(ray,0.76)*0.826+gw_stars(yaw*61.,0.11,t)+land*0.081;
    let sun=vec2<f32>(-0.197,0.069)-yaw;
    let line=exp(-length(sun)*23.);
    let moon=vec3<f32>(1.,0.908,0.78)*(line*0.78+0.96*(1.-smoothstep(0.019,0.023,length(sun))));
    var pane=mix(ocean+clouds,far+moon,smoothstep(-0.024,0.034,altitude));
    pane+=air*(0.841+0.384*storm)+vec3<f32>(0.492,0.726,0.89)*exp(-abs(altitude)*84.);
    let scratch=smoothstep(0.876,0.938,glass)*0.319;
    pane+=vec3<f32>(0.233,0.476,0.627)*((1.-frontal)*0.213+scratch+0.057*glint);
    pane*=1.-0.391*smoothstep(0.861,0.993,length(shade));
    return pane;
}
fn blue_cast(pos:vec3<f32>,r:f32,a:f32,n:vec3<f32>,t:f32)->vec3<f32>{
    let h= -pos.y;
    let beam=exp(-abs(r-15.274)*0.861);
    let core=exp(-abs(r-2.637)*1.789);
    let motif=fract(12.*a/6.2831853);
    let crest=cos(6.283185*motif)*0.5+0.5;
    let spike=exp(-3.283*abs(motif-0.5));
    let needle=exp(-2.51*abs(h-5.476-3.41*crest));
    let hairline=exp(-12.5*abs(h-5.476-3.41*crest));
    let vein=pow(0.51+0.49*cos(24.*a+0.92*sin(t*0.611+h*2.7+12.*a)),3.4);
    let glint=exp(-2.81*abs(h-0.82))*(0.279+0.721*vein);
    let fan=(needle*0.133+hairline*0.287+0.211*spike*exp(-abs(h-8.)*0.713))*beam;
    return vec3<f32>(0.163,0.493,0.918)*(fan+0.74*glint*core);
}
// The dark joinery in the reading bays, the honey marble of the piers and
// the slate outside the brass circle take light from the same firmament.
fn gw_ferrule(pos:vec3<f32>,n:vec3<f32>,v:vec3<f32>,image:vec3<f32>,base:vec3<f32>,noise:vec2<f32>,t:f32,m:u32)->vec3<f32>{
    let origin=vec3<f32>(0.,0.,-630.);
    let at=pos-origin;
    let r=length(at.xz);
    let a=atan2(at.x,at.z);
    let sector=floor(a*1.90985932);
    let az=(sector+0.5)*0.52359878;
    let d=vec2<f32>(sin(az),cos(az));
    let face=clamp(dot(n,v),0.,1.);
    let rim=pow(1.-face,2.);
    let wave=0.848+0.091*sin(t*0.337+az*5.);
    let white=vec3<f32>(0.536,0.761,1.);
    let ice=vec3<f32>(0.209,0.482,0.962);
    let honey=vec3<f32>(1.,0.584,0.229);
    let sun=normalize(vec3<f32>(-0.86,-0.47,0.59));
    let ray=normalize(vec3<f32>(0.,-6.831,0.)-at);
    let level=0.71+0.29*max(0.,dot(ray,n));
    let sky=gw_backlight(normalize(vec3<f32>(n.x,-0.03+0.189*n.y,n.z)+0.16*sun),4.1);
    let quartz=vec3<f32>(d.x*16.26,-11.26,d.y*16.26);
    let axis=quartz-at;
    let reach=length(axis);
    let back=max(0.,dot(n,normalize(axis)));
    let shard_light=wave*(0.44+0.56*back)*exp(-0.342*reach);
    let eye=vec3<f32>(d.x*11.6,-2.153,d.y*11.6);
    let gate=exp(-0.941*length(at-eye))*(0.53+0.47*max(0.,dot(n,normalize(eye-at))));
    let crystal=(0.739*shard_light+0.529*gate);
    let rimlight=max(0.,dot(n,sun));
    let side=vec3<f32>(-1.,0.,-0.31);
    let loft=vec2<f32>(dot(at.xz,vec2<f32>(-0.866025,-0.5)),dot(at.xz,vec2<f32>(0.5,-0.866025)));
    let occult=smoothstep(15.31,18.41,loft.y);
    let out=exp(-0.43*abs(r-15.9));
    var colour=image;
    let hue=clamp((6.-pos.y)*0.079,0.,1.);
    let coolLight=sky*(0.057+0.087*rim+0.085*out)+ice*(0.14*rimlight+crystal+0.041*level);
    // Archive lamps do not depend on which nearby lights the client
    // reserved for characters. Stone next to the reading bays stays warm.
    let library=exp(-0.427*abs(abs(loft.x)-3.619)-0.247*abs(loft.y-27.4)-0.294*abs(at.y+5.34));
    let spiral=exp(-0.709*abs(abs(loft.x)-1.98)-0.571*abs(loft.y-19.17)-0.847*abs(at.y+2.871));
    let nook=exp(-0.53*abs(abs(at.x)-5.811)-0.36*abs(at.z-12.21)-0.517*abs(at.y+2.731));
    let amber=(1.148*library+0.617*spiral+0.691*nook)*(0.956+0.044*cos(at.z*2.3+t*1.97));
    let warmth=amber*honey;
    let fill=0.401+0.599*abs(n.y);
    let wood=m==14u || m==20u || m==255u;
    let metal=m==3u;
    let stone=m==1u || m==2u || m==4u;
    if stone || metal || wood {
        let metalColour=base*vec3<f32>(1.169,0.971,0.641);
        let bronze=select(white,metalColour,metal);
        let strength=select(0.798,0.38,wood);
        let dusk=(1.-0.391*occult);
        let bounce=0.267+0.531*clamp(dot(n,ray),0.,1.)+rim*0.17;
        colour*=vec3<f32>(0.997,1.034,1.116);
        colour+=coolLight*(0.172+0.67*base)*strength*dusk;
        colour+=warmth*(0.231+0.451*base)*bounce;
        colour+=mix(vec3<f32>(0.087,0.261,0.482),vec3<f32>(0.781,0.423,0.167),occult)*rim*(0.117+0.273*base)*hue;
        let pedestal=1.-smoothstep(3.1,4.3,r);
        let throat=1.-smoothstep(0.2,0.82,-pos.y);
        let star=max(0.,dot(reflect(-v,n),ray));
        let floor=(1.-smoothstep(0.018,0.049,abs(pos.y)))*(1.-pedestal);
        let hidden=mix(1.,0.098,floor);
        let foot=exp(-2.1*abs(r-2.191));
        let pulse=0.844+0.132*sin(t*1.214+4.*a);
        colour+=blue_cast(pos,r,a,n,t)*hidden*(0.217+0.67*base);
        colour+=white*hidden*(0.081*rimlight+0.059*pow(star,34.)+0.163*foot*pulse)*base;
        if metal {
            let refl=reflect(-v,n);
            let id=atan2(refl.x,refl.z);
            let windows=smoothstep(0.054,0.137,abs(fract(id*1.90986+0.5)-0.5));
            let brass=mix(vec3<f32>(0.477,0.307,0.126),vec3<f32>(1.,0.741,0.357),base.r);
            let horizon=gw_backlight(refl,3.71);
            let land=smoothstep(0.02,0.169,refl.y);
            let line=pow(max(0.,dot(refl,sun)),31.);
            let light=pow(max(0.,dot(refl,normalize(vec3<f32>(0.782,-0.446,-0.191)))),29.);
            let polish=(0.447+0.194*noise.x+0.237*noise.y+0.284*rim)*smoothstep(0.03,0.629,base.r);
            let corona=exp(-abs(refl.y-0.341)*5.51);
            let gilt=0.513*brass*(0.157+0.664*corona+0.411*land)+horizon*(0.347+0.28*windows);
            let lustre=vec3<f32>(0.816,0.886,1.)*(0.881*line+0.261*pow(star,13.))+honey*light;
            colour=colour*vec3<f32>(0.926,0.941,0.969)+(gilt+lustre)*polish*(0.271+0.451*hidden);
        }
    }else if m<240u && m!=16u && m!=21u && m!=5u && m!=6u && m!=18u {
        colour+=warmth*(0.042+0.411*image)+coolLight*(0.061+0.17*base)*(1.-0.68*occult);
    }
    return colour;
}
// The lower atlas quarter carries seamless, high resolution height in A.
// Keep the original DATs for colour. Use a local slope for the spark on a
// chipped arris, a scratch in brass or a change in the direction of fibres.
fn gw_grain(tile:u32,uv:vec2<f32>,level:f32)->vec3<f32>{
    let corner=vec2<f32>(f32(tile%4u),6.+f32(tile/4u))*1024.+10.;
    let st=corner+fract(uv)*1004.;
    let size=vec2<f32>(4096.,8192.);
    let lod=clamp(level,0.,3.68);
    let d=exp2(lod)*0.792;
    let c=textureSampleLevel(tex,samp,st/size,lod).a;
    let a=textureSampleLevel(tex,samp,(st+vec2<f32>(d,0.))/size,lod).a;
    let b=textureSampleLevel(tex,samp,(st+vec2<f32>(0.,d))/size,lod).a;
    return vec3<f32>(c-0.501,(a-c)/d,(b-c)/d);
}
// All joints and grain use the same texel as the height lookup. The
// sixteen pixel border is a wrapped continuation of the adjoining block.
fn gw_swatch(tile:u32,uv:vec2<f32>,mip:f32)->vec4<f32>{
    let quadrant=1u+tile/4u;
    let slot=vec2<f32>(f32(quadrant%2u),f32(quadrant/2u))*2048.;
    let o=slot+vec2<f32>(f32(tile%2u),f32((tile/2u)%2u))*1024.+16.;
    return textureSampleLevel(gw_pigment,samp,(o+fract(uv)*992.)/4096.,clamp(mip,0.,5.149));
}

fn gw_quarry(m:u32,world:vec3<f32>,n:vec3<f32>,v:vec3<f32>,sun:vec3<f32>,uv:vec2<f32>,mip:f32,c:vec3<f32>,detail:vec2<f32>)->vec4<f32>{
    let ax=abs(n);
    let top=ax.y>=max(ax.x,ax.z);
    let wall=ax.x>ax.z && !top;
    var tangent=select(vec3<f32>(1.,0.,0.),vec3<f32>(0.,0.,1.),wall);
    var bitangent=select(vec3<f32>(0.,-1.,0.),vec3<f32>(0.,0.,1.),top);
    var q=vec2<f32>(dot(world,tangent),dot(world,bitangent));
    let st=q;
    let step=gw_footing(world);
    let wet=1.-smoothstep(0.081,1.211,step+0.16*detail.y);
    let dapple=gw_noise(st*0.681+detail*0.18);
    let stains=gw_noise(st*vec2<f32>(3.61,0.63)+vec2<f32>(0.196,0.054)*detail);
    let patina=gw_noise(st*0.239+0.671*dapple);
    let nearby=1.-smoothstep(17.,55.,distance(world,u.eye.xyz));
    let road=m==13u;
    let tread=m==1u&&uv.x>70.97&&uv.x<74.03&&top;
    let elm=m==14u;
    let bark=elm&&uv.y< -92.;
    let roof=m==15u;
    let sod=m==7u;
    let flank=m==1u&&!top;
    var tile=3u;
    var scale=vec2<f32>(0.307);
    var strength=0.789;
    var lod=mip;
    if road {
        tile=0u;
        if world.x< -21. {
            let dir=tangent;
            tangent=dir*0.866+bitangent*0.5;
            bitangent=bitangent*0.866-dir*0.5;
            q=vec2<f32>(dot(world,tangent),dot(world,bitangent));
        }
        scale=vec2<f32>(0.209,0.223);
        strength=1.539;
    }else if elm {
        tile=select(2u,7u,bark);
        if !top {
            let swap=tangent;
            tangent=bitangent;
            bitangent=swap;
            q=q.yx;
        }
        scale=vec2<f32>(0.223,0.581);
        strength=0.698;
        if bark {
            q=vec2<f32>(uv.y+121.,uv.x);
            scale=vec2<f32>(0.481,0.286);
            lod=mip-3.;
            strength=1.337;
        }
    }else if sod {
        tile=1u;
        scale=vec2<f32>(0.278);
        strength=0.926;
    }else if roof {
        tile=5u;
        scale=vec2<f32>(0.357,0.266);
        strength=1.09;
        if uv.y>=127.99 {lod=mip-4.17;}
    }else if m==2u {
        tile=4u;
        scale=vec2<f32>(0.327);
        strength=0.713;
    }else if flank {
        tile=6u;
        scale=vec2<f32>(0.176,0.173);
        strength=1.433;
    }
    if tread {
        tile=3u;
        scale=vec2<f32>(0.526,0.441);
        lod=mip-3.613;
        strength=1.497;
    }
    let level=clamp(lod+log2(16.533*max(scale.x,scale.y))-0.577,0.,5.1);
    let dp=exp2(level)/992.;
    let place=q*scale;
    let sw=gw_swatch(tile,place,level);
    let du=gw_swatch(tile,place+vec2<f32>(dp,0.),level).a;
    let dv=gw_swatch(tile,place+vec2<f32>(0.,dp),level).a;
    let h=sw.a;
    let angle=normalize(n-(tangent*(du-h)+bitangent*(dv-h))*strength*1.719);
    let depth=(dot(angle,sun)-dot(n,sun))*1.184;
    let fill=dot(angle-n,vec3<f32>(0.688,-0.467,-0.31));
    let relief=clamp(1.+nearby*(depth+0.537*fill),0.57,1.351);
    let rim=pow(saturate(1.-abs(dot(v,angle))),3.);
    let shine=pow(max(0.,dot(normalize(v+sun),angle)),47.);
    var varnish=0.056*rim+0.144*shine;
    let strength2=0.911+0.202*patina;
    var base=c*sw.rgb*2.018;
    if tread {
        let width=abs(uv.x-select(71.5,73.5,uv.x>72.5));
        let edge=max(width,abs(uv.y-0.5));
        let chips=gw_swatch(0u,st*0.137+sw.ra*0.067,level+0.281);
        let joint=smoothstep(0.411,0.536,edge+0.063*(dapple-0.574)+0.02*(chips.a-0.471));
        let wear=0.286*gw_noise(st*2.114)+0.371*gw_noise(st*6.64)+0.44*h;
        let shell=0.18+0.78*sw.r+0.347*wear+0.273*chips.a+0.076*detail.x;
        let jade=mix(vec3<f32>(0.658,0.827,0.534),vec3<f32>(0.751,0.711,0.601),stains);
        base=c*(0.694+0.541*sw.rgb)*shell*mix(vec3<f32>(1.),jade,joint);
        base*=mix(vec3<f32>(1.076,1.013,0.976),vec3<f32>(0.817,0.913,1.132),0.16+0.643*patina);
        varnish*=0.63-0.36*joint;
    }else if road {
        let salt=gw_swatch(3u,st*0.264+detail*0.003,level+0.295);
        let warm=smoothstep(0.089,0.833,patina);
        let grit=(0.811+0.246*dapple)*(0.752+0.503*salt.r);
        base*=mix(vec3<f32>(0.887,0.961,1.082),vec3<f32>(1.096,1.027,0.936),warm)*grit;
        let moss=smoothstep(0.722,1.04,0.31*patina+0.486*dapple+0.181*stains+(0.56-h)*1.184);
        base=mix(base,base*vec3<f32>(0.627,0.824,0.612),moss);
        let sheen=smoothstep(0.44,0.717,0.67*dapple+0.47*patina);
        varnish*=0.331+0.61*sheen;
    }else if sod {
        let touched=gw_noise(st*1.767+0.327*detail);
        let wash=mix(vec3<f32>(0.192,0.328,0.278),vec3<f32>(0.656,0.649,0.293),patina);
        base=sw.rgb*vec3<f32>(0.973,1.148,1.13)*(0.759+0.477*dapple+0.133*stains);
        base=mix(base,wash*(0.361+sw.rgb),0.317+0.263*touched);
        base*=clamp(c*vec3<f32>(2.178,2.049,3.66),vec3<f32>(0.391),vec3<f32>(1.279));
        varnish*=0.04;
    }else if elm {
        base*=vec3<f32>(1.117,1.176,1.262)*(0.911+0.193*stains);
        varnish*=0.642;
        if bark {
            base=vec3<f32>(0.67,0.484,0.397)*(sw.rgb*0.811+0.174+detail.y*0.114);
            let moss=smoothstep(0.527,0.877,0.667*dapple+0.411*stains+0.371*wet);
            base=mix(base,base*vec3<f32>(0.622,0.979,0.681),moss);
            varnish*=0.071;
        }
    }else if roof {
        varnish=0.14*rim+0.213*shine;
        base*=0.933+0.191*dapple;
    }else{
        let stain=smoothstep(0.461,0.751,0.631*patina+0.71*stains+0.323*detail.x);
        let aged=smoothstep(0.592,0.943,dapple*0.521+stains*0.357+0.197*patina+0.21*detail.x);
        base*=vec3<f32>(0.959,0.966,0.991)*(0.988+0.074*dapple-0.074*stain);
        base=mix(base,base*vec3<f32>(0.62,0.752,0.584),aged*(0.147+0.721*wet));
        base*=1.-0.119*wet;
        if flank || m==2u {varnish*=0.184;}
    }
    return vec4<f32>(base*strength2*relief,varnish);
}
fn gw_figure(m:u32,pos:vec3<f32>,n:vec3<f32>,v:vec3<f32>,sun:vec3<f32>,col:vec3<f32>,dist:f32,lod:f32,base:vec3<f32>)->vec3<f32>{
    if dist>40. || (m>4u && m!=12u && m!=13u && m!=14u && m!=15u && m!=20u && m!=243u && m!=227u && m!=255u) {return col;}
    let hall=pos.z< -300.;
    let foot=hall && abs(pos.y)<0.062;
    let stone=m==1u||m==2u||m==4u||m==12u||m==13u;
    let bronze=m==3u||m==243u;
    let timber=m==14u;
    let an=abs(n);
    let side=an.x>an.z;
    let floor=an.y>max(an.x,an.z);
    let u=select(vec3<f32>(1.,0.,0.),vec3<f32>(0.,0.,1.),side && !floor);
    let up=select(vec3<f32>(0.,-1.,0.),vec3<f32>(0.,0.,1.),floor);
    let p=vec2<f32>(dot(pos,u),dot(pos,up));
    let t=vec2<f32>(-0.024,0.107);
    let arch=hall && (m==1u || m==2u);
    let dial=hall && length(pos.xz+vec2<f32>(0.,630.))<3.366 && pos.y< -0.129;
    var tile=0u;
    var scale=vec2<f32>(0.417);
    var strength=1.109;
    var light=1.111;
    if m==2u {tile=select(5u,7u,hall);scale=vec2<f32>(0.31);strength=1.036;}
    if m==4u {tile=select(4u,1u,hall);scale=select(vec2<f32>(0.43),vec2<f32>(0.213),foot);strength=select(1.438,0.479,foot);light=select(0.964,0.537,foot);}
    if m==12u||m==13u {tile=select(4u,7u,m==13u);scale=vec2<f32>(0.256);light=1.09;}
    if bronze {tile=2u;scale=vec2<f32>(0.672,0.744);strength=0.961;light=1.008;}
    if dial && bronze {strength=0.429;light=0.528;scale=vec2<f32>(1.137,1.026);}
    if timber {tile=3u;scale=vec2<f32>(0.366,0.684);strength=1.243;light=1.026;}
    if m==15u {tile=7u;scale=vec2<f32>(0.43);strength=0.953;light=0.706;}
    if m==20u || m==227u || m==255u {tile=6u;scale=vec2<f32>(0.684,0.756);strength=0.47;light=0.611;}
    let measure=lod+log2(16.733*max(scale.x,scale.y))-0.57;
    let uv=p*scale+t;
    let data=gw_grain(tile,uv,measure);
    let h=data.x;
    let raw_n=n-strength*(u*data.y+up*data.z);
    let normal=normalize(raw_n);
    let toward=normalize(vec3<f32>(0.219,-0.497,-0.912));
    let lit=dot(normal,sun)-dot(n,sun);
    let sideLit=dot(normal,toward)-dot(n,toward);
    let lintel=0.88*lit+0.42*sideLit;
    let grit=1.-smoothstep(16.,40.,dist);
    let shadow=clamp(1.+lintel*0.926+0.771*h*light,0.512,1.54);
    let ruby=clamp(dot(col,vec3<f32>(0.214,0.721,0.065)),0.051,0.87);
    var out=col*shadow;
    let specular=reflect(-v,normal);
    let rim=pow(max(0.,1.-abs(dot(v,normal))),2.79);
    if bronze {
        let val=smoothstep(0.07,0.671,base.r);
        let patina=(1.-smoothstep(-0.22,-0.064,h))*val;
        let glint=pow(max(0.,dot(specular,sun)),114.);
        let width=pow(max(0.,dot(specular,normalize(vec3<f32>(0.681,-0.149,-0.372)))),34.);
        let sheen=mix(vec3<f32>(0.563,0.861,1.),vec3<f32>(1.,0.753,0.41),select(0.84,0.,m==243u));
        out=mix(out,vec3<f32>(0.058,0.169,0.158)*(0.941+0.41*ruby),patina*select(0.65,0.161,dial));
        out+=sheen*(0.281*glint+0.098*width+0.047*rim)*val;
    }
    if timber {
        let oil=0.151*pow(max(0.,dot(specular,sun)),22.)+0.091*rim;
        let patina=smoothstep(0.067,0.251,h)*(0.539+0.467*ruby);
        out+=vec3<f32>(0.489,0.259,0.122)*(oil+0.137*patina);
        out*=vec3<f32>(1.093,0.938,0.823);
    }
    if stone {
        let cut=gw_grain(select(0u,1u,tile!=1u),p*0.124+0.026*h,measure-1.122);
        let vein=smoothstep(0.108,0.359,cut.x+0.111*h);
        let chip=(1.-smoothstep(-0.217,-0.061,h));
        let quarry=select(0.38,0.96,hall);
        let pearl=select(vec3<f32>(0.163,0.117,0.081),vec3<f32>(0.119,0.189,0.268),m==4u);
        out*=1.+cut.x*(0.391+0.18*quarry);
        out+=pearl*vein*quarry*(0.393+0.923*ruby);
        out*=1.-0.189*chip;
        out+=vec3<f32>(0.133,0.162,0.204)*rim*0.077;
        if arch {
            let bleach=smoothstep(4.32,6.269,-pos.y)*0.71+0.239;
            let limestone=vec3<f32>(1.277,1.084,0.976);
            out*=mix(vec3<f32>(1.028),limestone,bleach);
        }
    }
    return mix(col,out,grit);
}
// Pattern follows the length of the carpet over the treads and risers.
// Narrow repeats along the border, a quieter procession of stars in the pile.
fn gw_folio(st:vec2<f32>,mip:f32,n:vec3<f32>,v:vec3<f32>)->vec3<f32>{
    let pen=vec2<f32>(1056.,48.)+st*vec2<f32>(960.,640.);
    let inks=textureSampleLevel(tex,samp,pen/vec2<f32>(4096.,8192.),clamp(mip+0.327,0.,4.)).rg;
    let fibre=gw_grain(0u,st*vec2<f32>(0.91,0.669),mip+0.47);
    let grain=gw_noise(st*vec2<f32>(31.,81.));
    let fold=smoothstep(0.,0.081,abs(st.x-0.5));
    let rim=smoothstep(0.,0.079,min(min(st.x,1.-st.x),min(st.y,1.-st.y)));
    let golden=pow(max(0.,dot(reflect(-v,n),normalize(vec3<f32>(0.23,-0.94,0.89)))),11.);
    let page=vec3<f32>(0.822,0.678,0.476)*(0.992+0.146*fibre.x+0.056*grain);
    let umber=vec3<f32>(0.179,0.087,0.044);
    let rubra=vec3<f32>(0.552,0.137,0.063)+vec3<f32>(0.319,0.328,0.129)*golden;
    let text=mix(page,umber,clamp(pow(inks.r,0.76)*1.26,0.,1.));
    let cover=mix(text,rubra,clamp(pow(inks.g,0.694)*1.31,0.,1.));
    return cover*(0.716+0.284*fold)*(0.747+0.253*rim);
}
fn gw_runner(uv:vec2<f32>,mip:f32)->vec3<f32>{
    let across=abs(uv.x-0.5);
    let y=uv.y-190.;
    let w=clamp(exp2(mip)/540.,0.0008,0.013);
    let line=abs(across-0.395);
    let gold=vec3<f32>(0.819,0.594,0.296);
    let bone=vec3<f32>(0.818,0.732,0.551);
    let indigo=vec3<f32>(0.129,0.194,0.251);
    let merlot=vec3<f32>(0.467,0.172,0.149);
    let stitch=gw_grain(6u,vec2<f32>(uv.x*1.938,y*1.907),mip+1.901);
    let fibre=gw_noise(vec2<f32>(uv.x*7.11,y*3.77));
    var cloth=mix(merlot,vec3<f32>(0.264,0.091,0.102),fibre*0.71);
    cloth=mix(cloth,indigo,smoothstep(0.324-w,0.324+w,across));
    let cord=min(abs(line-0.052),abs(line-0.077));
    let narrow=min(abs(line-0.062),abs(line-0.097));
    cloth=mix(cloth,gold,1.-smoothstep(0.003,0.004+w,cord));
    cloth=mix(cloth,bone,0.726*(1.-smoothstep(0.001,0.002+w,narrow)));
    if line<0.051 {
        let p=vec2<f32>(line*8.65,abs(fract(7.*y)-0.5));
        let knot=abs(p.x+p.y-0.423);
        let flower=min(abs(p.y+0.352*p.x-0.091),abs(p.x+0.352*p.y-0.091));
        cloth=mix(cloth,gold,1.-smoothstep(0.024,0.037+w*8.,knot));
        cloth=mix(cloth,bone,(1.-smoothstep(0.016,0.032+w*5.,flower))*(1.-smoothstep(0.225,0.326,length(p))));
    }
    let p=vec2<f32>(across,abs(fract(y*2.)-0.5)*0.5);
    let a=atan2(p.y,p.x);
    let r=length(p);
    let medallion=0.136+0.069*cos(8.*a);
    let emblem=min(abs(r-medallion),abs(r-0.046));
    let corners=abs(abs(r-0.223)-0.007);
    let accent=(1.-smoothstep(0.002,0.009+w,min(emblem,corners)))*(1.-smoothstep(0.004,0.012,w));
    cloth=mix(cloth,gold,0.273*accent);
    let nap=0.93+0.48*stitch.x+0.138*stitch.y+fibre*0.118;
    let wear=1.-smoothstep(0.09,0.288,across+0.061*fibre);
    return cloth*nap+wear*vec3<f32>(0.048,0.037,0.034);
}
// The moon above the stair and the twelve plates around the oculus share
// a calendar, even when theatrical lighting is selected for a photograph.
fn gw_phase_plate(uv:vec2<f32>,mip:f32)->vec4<f32>{
    let gap=uv.x-188.;
    let digit=floor(0.5*gap+0.017);
    let q=vec2<f32>(gap-2.*digit,uv.y)*2.-1.;
    let live=u.slot_scale[32].x;
    let step=6.2831853/84.;
    if digit>=18. {
        let theta=(digit-18.)*step;
        let mark=1.-smoothstep(0.001,0.0024,1.-cos(live-theta));
        let glow=pow(max(0.,cos(live-theta)),33.);
        let tooth=mix(vec3<f32>(0.186,0.131,0.074),vec3<f32>(0.257,0.482,0.66),0.926*glow);
        return vec4<f32>(mix(tooth,vec3<f32>(1.537,1.161,0.62),mark),1.);
    }
    let theta=select(digit*7.*step,live,digit==12.);
    let projected=vec2<f32>(q.x,-q.y)/0.933;
    let radial=length(projected);
    let limb=1.-smoothstep(0.934,1.,radial);
    let z=sqrt(max(0.,1.-dot(projected,projected)));
    let p=vec3<f32>(projected,z);
    let l=clamp(p.x*sin(theta)-p.z*cos(theta),-1.,1.);
    let visible=smoothstep(-0.103,0.104,l);
    let rock=gw_swatch(11u,vec2<f32>(0.123,0.91)+projected*0.163,mip-1.617);
    let maria=gw_noise(projected*4.73+0.617)+0.17*gw_noise(projected*15.341);
    let crater=mix(0.719,1.022,smoothstep(0.291,0.748,maria));
    let limestone=vec3<f32>(0.947,0.916,0.787)*(0.66+0.771*rock.a)*crater;
    let slate=vec3<f32>(0.054,0.103,0.216)*(0.73+0.763*rock.g);
    let plate=mix(slate,limestone*(0.726+0.319*z),visible);
    let indication=pow(max(0.,cos(theta-live)),23.);
    let copper=mix(vec3<f32>(0.312,0.212,0.134),vec3<f32>(0.621,0.876,1.14),indication);
    let ring=exp(-48.326*abs(0.934-radial));
    return vec4<f32>(plate*limb+copper*(1.-limb)+vec3<f32>(0.821,0.963,1.)*ring*0.593,1.);
}
fn gw_material(vert:VertexOut, texel:vec4<f32>)->vec4<f32>{
    var i=vert;
    // A folded letter or two cups. This uniform is set only from the
    // current adventurer's snapshot, never from another actor's appearance.
    if i.uv.y>1439. {
        if abs(u.weather.z - 2.) > 0.25 {discard;}
        i.uv.y -= 1536.;
    } else if i.uv.y>927. {
        if abs(u.weather.z - 1.) > 0.25 {discard;}
        i.uv.y -= 1024.;
    }
    if i.uv.y>479. {
        if u.weather.w<0.5 {discard;}
        i.uv.y-=512.;
    }
    if i.uv.y>240. {
        if u.slot_scale[34].x<0.5 {discard;}
        i.uv.y-=256.;
    }
    let code=u32(round(i.color.a*255.0));
    if (i.world.z< -300.)!=(u.eye.z< -300.) {discard;}
    var m=code%64u;
    // Codes 96..111 carry the final 16 loom patterns with the ship's
    // transform. Authored UVs lock them in place during the circuit.
    if code>=96u && code<112u {m=code+128u;}
    if code>=112u && code<128u {m=code+200u;}
    if code>=128u && code<192u {m=31u;}
    if code>=192u {m=code;}
    if code>=32u && code<64u {m=code%4u+2u;}
    let dark=u.night.z;
    let t=u.night.y;
    let n=normalize(i.normal);
    let sun=-u.sun.xyz;
    let v=normalize(u.eye.xyz-i.world);
    let halfdir=normalize(sun+v);
    let bump=sqrt(texel.r)-0.47;
    if abs(i.uv.x+166.)<0.01 && abs(i.uv.y-8.)<0.01 {
        i.uv=vec2<f32>(i.world.x,i.world.y+0.391*i.world.z)*0.125;
    }
    let footprint=max(length(dpdx(i.uv)),length(dpdy(i.uv)));
    let mip=log2(max(footprint*480.,0.05));
    let grainy=sqrt(texel.g)-0.47;
    let ndl=max(0.,dot(n,sun));
    let rim=1.-abs(dot(v,n));
    let dist=distance(u.eye.xyz,i.world);
    if ((m==8u || m==19u || m==27u) && dist<select(0.88,2.14,(m==27u||i.uv.y>32.)&&i.uv.y<157.99)) {discard;}
    if m==15u && i.uv.x< -180. {
        return vec4<f32>(0.918*gw_borrowed_window(i.world,v,i.uv+vec2<f32>(182.,0.),n,t),1.);
    }
    let p=i.uv*8.;
    let hash=gw_hash(floor(p*4.));
    var base=i.color.rgb;
    var spec=0.035;
    var shine=vec3<f32>(0.);
    let fine=1.-smoothstep(15.,70.,dist);
    var rough=0.26;
    if m==230u && i.uv.y>146.99 && i.uv.y<148.01 && i.uv.x>=151.99 && i.uv.x<=157.01 {
        let code=floor((i.uv.x-151.99)*0.5);
        if abs(round(u.slot_scale[50].w)-code-1.)>0.25 {discard;}
        let q=vec2<f32>(i.uv.x-152.5-code*2.,i.uv.y-147.5)*2.;
        let radius=length(q);
        let az=atan2(q.x,q.y);
        let volume=0.79+0.163*sin(1.38*t);
        let tip=abs(fract(az*1.90986+0.5)-0.5);
        let outer=0.618+0.139*pow(1.-tip*2.,4.);
        let band=abs(radius-0.549);
        let bead=length(vec2<f32>(radius-0.714,tip*0.28));
        let glint=min(band-0.022,abs(radius-outer)-0.009);
        let spark=0.54*exp(-10.7*abs(radius-0.652))*(1.-smoothstep(0.02,0.112,tip));
        if min(glint,bead-0.013)>0. || radius>0.876 {discard;}
        let hot=pow(max(0.,cos(az*2.+t*1.03)),11.);
        let gold=vec3<f32>(1.,0.646,0.153);
        let pearl=vec3<f32>(0.801,1.202,1.816);
        let tint=mix(gold,pearl,0.23+0.632*hot);
        return vec4<f32>(tint*volume*(1.103+spark+0.119*hot),1.);
    }
    if m==230u && i.uv.y>103.99 && i.uv.y<105.01 && i.uv.x>=84.99 && i.uv.x<132.01 && i.world.z< -300. {
        let hour=floor((i.uv.x-84.99)*0.5);
        let q=vec2<f32>(i.uv.x-85.5-hour*2.,i.uv.y-104.5);
        let lozenge=abs(q.x*3.196)+abs(q.y*4.131);
        if lozenge>1.439 {discard;}
        let a=hour*0.2617994-u.slot_scale[43].w*(6.28318531/3456.);
        let lit=pow(max(0.,cos(a)),63.);
        let grey=vec3<f32>(0.266,0.353,0.416);
        let blue=vec3<f32>(0.031,0.094,0.182);
        let silver=mix(grey,vec3<f32>(1.841,1.69,1.23),lit);
        let bezel=mix(blue,vec3<f32>(0.712,0.499,0.283),smoothstep(1.071,1.28,lozenge));
        let enamel=mix(bezel,silver,1.-smoothstep(0.631,0.891,lozenge));
        return vec4<f32>(enamel+lit*vec3<f32>(0.096,0.194,0.246),1.);
    }
    if m==230u && i.uv.x>=187.93 && i.world.z< -300. {
        return gw_phase_plate(i.uv,mip);
    }
    if m==230u && i.uv.x>=-98.01 && i.uv.x<=-86.99 && i.world.z> -300. {
        // One wheel, six finishes. Local coordinates preserve the hand-
        // painted band through the shoulder and the narrower foot.
        let layer=floor((i.uv.x+98.013)*0.5);
        let st=vec2<f32>(i.uv.x+98.-layer*2.,i.uv.y);
        let q=vec2<f32>(sin(st.x*6.28318),cos(st.x*6.28318));
        let fleck=gw_noise(q*63.1+st.y*96.4);
        let craze=gw_noise(q*13.81+3.41*st.y);
        let spot=gw_noise(q*4.24+st.y*4.471);
        let ray=reflect(-v,n);
        let window=pow(max(0.,dot(ray,normalize(vec3<f32>(0.317,-0.273,0.812)))),24.);
        let flank=pow(max(0.,dot(ray,normalize(vec3<f32>(-0.297,-0.911,-0.626)))),33.);
        let thin=exp(-29.*abs(ray.y+0.329))*smoothstep(0.263,0.771,cos(4.066*ray.z+3.517*ray.x));
        let light=vec3<f32>(1.27,0.949,0.611);
        let pearl=vec3<f32>(0.761,0.929,1.17);
        let reflection=(0.174*thin+0.363*window+0.061*rim*rim)*pearl+0.203*flank*light;
        let pinholes=1.-0.271*smoothstep(0.783,0.949,fleck);
        if layer==1. {
            // The scored crust catches a little flour near the cuts.
            let seam=st.y*3.14159265;
            let hot=0.26+0.527*smoothstep(0.33,0.826,sin(seam));
            let dust=gw_noise(st*vec2<f32>(144.,83.));
            let seed=gw_noise(st*vec2<f32>(67.,54.));
            let baked=mix(vec3<f32>(0.573,0.214,0.07),base*1.183,hot+0.087*spot);
            let flour=smoothstep(0.681,0.893,0.54*dust+0.39*seed+0.163*spot);
            base=mix(baked,vec3<f32>(1.,0.873,0.627),flour)*(0.793+0.317*seed+0.11*dust);
            shine=base*0.161;
            spec=0.011;rough=0.233;
        } else if layer<3. {
            let offset=st.y+0.0093*(craze-0.5);
            let band=abs(offset-0.491);
            let t=vec2<f32>(fract(st.x*12.)-0.5,(offset-0.491)*3.714);
            let edge=abs(t.x)+0.927*abs(t.y);
            let tooth=length(t);
            let temper=1.-smoothstep(0.087,0.113,band);
            let line=1.-smoothstep(0.017,0.043,abs(edge-0.376));
            let stars=1.-smoothstep(0.081,0.107,abs(t.x*t.y)+0.23*(abs(t.x)+abs(t.y)));
            let border=1.-smoothstep(0.004,0.011,min(abs(band-0.115),abs(band-0.153)));
            let ink=select(vec3<f32>(0.052,0.247,0.382),vec3<f32>(0.073,0.191,0.269),layer==2.);
            let gold=vec3<f32>(0.956,0.737,0.374);
            let glaze=mix(vec3<f32>(0.173,0.492,0.578),vec3<f32>(0.987,0.911,0.741),stars+line*0.327);
            let field=mix(ink,glaze,0.93*max(stars,line));
            base=mix(base,field,temper);
            base=mix(base,gold,max(border,(1.-smoothstep(0.071,0.123,tooth))*temper));
            base*=pinholes*(0.839+0.201*spot+0.096*craze);
            shine=reflection*(0.784+0.33*craze)+0.193*base;
            if layer==2. {shine*=vec3<f32>(1.18,0.831,0.647);}
            spec=0.186;rough=0.067;
        }else if layer==4. {
            let blushed=mix(base,base*vec3<f32>(1.263,0.781,0.724),smoothstep(0.016,0.764,q.x-0.216*spot));
            let freckles=1.-smoothstep(0.084,0.157,fleck);
            base=blushed*(0.811+0.189*spot+0.106*craze);
            base=mix(base,vec3<f32>(0.309,0.129,0.034),freckles*0.894);
            base*=0.67+0.33*smoothstep(0.,0.287,st.y);
            shine=base*0.129+0.193*reflection;
            spec=0.006;rough=0.281;
        }else{
            let brew=layer==5.;
            base*=0.836+0.18*spot+0.083*craze;
            if brew{base*=vec3<f32>(1.076,0.847,0.604);}
            shine=reflection*select(0.741,1.141,brew)+0.138*base;
            spec=0.094;rough=0.097;
        }
    } else if m==230u && i.uv.x>=-104.01 && i.uv.x<=-102.99 {
        let q=i.uv+vec2<f32>(104.,0.);
        let wear=gw_noise(i.world.xy*12.064+i.world.z*10.132);
        let crack=gw_noise(i.world.xy*36.145+i.world.z*26.188);
        let edge=min(q,1.-q)*vec2<f32>(1.98,1.);
        let fire=vec3<f32>(-30.49,-1.86,-28.461);
        let height=fire.y-i.world.y;
        let ash=1.-smoothstep(0.021,0.085,min(edge.x,edge.y)+0.04*wear);
        let soot=smoothstep(-0.161,0.817,height+0.22*(wear-0.5)+0.087*crack);
        let intensity=0.67+0.331*gw_noise(vec2<f32>(t*6.1,i.world.z*1.241));
        let black=vec3<f32>(0.054,0.04,0.038);
        let coal=vec3<f32>(0.301,0.106,0.049)*(0.641+0.453*wear+0.121*crack);
        base*=mix(coal,black,soot)*(1.-0.583*ash);
        shine+=base*vec3<f32>(0.57,0.27,0.096)*intensity;
        spec=0.011;rough=0.161;
    } else if m==230u && i.uv.x>=-81.01 && i.uv.x<=-75.99 && i.world.z< -300. {
        if i.uv.x< -79.99 {
            let q=i.uv+vec2<f32>(81.,0.);
            let length=select(1.34,1.682,i.world.z< -649.);
            let timber=gw_swatch(2u,q*vec2<f32>(length,0.714),mip+1.);
            let shine_line=gw_noise(q*vec2<f32>(8.,81.)+0.12*timber.a);
            let plane=1.-smoothstep(0.422,0.5,abs(q.y-0.5));
            base=timber.rgb*vec3<f32>(0.882,0.557,0.429)*(0.736+0.237*shine_line+plane*0.21);
            spec=0.164; rough=0.213;
        } else {
            let q=i.uv+vec2<f32>(77.,0.);
            let w=vec2<f32>(2.131,1.);
            let edge=min(q,1.-q)*w;
            let hide=gw_grain(6u,q*w*0.931,mip+1.147);
            let flake=gw_noise(q*w*102.+0.88*hide.x);
            let scar=gw_noise(q*w*16.21+0.173*flake);
            let oils=gw_noise(q*w*5.1+0.347*scar);
            let warm=vec3<f32>(0.397,0.169,0.095);
            let worn=vec3<f32>(0.166,0.042,0.032);
            let ox=clamp(0.41*oils+0.481*scar+0.22*flake+0.331*hide.x,0.,1.);
            let dist=min(edge.x,edge.y);
            let grain=select(vec3<f32>(0.764,0.428,0.174),vec3<f32>(0.347,0.167,0.069),flake>0.717);
            let seam=1.-smoothstep(0.0012,0.0052,abs(dist-0.022));
            let trim=1.-smoothstep(0.0004,0.0034,min(abs(dist-0.071),abs(dist-0.059)));
            let pitch=select(q.x*w.x,q.y,edge.x<edge.y);
            let thread=step(0.34,fract(68.*pitch));
            let edgeColour=max(seam*thread,trim*0.837);
            let calico=mix(worn,warm,ox*ox)*(0.747+0.34*flake);
            let centre=1.-smoothstep(0.054,0.139,abs(q.x-0.5));
            base=mix(calico*(0.893+centre*0.141),grain,edgeColour);
            shine=0.17*base;
            spec=0.067; rough=0.136;
        }
    } else if m==230u && i.uv.x>= -95.01 && i.uv.x<= -91.99 {
        let field=i.uv.x< -93.48;
        let uv=i.uv+vec2<f32>(select(93.,95.,field),0.);
        let q=(uv-0.5)*vec2<f32>(0.819,1.);
        let corner=vec2<f32>(0.353,0.446)-abs(q);
        let edge=min(corner.x,corner.y);
        let jacquard=gw_grain(3u,q*0.433,mip-1.27);
        let wear=1.-smoothstep(-0.045,0.017,edge+jacquard.x*0.016);
        let eps=max(0.00073,footprint*0.678);
        let line=1.-smoothstep(0.0019,0.0029+eps,min(abs(edge),abs(edge-0.013)));
        let chip=length(corner-0.032);
        var tool=max(line,1.-smoothstep(0.003,0.0041+eps,abs(chip-0.032)));
        let r=length(q);
        let star=atan2(q.x,q.y);
        let petals=0.165+0.019*cos(star*8.);
        let shell=min(min(abs(r-0.203),abs(r-0.193)),abs(r-petals));
        tool=max(tool,1.-smoothstep(0.0023,0.0037+eps,shell));
        if field {
            let crest=gw_surface(35u,clamp(vec2<f32>(q.x*3.83,q.y*2.976)+vec2<f32>(0.5,0.454),vec2<f32>(0.128,0.114),vec2<f32>(0.872,0.791)),mip+0.829);
            tool=max(tool,smoothstep(0.168,0.679,crest.g)*(1.-smoothstep(0.114,0.148,r)));
        }else {
            let needle=min(abs(q.x)+abs(q.y)*0.16,abs(q.y)+abs(q.x)*0.24);
            let point=1.-smoothstep(0.028,0.029+eps,needle);
            let gilt=1.-smoothstep(0.0029,0.0042+eps,abs(r-0.088));
            let cut=select(0.427,0.946,q.x*q.y>0.);
            tool=max(tool,max(cut*point,gilt));
        }
        let swage=max(0.,1.-abs(q.x+0.319)*98.);
        let lamp=0.639+0.237*cos(q.x*9.5+q.y*6.56)+0.198*jacquard.y;
        let gold=vec3<f32>(0.957,0.676,0.294);
        base*=0.837+0.347*jacquard.x-0.233*swage+0.054*lamp;
        base=mix(base,vec3<f32>(0.461,0.24,0.114),0.531*wear);
        tool*=1.-smoothstep(0.007,0.026,footprint);
        base=mix(base,gold*(0.511+lamp*0.486),tool);
        shine=tool*gold*(0.119+0.257*lamp)+0.081*base;
        rough=0.187;
        spec=0.038+0.189*tool;
    } else if m==230u && i.uv.x>= -91.01 && i.uv.x<= -89.99 {
        let x=i.uv.x+91.;
        let y=i.uv.y;
        let paper=gw_grain(0u,vec2<f32>(0.388*x,0.074*y),mip-1.16);
        let edge=smoothstep(0.,0.168,min(y,1.-y));
        let layer=0.041*sin(471.2*y+paper.x)+0.072*cos(62.832*y+paper.x+0.18*x);
        let deckle=0.814+layer+0.191*paper.y+0.136*paper.x;
        base*=deckle*(0.584+0.438*edge);
        shine=vec3<f32>(0.162,0.079,0.024)*(0.789+0.917*paper.y);
        rough=0.182;
    } else if m==230u && i.uv.x>= -88.01 && i.uv.x<= -86.99 {
        let a=i.uv.x+88.;
        let s=i.uv.y;
        let polish=0.52+0.478*smoothstep(0.02,0.443,s);
        let fleck=gw_grain(1u,vec2<f32>(0.791*a,0.136*s),mip-0.27);
        let key=normalize(vec3<f32>(-0.179,-0.865,0.635)+v);
        let flash=pow(saturate(dot(key,n)),38.);
        let tint=vec3<f32>(1.,0.936,0.883);
        base*=polish*(0.926+0.128*fleck.x);
        shine=0.164*base+0.134*flash*polish*tint+0.058*tint*rim*rim;
        spec=0.223;
        rough=0.035;
    } else if m==230u && (i.uv.x>=-62.02 && i.uv.x<=-60.98) {
        let q=i.uv+vec2<f32>(62.,0.);
        let fibres=gw_grain(0u,q*vec2<f32>(0.36,0.218),mip-0.42);
        let strip=min(q,1.-q);
        let edge=min(strip.x*1.58,strip.y);
        let dust=gw_noise(351.*q);
        let linen=clamp(1.+0.233*fibres.x+0.153*(dust-0.5),0.443,1.3);
        let ox=1.-smoothstep(-0.073,0.066,edge+0.016*fibres.x);
        let paper=mix(vec3<f32>(0.849,0.727,0.544),vec3<f32>(0.313,0.171,0.093),ox);
        let rule=1.-smoothstep(0.002,0.006,min(abs(edge-0.026),abs(edge-0.044)));
        base*=mix(paper*linen,vec3<f32>(0.351,0.202,0.119),0.662*rule);
        shine+=0.103*base;
        rough=0.231;
    } else if m==230u && i.uv.x< -208. && i.world.z< -300. {
        // The rail was steamed to the slope. Follow the grain longitudinally.
        let q=i.uv+vec2<f32>(215.,0.);
        let wood=gw_swatch(2u,q,mip+0.421);
        let oil=gw_noise(q*vec2<f32>(4.11,11.67));
        let wear=smoothstep(0.101,0.226,abs(q.y))*smoothstep(0.051,0.761,oil);
        base=wood.rgb*mix(vec3<f32>(0.633,0.319,0.271),vec3<f32>(0.994,0.638,0.494),wear);
        shine=(0.051*rim*rim+0.009+0.094*wear*pow(max(0.,dot(n,halfdir)),9.))*vec3<f32>(0.863,0.568,0.317);
        spec=0.121;
        rough=0.053;
    } else if m==230u && i.uv.y>210. && i.world.z< -300. {
        base=gw_folio(i.uv-vec2<f32>(0.,211.),mip,n,v);
        shine=0.331*base;
        rough=0.11;
    } else if m==230u && i.uv.y>189. && i.world.z< -300. {
        base=gw_runner(i.uv,mip)*vec3<f32>(1.409,1.247,1.27);
        rough=0.27;
    } else if m>=192u && m<240u {
        let img=gw_surface(m-192u,i.uv,mip-select(0.58,1.47,m==227u));
        if img.a<0.43 {discard;}
        base*=img.rgb;
        if m==227u {
            // Silk. Thread highlights drop out below a pixel, leaving
            // the full silhouette and the pale silver embroidery.
            let turn=sin(i.uv.x*34.+t+i.world.y);
            let satin=smoothstep(0.19,0.79,img.g);
            let yarn=sin(6.2831853*dot(i.uv,vec2<f32>(137.,227.)));
            let warp=cos(6.2831853*i.uv.x*253.);
            let near=1.-smoothstep(0.00081,0.0023,footprint);
            let weft=(yarn*0.119+warp*0.094)*near;
            let silver=vec3<f32>(0.763,0.851,0.964);
            base*=select(1.25,1.024,i.world.z< -300.)+0.043*turn+weft;
            let skew=abs(dot(n,halfdir)+weft*0.38);
            shine+=silver*satin*(0.023+0.104*pow(saturate(skew),14.));
            spec=0.039+satin*0.198;
            rough=0.082;
        }
        if m==226u {base*=1.47;}
        if m==209u {base=base*vec3<f32>(1.86,2.34,1.74)+vec3<f32>(0.131,0.185,0.076);}
        if m==210u {base=base*1.48+vec3<f32>(0.23,0.14,0.22);}
        rough=0.27;
    }
    if m>=312u && m<328u {
        let ivy=code==121u && i.color.b<0.72;
        let pat=gw_surface(select(code-64u,66u,ivy),i.uv,mip-select(0.61,0.919,code==127u));
        if (code==121u && pat.a<0.462) {discard;}
        if code==127u {
            // Antique calf bindings. Only the tooling responds like foil.
            let tooling=smoothstep(0.263,0.641,pat.r)*smoothstep(0.089,0.256,pat.g);
            let foil=vec3<f32>(0.952,0.593,0.226);
            let glance=pow(max(0.,1.-abs(dot(n,v))),2.);
            let sky=pow(max(dot(reflect(-v,n),normalize(vec3<f32>(-0.526,-0.474,0.623))),0.),5.4);
            shine+=foil*tooling*(0.117+sky*0.266+glance*0.249);
            shine+=pat.rgb*vec3<f32>(0.076,0.127,0.149);
            spec=0.013+0.172*tooling;
        }
        base*=pat.rgb;
        if ivy{base=pat.rgb*vec3<f32>(1.54,1.731,1.344)+vec3<f32>(0.029,0.042,0.011);}
        rough=0.177;
    }
    if (m==27u) {
        let variant=floor(i.uv.y*0.5+0.015);
        let seed=fract(variant*0.77237);
        let yy=i.uv.y-2.*variant;
        let blossom=i.color.r>i.color.g;
        let bell=i.color.b>0.846 && i.color.r>0.887 && abs(i.color.g-i.color.r)<0.041;
        var tile=u32(seed*8.);
        if blossom {tile=8u+u32(seed*4.);}
        if bell {tile=12u+u32(seed*2.);}
        if variant>=79. {tile=u32(variant)-65u;}
        let pick=vec2<f32>(f32(tile%4u),f32(tile/4u));
        let uv=(pick*512.+vec2<f32>(i.uv.x*0.5+0.5,yy)*511.+0.5)/4096.;
        let swatch=textureSampleLevel(gw_pigment,samp,uv,clamp(mip-0.931,0.,4.75));
        if swatch.a<0.413 {discard;}
        let cloud=gw_noise(i.world.xz*1.143+i.world.y*1.5);
        let shade=0.647+cloud*0.272+0.248*yy+0.126*seed;
        let tint=select(vec3<f32>(1.91,1.188,1.44),vec3<f32>(0.643,0.697,0.685),blossom||bell);
        base=swatch.rgb*shade*(i.color.rgb*tint+0.386);
        let halo=pow(max(0.,-dot(sun,v)),5.)*max(0.,0.083+yy);
        shine=base*u.sun_color.rgb*(0.037+0.33*halo)*vec3<f32>(1.12,1.,0.53);
        rough=0.126;
        spec=0.016;
    }
    if (m==8u||m==19u)&&i.uv.y>=35.99&&i.uv.y<37.1{
        let v=gw_noise(i.world.xz*5.52+0.62*i.world.y);
        let cover=gw_noise(vec2<f32>(i.world.x*3.61+i.world.z*4.48,i.world.y*6.51));
        if (0.62*v+0.38*cover<0.166+0.177*(i.uv.y-36.)){discard;}
        base*=0.571+0.391*v+0.246*cover;
    }
    let exterior=i.world.z>= -300.;
    let crafted=exterior&&(m==1u||m==2u||m==4u||m==7u||m==13u||m==14u||m==15u);
    if code==66u && i.uv.x< -120. && i.uv.x> -127. {
        // Stitched fabric. Latitude is in hull space. The broad blue
        // stripe, lozenges and the silk's veins travel with the ship.
        let s=i.uv+vec2<f32>(124.,0.);
        let st=vec2<f32>(s.x*12.1,s.y*20.5);
        let a=abs(s.x);
        let courses=abs(fract(s.y*24.+0.5)-0.5);
        let ribs=abs(fract(s.x*3.5+0.5)-0.5);
        let scar=gw_noise(st*vec2<f32>(1.11,3.17));
        let folds=gw_noise(st*vec2<f32>(1.24,15.73)+scar*1.43);
        let bolt=gw_swatch(3u,st*vec2<f32>(0.434,0.323),mip+3.673);
        let pucker=0.913+0.091*scar+0.08*(folds-0.34)+0.084*(bolt.b-0.371);
        let belt=abs(fract(s.y*4.+0.5)-0.5);
        let margin=abs(belt-0.126);
        let end=a+0.041*cos(31.4159*s.y);
        let piece=max(1.-smoothstep(0.099,0.104,belt),smoothstep(0.781,0.79,end));
        let gems=abs(fract(st.x*0.91+0.5)-0.5)+4.134*abs(belt);
        let jewel=smoothstep(0.286,0.309,gems)*(1.-smoothstep(0.343,0.384,gems));
        let gold=max(max(1.-smoothstep(0.008,0.012,margin),1.-smoothstep(0.018,0.021,abs(0.756-end))),jewel);
        let line=1.-smoothstep(0.017,0.033,courses);
        let seam=1.-smoothstep(0.039,0.096,courses);
        let stitch=(1.-smoothstep(0.005,0.013,abs(courses-0.041)))*smoothstep(0.29,0.43,0.5+0.5*cos(st.x*109.));
        let parchment=vec3<f32>(0.941,0.863,0.679);
        let teal=vec3<f32>(0.067,0.278,0.327);
        let fabric=mix(parchment,teal,piece);
        let strong=mix(fabric,vec3<f32>(0.942,0.668,0.311),gold);
        base=strong*pucker*(1.-0.319*line-0.071*seam-0.174*exp(-ribs*54.))+0.079*stitch;
        rough=0.294;
        shine+=vec3<f32>(0.112,0.071,0.039)*gold+vec3<f32>(0.12,0.074,0.052)*rim*rim;
        spec=0.029+0.233*gold;
    }else if code>=64u && code<96u && crafted {
        // Put plank, paint and tarnish in the same local frame as the
        // deck. Reproject the sun for the corresponding specular lobe.
        let angle=u.night.w-32.;
        let a=cos(angle);
        let c=sin(angle);
        let y=4.+9.*(1.-a)+4.*c+6.*c*c+0.31*sin(0.79*t);
        let local=mat3x3<f32>(vec3<f32>(a,0.,-c),vec3<f32>(0.,1.,0.),vec3<f32>(c,0.,a));
        let point=local*(i.world-vec3<f32>(73.*c,-y,-73.*a))+vec3<f32>(0.,-6.,-73.);
        let surface=gw_quarry(m,point,local*n,local*v,local*sun,i.uv,mip,i.color.rgb,vec2<f32>(grainy,bump));
        base=surface.rgb;
        rough=0.139;
        spec=0.096;
        shine+=surface.a*(0.84+0.289*base)*u.sun_color.rgb;
        if abs(i.uv.x+83.5)<0.509 {
            let sew=abs(fract((i.uv.x+84.)*9.+0.5)-0.5);
            let trim=1.-smoothstep(0.001,0.044,sew);
            let linen=mix(vec3<f32>(0.91,0.799,0.612),vec3<f32>(0.09,0.329,0.414),select(0.,1.,m==15u));
            base=linen*(0.914+0.136*gw_noise(i.uv*31.117)-0.344*trim+0.039*grainy);
            shine*=0.261;
        }
    }else if crafted {
        let surface=gw_quarry(m,i.world,n,v,sun,i.uv,mip,i.color.rgb,vec2<f32>(grainy,bump));
        base=surface.rgb;
        rough=0.083;
        spec=0.018;
        shine+=surface.a*(0.81+0.389*base)*u.sun_color.rgb;
    }else if m==13u || m==1u || m==4u || m==15u || m==2u || m==14u || m==7u || m==12u || m==3u {
        var idx=0u;
        var scale=vec2<f32>(0.221);
        var norm=0.402;
        var amount=0.99;
        var sat=0.42;
        var contrast=1.36;
        if m==13u {
            if i.world.x< -21. {idx=1u;scale=vec2<f32>(0.142);norm=0.437;contrast=0.97;}
            if i.world.z>29. || i.world.z< -29. {idx=3u;scale=vec2<f32>(0.17);norm=0.456;contrast=0.86;}
            if i.world.x>13. {idx=9u;scale=vec2<f32>(0.26,0.14);norm=0.286;contrast=1.37;}
        } else if m==1u {idx=2u;scale=vec2<f32>(0.241);norm=0.305;amount=0.65;contrast=0.92;}
        else if m==2u {idx=3u;scale=vec2<f32>(0.13);norm=0.42;amount=0.74;}
        else if m==4u {idx=2u;scale=vec2<f32>(0.29);norm=0.266;amount=0.54;}
        else if m==3u {idx=20u;scale=vec2<f32>(0.74,0.42);norm=0.34;amount=0.27;contrast=0.81;}
        else if m==15u {idx=5u;scale=vec2<f32>(0.39,0.22);norm=0.36;contrast=1.73;spec=0.12;}
        else if m==14u {
            idx=6u;scale=vec2<f32>(0.69,0.33);norm=0.231;sat=0.39;contrast=1.52;
            if abs(n.y)>0.5 {idx=7u;scale=vec2<f32>(0.48);norm=0.26;contrast=1.09;}
        }
        else if m==7u {idx=14u;scale=vec2<f32>(0.39,0.197);norm=0.331;sat=0.563;contrast=0.87;}
        else if m==12u {idx=8u;scale=vec2<f32>(0.183);norm=0.372;sat=0.574;contrast=1.334;}
        let tiled=gw_surface(idx,p*scale*vec2<f32>(1.,-1.),mip+log2(8.*max(scale.x,scale.y))-0.49);
        let average=dot(tiled.rgb,vec3<f32>(0.29,0.59,0.12));
        let colour=mix(vec3<f32>(average),tiled.rgb,sat);
        let relief=clamp(1.+(colour/norm-1.)*contrast,vec3<f32>(0.21),vec3<f32>(1.46));
        base*=mix(vec3<f32>(1.),relief,amount);
        if m==7u||m==12u {
            let local=mat2x2<f32>(0.85,0.531,-0.531,0.85)*p;
            let mask=gw_noise(local*0.497+grainy*0.508);
            let stratum=gw_surface(select(26u,11u,m==7u),local*0.251,mip+0.266).rgb;
            let channel=dot(stratum,vec3<f32>(0.253,0.609,0.138));
            let marbled=clamp(channel*2.66,0.471,1.427);
            let roughness=0.719+0.491*gw_noise(p*0.177+3.41);
            if m==7u {
                let bracken=vec3<f32>(0.471,0.529,0.268)*(marbled+0.116);
                base=mix(base,bracken,0.192+0.417*mask);
                base*=roughness*vec3<f32>(0.977,1.067,1.);
            }else{
                let lichen=smoothstep(0.38,0.811,mask-0.281*n.y-0.11);
                let stone=base*roughness*(0.787+marbled*0.23);
                base=mix(stone,stone*vec3<f32>(0.916,1.207,0.74),lichen);
                base+=vec3<f32>(0.033,0.027,0.019)*smoothstep(0.62,0.79,mask+grainy*0.66);
            }
        }
        if m==13u {
            // The mortar is cut in world coordinates. Individual courses have
            // their own stone offsets, chipped edges and repaired flagstones.
            let local=select(p,vec2<f32>(0.87*p.x+0.5*p.y,-0.5*p.x+0.87*p.y),i.world.x< -21.);
            let st=local*vec2<f32>(0.98,1.62)+0.009*vec2<f32>(bump,grainy);
            let row=floor(st.y);
            let s=vec2<f32>(st.x+0.5*row,st.y);
            let stone=gw_hash(floor(s));
            let mortar=abs(fract(s)-0.5);
            let joint=min(0.5-mortar.x,(0.5-mortar.y)*0.63);
            let groove=1.-smoothstep(0.002,0.012,joint);
            let bevel=1.-smoothstep(0.013,0.027,joint);
            let side=select(1.,-1.,select(fract(s).y,fract(s).x,mortar.x>mortar.y)<0.5);
            base=base*(0.85+stone*0.23)*(1.+fine*(0.103*bevel*side-0.46*groove));
            let spot=gw_noise(p*0.39+grainy*0.37);
            let damp=gw_noise(p*0.128+bump*0.38);
            base*=0.96+0.12*spot-0.11*damp;
            base=mix(base,base*vec3<f32>(0.64,0.8,0.69),smoothstep(0.57,0.83,spot*damp+grainy*0.38));
            let moss=gw_noise(p*2.038+grainy*0.753);
            let lichen=gw_surface(65u,p*0.247,mip+0.371).rgb;
            let stonework=gw_surface(64u,p*0.648,mip+1.826).g;
            let wetness=0.41*spot+0.423*damp+0.219*moss+0.302*bevel;
            let erosion=smoothstep(0.683,1.01,wetness);
            let grass=base*(vec3<f32>(0.379,0.674,0.456)+lichen*0.329);
            base=mix(base,grass,erosion*0.642)*(0.651+0.491*stonework);
            base+=vec3<f32>(0.074,0.068,0.054)*smoothstep(0.624,0.857,moss)*fine;
        }
        rough=0.22;
    }
    if m==8u {base+=grainy*vec3<f32>(0.04,0.05,-0.02);}
    if(m==3u||m==15u) {
        spec=select(0.42,0.19,m==15u);
        shine+=vec3<f32>(0.15,0.105,0.06)*pow(rim,3.);
        if code<64u||code>=112u {base*=0.88+0.11*sin(dot(i.world,vec3<f32>(1.,5.,1.))+4.*grainy);}
    }

    if m==15u && i.uv.y>=127.99{
        base=gw_slates(i.uv,i.world,base,grainy,mip-3.913);
        shine*=0.154;
        rough=0.321;
        spec=0.103;
    }
    if exterior && m==3u{
        let forged=select(i.world,vec3<f32>(p.x,0.1*p.x,p.y),code==67u);
        base=gw_alloy(base,p,mip,vec2<f32>(bump,grainy),forged);
        spec=0.283;
        shine*=0.662;
    }
    if !crafted && m==14u {
        base=gw_boards(base,p,mip,vec2<f32>(bump,grainy),n);
        spec=0.053;
    }
    if !crafted && m==14u && i.uv.y< -92.{
        let uv=i.uv+vec2<f32>(0.,121.);
        let scar=gw_noise(uv*vec2<f32>(8.82,1.113));
        let twist=uv.x*1.716+0.161*scar+0.094*bump+0.041*grainy;
        let vein=abs(fract(twist)-0.5);
        let wear=gw_noise(vec2<f32>(twist*4.377,uv.y*2.383)+0.131*grainy);
        let wood=gw_surface(78u,uv.yx*vec2<f32>(0.34,0.049),mip-0.41).rgb;
        let face=0.34+0.24*scar+0.37*wear+0.204*bump+0.268*smoothstep(0.,0.13,vein);
        let age=smoothstep(0.577,0.814,gw_noise(i.world.xy*1.47+i.world.z)+0.213*grainy+0.131*scar);
        base=vec3<f32>(0.316,0.221,0.168)*face+wood*0.253;
        base=mix(base,base*vec3<f32>(0.49,0.577,0.618)+vec3<f32>(0.079,0.123,0.079),age);
        spec=0.026;
    }
    if m==12u {
        let pos=i.world;
        let bedding=pos.y+0.238*pos.z+0.117*pos.x;
        let pocket=gw_noise(pos.xz*0.841+0.322*pos.y);
        let line=abs(fract(bedding*0.663+0.164*pocket+0.068*grainy)-0.5);
        let split=(1.-smoothstep(0.,0.061,line))*(0.358+0.612*pocket);
        let fault=gw_noise(vec2<f32>(pos.x*1.771+pos.z*2.437,bedding*0.541)+0.183*grainy);
        let moss=smoothstep(0.48,0.84,pocket*0.77+0.48*fault-0.269*n.y);
        if exterior {
            let shelf=gw_swatch(11u,p*vec2<f32>(0.126,0.17)+vec2<f32>(grainy,bump)*0.0025,mip+0.902);
            let grey=dot(shelf.rgb,vec3<f32>(0.258,0.632,0.11));
            base=mix(base,i.color.rgb*(0.417+1.389*shelf.rgb+0.361*(shelf.a-0.47)),0.711);
            base*=0.881+0.219*grey;
        }
        base*=0.891+0.161*grainy+0.239*fault-split*0.272;
        base=mix(base,base*vec3<f32>(0.477,0.792,0.619)+vec3<f32>(0.051,0.066,0.021),moss);
    }
    if m==20u{
        let tex=select(i.uv*8.,vec2<f32>(i.uv.x,i.uv.y-16.),i.uv.y>15.);
        let weft=vec2<f32>(tex.x+grainy*0.004,tex.y+bump*0.004);
        let thread=(0.039*sin(weft.x*197.)+0.037*sin(weft.y*269.))*(1.-smoothstep(0.003,0.026,footprint));
        let dyed=gw_noise(weft*3.76);
        let age=gw_noise(weft*vec2<f32>(33.711,2.461));
        base*=0.884+0.146*dyed+0.139*age+thread;
        base+=vec3<f32>(0.032,0.02,0.012)*smoothstep(0.44,0.79,age+0.51*bump);
        // Tapestry and soft furnishings. Colours sink into the weave.
        if i.uv.x>=35.991 && i.uv.x<=41.019 && i.uv.y<1.1 {
            let tile=floor((i.uv.x-35.986)*0.5);
            let coord=i.uv-vec2<f32>(36.+2.*tile,0.);
            let ab=min(coord,1.-coord);
            let edge=min(ab.x,ab.y);
            let twist=coord-0.5;
            let needle=1.-smoothstep(0.001,0.011,min(abs(edge-0.058),abs(edge-0.081)));
            let silk=vec3<f32>(0.951,0.69,0.319);
            let stitch=smoothstep(0.027,0.069,abs(fract((coord.x+coord.y)*36.)-0.5));
            let field=select(0.58,0.739,tile==0.);
            let a=twist/field+0.5;
            let clamp_mask=1.-smoothstep(0.443,0.5,max(abs(a.x-0.5),abs(a.y-0.5)));
            let warm=gw_surface(select(35u,36u,tile==0.),a,mip+0.31).rgb;
            let line=gw_surface(32u,vec2<f32>(coord.y*8.,coord.x*7.),mip+2.04).rgb;
            let border=1.-smoothstep(0.033,0.042,abs(coord.x-0.073));
            let hem=1.-smoothstep(0.041,0.061,abs(twist.y-0.411));
            let rosette=mix(base,warm*0.893+base*0.179,clamp_mask*0.843);
            let glint=0.493*needle*stitch;
            let curtain=mix(base,line*1.08,0.711*max(hem,border));
            base=mix(select(rosette,curtain,tile>=2.),silk,glint)*(0.931+thread*1.198);
            shine=base*(0.086+0.123*clamp(rim,0.,1.));
            spec=0.047;
        }
    }
    let daylight=gw_sunlight(i.world,n,sun);
    var lambert=u.ambient.rgb*(0.96-0.12*n.y)*(0.86+0.14*daylight)+u.sun_color.rgb*ndl*daylight;
    if exterior{
        let dusk=u.night.x;
        let up=clamp(-n.y,0.,1.);
        let side=0.69+0.31*abs(n.x);
        let warm=mix(vec3<f32>(1.091,1.024,0.936),vec3<f32>(1.054,1.031,1.019),dusk);
        let air=mix(vec3<f32>(0.881,0.909,1.003),vec3<f32>(0.941,0.879,0.994),dusk);
        let bounce=vec3<f32>(0.081,0.037,0.005)*side*(0.879+0.739*n.y);
        let reflected=mix(u.ambient.rgb*air+bounce,u.ambient.rgb*vec3<f32>(1.131,1.053,1.121),dark);
        let diff=0.926+0.267*up+0.061*max(0.,n.z);
        let diffuse=u.sun_color.rgb*mix(warm,vec3<f32>(0.86,0.964,1.021),dark);
        let graze=max(0.,dot(n,sun)+0.124)*0.919;
        lambert=reflected*diff*(0.836+0.164*daylight)+diffuse*graze*daylight;
    }
    var rgb = base*(1.0+rough*bump+grainy*0.13)*lambert;
    if m==27u || m==8u || m==19u {
        rgb=rgb*0.79+base*(0.07+0.087*abs(dot(n,v)))*(1.0-0.54*dark);
    }
    rgb += spec*daylight*u.sun_color.rgb*pow(max(0.0,dot(n,halfdir)),24.)+shine;
    if (m==1u || m==2u || m==13u) {
        let fleck=0.5+0.5*sin(23.*grainy+1.73*p.x+6.5*p.y);
        rgb*=(1.-0.082*smoothstep(0.84,1.,fleck)*fine);
    }
    if (m==4u && i.world.z< -300. && n.y< -0.9 && abs(i.world.y)<0.01){
        rgb=gw_meridian(i.world,v,t,grainy,bump,mip,daylight);
        let point=u.slot_scale[44];
        let distance_to_star=length(i.world.xz-point.xz);
        rgb+=vec3<f32>(0.11,0.31,0.54)*exp(-0.411*distance_to_star*distance_to_star)*point.w;
    }
    if dist<43. {rgb+=gw_lamps(i.world,n)*(0.267+base*0.437)*(1.-smoothstep(32.,43.,dist));}
    if abs(i.world.z)<64. && abs(i.world.x)<64. && i.world.y> -18. && i.world.y<12.{
        let bounce=gw_glow(i.world);
        let brightness=0.151+1.228*dark+0.473*u.night.x;
        let hotel=1.-smoothstep(4.32,6.417,length(vec2<f32>(abs(i.world.x)-27.26,i.world.z+26.)));
        rgb+=bounce*(0.33+base*0.83)*brightness*(1.-hotel*0.55);
    }
    // Shelter on the Green. Soft, directional spill and a little of the
    // blue world reflected in the floorboards. Confine both to this room.
    if distance(i.world,vec3<f32>(-10.,-4.72,-19.79))<5.172 {
        let h=i.world-vec3<f32>(-10.,-3.186,-19.79);
        let x=vec3<f32>(0.8823329,0.,-0.4706259);
        let f=vec3<f32>(0.4706259,0.,0.8823329);
        let room=vec3<f32>(dot(h,x),-h.y,dot(h,f));
        let inroom=(1.-smoothstep(3.36,3.518,abs(room.x)))*(1.-smoothstep(2.524,2.738,abs(room.z)))
           *(1.-smoothstep(3.216,3.383,room.y))*smoothstep(-0.187,-0.005,room.y);
        if inroom>0. {
            let pane=vec3<f32>(-0.759,1.84,-2.326)-room;
            let lamp=vec3<f32>(1.546,2.315,-0.51)-room;
            let desk=vec3<f32>(-2.58,2.461,0.915)-room;
            let localn=vec3<f32>(dot(n,x),-n.y,dot(n,f));
            let cold=exp(-0.237*dot(pane,pane))*(0.239+0.861*max(0.,dot(localn,normalize(pane))));
            let gold=exp(-0.255*dot(lamp,lamp))*(0.394+0.616*max(0.,dot(localn,normalize(lamp))));
            let rose=exp(-0.296*dot(desk,desk))*(0.34+0.674*max(0.,dot(localn,normalize(desk))));
            let ambient=vec3<f32>(0.023,0.012,0.008)+vec3<f32>(0.018,0.163,0.424)*cold;
            let bounce=vec3<f32>(0.463,0.249,0.061)*(gold+0.78*rose)*(0.96+0.014*cos(t*1.38));
            let under=length(vec2<f32>((room.x-1.846)*1.86,room.z+0.284));
            let shade=(1.-smoothstep(0.643,1.521,under))*(1.-smoothstep(0.,0.7,room.y));
            let reflected_axis=vec3<f32>(-0.759,-1.84,-2.326)-room;
            let to=vec3<f32>(dot(v,x),v.y,dot(v,f));
            let view=normalize(to+vec3<f32>(0.032*grainy,0.,0.023*bump));
            let gleam=pow(max(dot(view,normalize(reflected_axis)),0.),16.)*smoothstep(0.951,1.,localn.y);
            rgb=mix(rgb,rgb*(1.-0.432*shade)+(bounce+ambient)*(0.188+0.944*base)*(1.-shade*0.7)
                +vec3<f32>(0.061,0.131,0.181)*gleam*(0.831+0.43*grainy),inroom);
        }
    }
    if dist<22. && n.y < -0.78 {
        // Contact under the occupied soles, even where a passerby leaves
        // the field of the sun. No new geometry or painted blobs on the floor.
        var cover=0.;
        for(var j=56u;j<64u;j++){
            let f=u.slot_scale[j];
            if f.w<=0.{break;}
            let d=i.world-f.xyz;
            let d2=dot(d.xz,d.xz);
            if d2<1.7 && abs(d.y)<0.331 {
                let shadow=(0.387*exp(-d2*10.73)+0.161*exp(-d2*3.281))*(1.-smoothstep(0.131,0.331,abs(d.y)));
                cover=max(cover,shadow*f.w);
            }
        }
        rgb*=1.-cover*(1.-smoothstep(16.,21.61,dist));
        if distance(i.world,u.slot_scale[15].xyz)<3.57{
            var trail=0.;
            for(var j=51u;j<56u;j++){
                let step=u.slot_scale[j];
                if step.w<0.001{continue;}
                let delta=i.world-step.xyz;
                let d2=dot(delta.xz,delta.xz);
                // Set by a planted heel. The next tread must not glow through it.
                let mark=exp(-25.34*d2)*(1.-smoothstep(0.029,0.117,abs(delta.y)));
                trail=max(trail,mark*step.w);
            }
            let dots=i.world.xz*32.;
            let grain=gw_hash(floor(dots));
            let glint=(1.-smoothstep(0.043,0.339,length(fract(dots)-0.26-0.48*vec2<f32>(grain,gw_hash(floor(dots)+12.4)))))*smoothstep(0.79,0.981,grain);
            rgb+=vec3<f32>(0.731,0.923,1.)*trail*(0.255+0.84*glint*(0.66+0.31*sin(t*3.18+grain*112.3)));
        }
        for(var slot=0u;slot<9u;slot++){
            let j=select(12u+slot,34u+slot,slot>=4u);
            if u.slot_scale[j].w<0.5 {continue;}
            let d=i.world-u.slot_scale[j].xyz;
            let r2=dot(d.xz,d.xz);
            if r2<1.7 && abs(d.y)<0.22 {
                let falloff=exp(-3.1*r2)*(1.0-smoothstep(0.03,0.22,abs(d.y)));
                let invoke=smoothstep(0.73,1.39,u.slot_scale[j].w);
                let shimmer=0.158+0.229*invoke+0.031*cos(1.5*t+1.9*r2+f32(j));
                let dust=d.xz*28.;
                let mask=gw_hash(floor(dust));
                let glimmer=vec2<f32>(gw_hash(floor(dust)+12.4),gw_hash(floor(dust)-7.3));
                let spark=smoothstep(0.893,1.,mask)*max(0.,sin(t*2.4+mask*276.))*(1.-smoothstep(0.02,0.32,length(fract(dust)-0.19-0.62*glimmer)));
                rgb+=vec3<f32>(0.66,0.89,1.)*(shimmer+spark*(0.12+0.67*invoke))*falloff;
            }
        }
    }
    if m==31u {
        let feather=0.78-0.154*n.y+0.073*ndl;
        rgb=base*feather*mix(vec3<f32>(0.99,0.961,0.914),vec3<f32>(0.334,0.472,0.668),dark);
        rgb+=base*vec3<f32>(0.26,0.042,0.03)*u.night.x*(0.349+0.59*ndl);
    }
    if m==253u {
        if u.weather.y<0.5 || dist<0.94 {discard;}
        rgb=base*(0.924+0.073*cos(t*16.+i.uv.x));
    }
    if m==254u{
        let a=fract(i.uv.x+t*(0.107+0.069*fract(i.uv.x*8.31)));
        if a>0.971||dist<1.79{discard;}
        rgb=base*(0.774+0.221*sin(4.779*t+i.uv.x*8.57))*(1.-0.62*dark);
    }
    if m==249u && i.world.z< -300. && length(i.world.xz+vec2<f32>(0.,630.))>23.0 {
        let memory=u32(round(u.slot_scale[33].w));
        let seen=(memory & (1u<<min(11u,u32(round(i.uv.x)))))!=0u;
        let side=0.31+0.47*ndl+0.13*rim;
        let blue=mix(vec3<f32>(0.136,0.664,0.941),vec3<f32>(0.96,1.,1.),clamp(side,0.,1.));
        let gleam=0.891+0.144*sin(t*1.42+i.uv.x*0.53);
        rgb=select(vec3<f32>(0.543,0.363,0.229)*side,blue*gleam,seen);
        if i.uv.y>1.9 && i.uv.y<3.1 {
            let h=i.uv.y-2.;
            let hue=dot(n,vec3<f32>(0.611,0.578,0.641));
            let sheen=pow(max(0.,dot(reflect(-v,n),normalize(vec3<f32>(0.268,0.444,0.711)))),12.);
            let term=0.5+0.5*sin(21.47*hue+t*0.443);
            let halo=exp(-5.11*abs(h-0.443));
            let gold=mix(vec3<f32>(0.191,0.129,0.067),vec3<f32>(0.693,0.473,0.243),term);
            let sea=mix(vec3<f32>(0.068,0.196,0.576),vec3<f32>(0.236,0.737,0.96),0.51+0.39*hue);
            let jewel=sea*(0.93+0.127*term)+vec3<f32>(0.611,0.701,0.816)*(0.714*halo*term+0.451*h*h);
            rgb=select(gold*(0.514+0.37*h),jewel*gleam,seen)+vec3<f32>(0.713,0.724,0.746)*sheen;
        }
        if i.uv.x>28. {
            let d=i.uv-vec2<f32>(32.,46.);
            let az=atan2(d.y,d.x);
            let r=length(d);
            let sky=gw_backlight(reflect(-v,n),4.384);
            let relief=gw_noise(d*6.81+gw_noise(d*2.571))+0.437*gw_noise(d*17.113)+0.117*gw_noise(d*51.381);
            let trace=1.-smoothstep(0.013,0.081,abs(fract(relief*4.91)-0.5));
            let compass=1.-smoothstep(0.004,0.007,abs(fract(az*3.8197186)-0.5));
            let radii=1.-smoothstep(0.013,0.031,abs(fract(r*17.91)-0.5));
            let midnight=vec3<f32>(0.037,0.098,0.157);
            let coast=vec3<f32>(0.054,0.141,0.169)*(0.691*trace+0.61*relief);
            let arcs=vec3<f32>(0.213,0.106,0.049)*(0.53*radii+0.41*compass);
            // A single engraved plate. Separate hairline polygons used to
            // flicker against the glass at a grazing angle.
            let sector=az*1.90985932;
            let ray=abs(fract(sector+0.5)-0.5);
            let minute=abs(fract(sector*10.+0.5)-0.5);
            let endmark=select(0.961,0.916,ray<0.026);
            let tick=(1.-smoothstep(0.045,0.112,minute))*smoothstep(endmark,endmark+0.004,r);
            let orbit=min(abs(r-0.465),min(abs(r-0.716),min(abs(r-0.915),abs(r-0.956))));
            let engraving=1.-smoothstep(0.0014,0.0037,orbit);
            let lengthwise=select(0.786,0.648,cos(az*4.)>0.95);
            let blade=0.092*max(0.,1.-abs(r-0.889)/max(0.001,0.889-lengthwise));
            let star=(1.-smoothstep(blade,blade+0.009,ray))*smoothstep(lengthwise,lengthwise+0.012,r)*(1.-smoothstep(0.888,0.912,r));
            let brass=vec3<f32>(0.82,0.594,0.291)*(0.82+0.13*relief+0.14*rim);
            let bronze=brass*select(0.49,1.,sin(az*12.)>0.);
            let enamel=midnight+0.211*sky+0.58*arcs+0.79*coast;
            rgb=mix(mix(enamel,bronze,star),brass,max(engraving,tick));
        }else if i.uv.y>14. {
            let other=i.uv.y-16.;
            let linked=((memory & (1u<<min(11u,u32(floor(other)))))!=0u)&&seen;
            let at=fract(other)*2.041;
            let glint=pow(max(0.,cos(t*1.41-at*5.321+i.uv.x+floor(other)*3.26)),18.);
            rgb=select(vec3<f32>(0.476,0.313,0.127),vec3<f32>(0.371,0.791,0.987)+glint*vec3<f32>(0.421,0.396,0.561),linked);
        }

    }else if m==249u && i.world.z< -300. {
        let star=gw_vessel(i.world);
        let centre=u.slot_scale[44];
        let near=centre.w*(1.-smoothstep(0.12,1.63,distance(centre.xz,star.xz)));
        let lane=distance(i.world.xz,star.xz);
        let chase=pow(max(0.,cos(t*1.31-lane*1.21)),6.);
        let glint=0.317+0.067*cos(1.35*t+lane);
        let node=smoothstep(0.277,0.931,base.r);
        rgb=base*(glint+node*0.644+0.29*near+near*0.77*chase)+vec3<f32>(0.127,0.194,0.22)*near*node;
    }
    if m==249u && i.world.z> -300.{
        if dark+u.night.x<0.25 || dist<1.7{discard;}
        let a=i.uv.x*56.+t*i.uv.y;
        let pulse=0.5+0.5*sin(a*2.761);
        if pulse<0.24{discard;}
        rgb=base*(0.217+0.981*pulse)*(0.691+dark*0.417);
    }
    if u.weather.y>0.5 && i.world.z> -4.7 && i.world.z<9. && i.world.x>17. && i.world.x<44.{
        let at=vec3<f32>(i.world.x,-i.world.y,i.world.z);
        let lantern=vec3<f32>(clamp(at.x,19.91,25.38),4.267,2.558);
        let offset=vec3<f32>(at.xy,abs(at.z))-lantern;
        let gap=at-vec3<f32>(37.75,3.811,4.8);
        let light=0.138*exp(-0.287*dot(gap,gap))+0.173*exp(-0.742*dot(offset,offset));
        rgb+=vec3<f32>(0.43,0.734,0.891)*light*(0.217+dark+0.48*u.night.x);
    }
    if m==237u {
        let hot=pow(max(0.,max(base.b,base.r)-0.07),2.14);
        rgb=base*(0.71+0.28*daylight+0.29*dark)+vec3<f32>(0.222,0.297,0.421)*hot;
    }
    if m==235u{
        let needle=length((i.uv-vec2<f32>(0.5,0.356))*vec2<f32>(1.,1.16));
        rgb=base*(0.827+0.059*cos(t*1.62))+vec3<f32>(0.32,0.67,0.929)*exp(-42.*needle)*(0.63+0.36*sin(t*1.57));
    }
    if m==236u{
        let lit=u.weather.x>0.5||i.world.x<1.1;
        let silver=base.r;
        rgb=mix(vec3<f32>(0.056,0.078,0.105),vec3<f32>(0.337,0.404,0.469),silver);
        if lit{rgb=mix(vec3<f32>(0.844,0.41,0.091),vec3<f32>(1.,0.99,0.893),silver);}
    }
    if (m==232u || m==233u || m==234u) && i.world.z< -300. {
        rgb+=base*(0.337+0.051*cos(t*1.41+i.world.x*1.671));
    }
    if m==239u {rgb+=base*(0.29+0.48*dark);}
    if m==227u {rgb+=base*select(0.18+0.36*dark,0.313,i.world.z< -300.);}
    if m==231u && i.color.r<0.92 {rgb=gw_lodging(i,n,v,daylight,mip,t);}
    else if m==231u || m==228u {
        rgb+=base*base*vec3<f32>(1.16,0.91,0.71)*(0.28+0.96*dark+0.59*u.night.x);
    }
    if m==24u {rgb=select(vec3<f32>(0.14,0.16,0.22),vec3<f32>(1.,0.93,0.58),u.weather.x>0.5);}
    if m==25u {
        if u.weather.z<0.5 {discard;}
        rgb=select(vec3<f32>(0.14,0.6,1.),vec3<f32>(1.,0.64,0.17),u.weather.z>1.5);
    }
    if m==26u && u.weather.w<0.5 {discard;}
    if (m==5u || m==6u || m==16u || m==17u || m==18u) {
        let lit=base*(0.96+0.049*sin(t*1.7+i.world.z))+vec3<f32>(0.065);
        if i.world.z< -300. {rgb=lit;}
        else if m==5u {rgb=mix(rgb,base,0.11+dark*0.44);}
        else {rgb=mix(rgb,lit,0.39+0.53*dark+0.38*u.night.x);}
    }
    if (m==6u || m==17u || m==18u) && i.uv.x>72.9 && i.uv.x<74.1 {
        let st=i.uv-vec2<f32>(73.5,0.5);
        let p=st*vec2<f32>(1.,1.539);
        let seed=dot(i.world,vec3<f32>(3.467,1.91,-0.64));
        let glow=exp(-4.72*dot(p,p))*(0.814+0.1*sin(t*1.29+seed)+0.042*sin(t*6.154));
        let edge=smoothstep(0.319,0.483,abs(st.y));
        let rib=abs(fract(12.*st.x+0.073*sin(st.y*12.314+seed))-0.5);
        let grass=gw_noise(vec2<f32>(st.x*22.71,st.y*114.329)+7.626);
        let mica=0.132*gw_noise(p*7.673)+0.09*grass+0.063*smoothstep(0.16,0.43,rib);
        let tint=mix(base*vec3<f32>(0.577,0.401,0.286),base,0.66-0.491*edge+mica);
        let shine=mix(vec3<f32>(1.,0.622,0.298),vec3<f32>(1.,0.976,0.728),glow);
        let flame=0.11+0.56*glow;
        let shade=select(0.651+dark*0.372+u.night.x*0.185,1.,i.world.z< -300.);
        return vec4<f32>((tint+shine*flame)*shade,1.);
    }
    if m==16u && i.uv.x>=202. && i.uv.x<=203. {
        let seed=i.uv.x-202.;
        let tick=615.18*seed+t*(0.174+0.326*fract(4.17*seed))*2.6;
        let inc=0.51+0.47*sin(tick);
        return vec4<f32>(i.color.rgb*(0.404+inc*0.516)+0.456*pow(inc,7.),1.);
    }
    if m==16u && i.world.z< -300. {
        // There should be a little air around a visitor. A fleck near
        // the lens must never eclipse the distant planet.
        if dist<2.333 {discard;}
        let fleck=0.5+0.5*sin(i.world.x*8.389+i.world.z*18.731+t*2.319);
        let shine=pow(fleck,4.);
        let kind=0.5+0.5*cos(i.world.x*3.13+i.world.z*2.13);
        let dust=mix(vec3<f32>(0.487,0.672,0.947),vec3<f32>(0.998,0.812,0.478),kind);
        return vec4<f32>(dust*(0.579+0.351*fleck)+0.512*shine,1.);
    }
    if m==6u && i.uv.x < -16. {
        let w=clamp(i.uv.y,0.,1.);
        let wax=mix(vec3<f32>(0.418,0.557,0.992),vec3<f32>(1.31,1.079,0.549),smoothstep(0.04,0.214,w));
        let fire=mix(wax,vec3<f32>(1.,0.34,0.083),smoothstep(0.281,0.93,w));
        return vec4<f32>(fire,1.);
    }
    if (m==11u) {
        rgb=base*(0.63+0.37*ndl)+vec3<f32>(0.39,0.48,0.54)*(rim*rim+0.36+0.24*sin(i.world.y*3.+t+grainy));
    }
    if (m==11u && i.world.z< -300.) {
        let st=i.uv;
        let local=i.world+vec3<f32>(0.,-0.12*sin(t*1.25),630.);
        let lens=refract(-v,n,0.716);
        let far=local+1.78*lens;
        let uv=vec2<f32>(far.x+far.z*0.424,far.y+far.z*0.672);
        let alpha=clamp((st.y-0.421)*2.,-1.,1.);
        let depth=gw_cloud(uv*1.673+vec2<f32>(0.,0.139*t));
        let mote=gw_noise(uv*37.02+t*0.067);
        let crest=vec2<f32>(st.x*0.63,st.y);
        let fa=sin(6.09*crest.y+2.56*depth+2.19*far.y);
        let fb=sin(far.x*7.66+far.z*3.621+crest.y*3.827+0.87*depth);
        let plane=select(0.119,0.281,fa>fb);
        let flash=pow(max(0.,1.-abs(fa-fb)),6.);
        let width=0.126+0.441*depth+plane+0.146*flash;
        let light=exp(-23.1*pow(abs(st.y-0.563),2.));
        let grain=smoothstep(0.791,0.897,mote);
        let inner=vec3<f32>(0.286,0.473,0.962)*(width+0.29*grain+0.313*rim);
        let core=vec3<f32>(0.519,0.629,0.744)*light*width*(0.8+0.079*sin(1.512*t));
        rgb=inner+core+vec3<f32>(0.264,0.49,0.582)*(rim*rim+0.201*alpha*alpha+0.08*ndl);
    }
    if (m==28u) {
        let sky=u.slot_scale[34].x;
        let offset0=mix(vec3<f32>(0.,-8.82,0.),vec3<f32>(0.,-11.56,0.),sky);
        let q=(i.world-offset0-vec3<f32>(0.,mix(0.115,0.188,sky)*sin(t*0.79),0.))/mix(1.,9.28/6.64,sky);
        let axis=vec3<f32>(-0.075,1.,0.035);
        let offset=q-axis*q.y;
        let light=exp(-1.78*dot(offset-v*dot(offset,v),offset-v*dot(offset,v)));
        let b=refract(-v,n,0.74);
        let glint=gw_surface(25u,i.uv+0.17*b.xy+vec2<f32>(0.,t*0.013),mip).r;
        let haze=gw_noise((q.xz+q.y*0.24+b.xz*2.43)*3.8)+glint*0.93;
        let gleam=pow(abs(dot(n,halfdir)),17.);
        let pulse=0.918+0.082*cos(t*0.91);
        let cut=fract(q.x*0.43-q.z*0.12+q.y*0.55+b.x*0.86);
        let strata=0.052*smoothstep(0.62,0.77,cut)+0.027*step(0.62,fract(cut*3.+haze*0.43))+0.02*grainy;
        rgb=base*(0.44+0.21*ndl+0.12*haze+strata)*vec3<f32>(0.57,0.94,1.2);
        let depth=gw_noise(vec2<f32>(q.x*1.91+q.z+1.69*b.x,q.y*0.62+0.2*t+0.42*b.z));
        let facet=pow(1.-abs(2.*fract(depth*1.8+0.37*q.y+0.04*t)-1.),19.);
        let cloud=gw_cloud(0.71*(q.xz+q.y*0.34)+0.53*b.xz+vec2<f32>(0.04*t,0.12*t));
        // Pieces of the far wall seen through blue crystal. These are
        // internal reflections and have parallax as the player walks by.
        let far=q+1.741*b;
        var uv0=vec2<f32>(far.x+0.647*far.z,far.y*0.917-far.z*0.38)+b.xz*0.277;
        var plume=0.;
        var spark=0.;
        for(var k=0;k<3;k++){
            let coord=vec2<f32>(uv0.x+uv0.y*0.57735,uv0.y*1.1547);
            let diag=step(1.,fract(coord.x)+fract(coord.y));
            let slope=fract(coord.x)*0.58+fract(coord.y)*0.42;
            let panel=gw_hash(floor(coord)+vec2<f32>(0.715,0.315)*diag);
            let side=select(slope,1.-slope,diag>0.5);
            let radius=dot(far,vec3<f32>(panel,1.,1.-panel));
            let dotlight=pow(0.5+0.5*sin(5.7*panel+radius*0.771+0.151*t),6.);
            plume+=(panel*0.468+0.381*dotlight-0.281)*(0.179+side);
            spark+=dotlight*side*0.617;
            uv0=mat2x2<f32>(1.213,1.36,-1.36,1.213)*uv0+vec2<f32>(0.73,1.87);
        }
        rgb*=vec3<f32>(0.66,0.647,0.761)+plume*vec3<f32>(0.447,0.664,0.565);
        rgb+=vec3<f32>(0.071,0.267,0.472)*spark;
        rgb+=vec3<f32>(0.11,0.41,0.39)*(0.21*facet+smoothstep(0.4,0.88,cloud)*0.33);
        rgb+=vec3<f32>(0.19,0.041,0.28)*(1.-smoothstep(-2.4,0.6,q.y))*depth;
        // Just beneath the outer facets, a faint echo of the sky through
        // the Observatory. It is clearer in the dark. The physical form
        // remains that of the installed Empyreal Paradox crystal.
        let vaultRay=normalize(q*0.291+refract(-v,n,0.719)+vec3<f32>(0.22,-0.31,0.73));
        let cosmos=gw_backlight(vaultRay,clamp(mip+0.864,0.16,4.));
        let lining=dot(cosmos,vec3<f32>(0.37,0.449,0.181));
        let memory=smoothstep(0.14,0.581,lining);
        let silver=clamp(0.186+0.327*dark+0.091*cloud,0.,0.64);
        let mult=vec3<f32>(0.697,0.787,0.969)+vec3<f32>(0.363,0.646,0.43)*lining;
        rgb=mix(rgb,(rgb*mult+cosmos*vec3<f32>(0.323,0.323,0.247)),silver);
        let whisper=gw_charted(vaultRay,t,lining);
        rgb+=whisper*(0.287+0.496*dark+0.144*memory);
        // Reproject the fire at the heart through every visible face.
        // Previously a billboard cut into the downward-pointing facets.
        let radial=q-v*dot(q,v);
        let distance2=dot(radial,radial);
        let hearth=exp(-4.019*distance2);
        let glow=exp(-0.854*distance2);
        let fx=dot(radial,normalize(vec3<f32>(v.z,0.,-v.x)+vec3<f32>(0.001)));
        let star=exp(-47.*abs(fx)-3.71*abs(radial.y))+exp(-46.*abs(radial.y)-4.61*abs(fx));
        rgb+=vec3<f32>(0.263,0.399,0.438)*light*pulse*exp(-0.32*q.y*q.y);
        rgb+=vec3<f32>(0.074,0.156,0.293)*glow*pulse;
        let caustic=abs(dot(radial,normalize(vec3<f32>(0.,1.,0.)-v*v.y+vec3<f32>(0.00001))));
        let sliver=exp(-54.*abs(fx)-1.97*caustic)+0.694*exp(-71.*caustic-1.88*abs(fx));
        rgb+=vec3<f32>(0.443,0.49,0.481)*sliver*pulse;
        rgb=mix(rgb,vec3<f32>(0.952,1.,1.),clamp((0.842*hearth+0.401*star)*pulse,0.,1.));
        rgb+=vec3<f32>(0.314,0.341,0.403)*(pow(rim,2.1)+gleam+0.31*abs(n.y));
        rgb=mix(rgb,vec3<f32>(0.87,0.96,1.),0.23*smoothstep(1.2,2.76,abs(q.y)));
    }
    if (m==29u) {rgb=base*(0.96+0.05*sin(t*0.72));}
    if (m==21u) {rgb=base*1.4;}
    if (m==23u) {
        if (u.weather.y<0.5) {discard;}
        if base.r>0.85&&base.b>0.57{
            let span=abs(i.uv.y);
            let frost=0.823+0.106*span+0.032*sin(span*23.);
            let milk=mix(vec3<f32>(0.241,0.621,0.736),vec3<f32>(0.978,1.,1.04),smoothstep(0.,0.713,i.uv.x));
            let pearl=pow(1.-span,5.)*0.116;
            rgb=milk*frost+vec3<f32>(pearl+0.025*cos(1.44*t+i.world.x*3.));
        }else if base.r>0.84{rgb=vec3<f32>(1.,0.843,0.448);}else{rgb+=vec3<f32>(0.073,0.18,0.109);}
    }
    if (m==22u) {
        let gleam=pow(abs(dot(n,normalize(v+vec3<f32>(0.53,0.75,0.3)))),52.);
        if (rim<0.67 && gleam<0.28 && abs(n.y)<0.7) {discard;}
        rgb=vec3<f32>(0.23,0.57,0.68)+0.42*rim*rim+0.39*gleam;
    }
    if i.world.x< -27.372 && i.world.x> -33. && i.world.z> -31.7 && i.world.z< -25.3 {
        let delta=vec3<f32>(-30.492,-1.721,-28.465)-i.world;
        let d=length(delta);
        let orange=vec3<f32>(1.,0.32,0.054)*(0.867+0.091*sin(13.91*t)+0.097*sin(t*7.89+0.61*sin(19.27*t)));
        let flicker=exp(-1.779*d)*(0.321+1.271*max(0.,dot(n,delta/max(0.01,d))));
        rgb+=orange*flicker*(0.581+base*0.731);
    }
    if code==131u && i.uv.y < -29.{
        let uv=i.uv+vec2<f32>(0.,34.);
        let path=gw_noise(uv*14.1+t*0.647)-0.5;
        let ripple=length(uv)+0.052*path;
        let e2=length(uv-vec2<f32>(0.23,0.071))+0.02*path;
        let e3=length(uv+vec2<f32>(0.187,0.112))+0.025*path;
        let motion=0.479*sin(ripple*51.+7.47*t)+0.318*cos(e2*43.+8.17*t)+0.213*sin(e3*65.+9.3*t);
        let wave=pow(max(motion,0.),3.);
        let refv=reflect(-v,normalize(n+vec3<f32>(uv.x*motion*0.486+path*0.217,0.,uv.y*0.16)));
        let sky=gw_cloud(refv.xz*2.671+path*0.677+0.162*motion);
        let lip=exp(-41.*abs(ripple-0.446));
        rgb=vec3<f32>(0.061,0.166,0.175)*(0.73+0.457*sky)+vec3<f32>(0.101,0.28,0.356)*(0.146+wave);
        rgb+=vec3<f32>(0.267,0.186,0.119)*(0.5*lip+0.347*sky*sky)+0.26*wave;
    }
    if code==131u && i.uv.y< -19. && i.uv.y> -29.{
        let h=pow(max(0.,dot(n,normalize(v+vec3<f32>(-0.447,-0.783,0.319)))),9.41);
        let edge=pow(1.-abs(dot(n,v)),3.);
        let glint=pow(0.5+0.5*sin(t*4.71+35.713*i.uv.x),9.);
        rgb=vec3<f32>(0.053,0.228,0.326)+vec3<f32>(0.43,0.565,0.642)*(0.306+edge*0.73-0.36*n.y+0.447*glint)+0.967*h;
    }
    if code==131u && i.uv.y>= -19. {
        let grain=gw_noise(i.world.xy*17.1+i.world.yz*8.51);
        let pepper=gw_noise(i.world.xz*4.98+i.world.yy*8.51);
        let glass=i.color.rgb*(0.766+0.179*grain+0.154*pepper+0.197*bump);
        let reflection=reflect(-v,n);
        let sky=gw_cloud(reflection.xz*1.591+0.041*grain);
        let streak=pow(max(0.,dot(reflection,normalize(vec3<f32>(0.681,-0.497,0.674)))),8.);
        rgb=mix(rgb,glass,0.742+dark*0.189);
        rgb+=0.073*grain+0.278*sky*sky*(0.267+rim*0.77)+0.314*streak;
    }
    if code==128u && i.uv.x< -52. {
        i.uv.x+=54.;
        // Smoke-blue astronomical glass set into a door head. The bands
        // hold still under the tiny wandering pin of light.
        let uv=(i.uv-0.5)*2.;
        let r=length(uv);
        if r>0.937{discard;}
        let rad=t*0.282+0.231*floor(i.world.x*0.031);
        let mote=length(uv-vec2<f32>(sin(rad),cos(rad))*0.79);
        let rim_light=exp(-28.*abs(r-0.775))*0.149;
        let flare=0.483*exp(-22.*mote)+1.33*exp(-691.*mote*mote);
        let sheen=pow(max(0.,dot(reflect(-v,n),vec3<f32>(0.439,-0.57,0.689))),5.);
        rgb=vec3<f32>(0.021,0.054,0.083)+vec3<f32>(0.08,0.213,0.28)*(0.668*sheen+0.291*r*r+0.18*grainy)
            +vec3<f32>(0.291,0.643,0.83)*(rim_light+flare)+0.241*gw_stars(uv*8.1,0.75,t);
    }
    if m==255u {
        let r=length(i.uv);
        let lens=normalize(n+0.4*vec3<f32>(i.uv.y,-i.uv.x,i.uv.x));
        let look=reflect(-v,lens);
        let coord=look.xz*6.7+i.uv*2.1;
        let cloud=gw_cloud(coord+vec2<f32>(0.,t*0.017));
        let glint=exp(-96.*dot(i.uv+0.28,i.uv+0.28));
        let field=gw_stars(coord*1.283,0.36,t);
        rgb=vec3<f32>(0.018,0.042,0.146)+vec3<f32>(0.144,0.48,0.814)*(cloud*cloud+r*r*0.37);
        rgb+=field+0.73*glint+0.244*exp(-89.*abs(r-0.901));
    }
    if m==243u {
        // Relieve the dark recesses first. Polished edges pick up the twelve
        // windows, their deep blue vault and the amber warmth downstairs.
        let refl=reflect(-v,n);
        let wear=gw_surface(64u,p*0.329,mip+0.41).rgb;
        let a=atan2(refl.x,refl.z);
        let sky=gw_backlight(refl,3.8);
        let arch=abs(fract(a*1.9098593+0.5)-0.5);
        let window=smoothstep(0.027,0.105,arch)*(1.-smoothstep(0.19,0.53,abs(refl.y+0.081)));
        let lum=dot(wear,vec3<f32>(0.249,0.618,0.133));
        let lip=pow(clamp(rim,0.,1.),3.5);
        let edge=pow(max(0.,dot(refl,normalize(vec3<f32>(-0.72,-0.078,-0.62)))),39.);
        let point=pow(max(0.,dot(refl,normalize(vec3<f32>(0.748,-0.252,0.548)))),82.);
        let pearl=vec3<f32>(0.879,0.937,1.);
        let dawn=vec3<f32>(1.,0.751,0.435);
        let ceiling=0.48+0.16*cos(a*12.+refl.y*19.);
        let reflected=sky*(0.62+window*0.56)+pearl*(0.174*lip+0.237*window+0.211*ceiling);
        let warm=exp(-8.*abs(refl.y-0.364))*(0.48+0.43*cos(a*8.+0.36));
        let grain=gw_noise(vec2<f32>(length(i.world.xz+vec2<f32>(0.,630.))*127.,i.world.y*196.));
        let bright=base*(0.084+0.111*ndl+0.039*grain+0.158*lum);
        rgb=(bright+reflected*(0.211+0.338*base))*(0.912+0.147*grain)+pearl*edge*0.63+dawn*(warm*0.34+point);
        // The lathe leaves an anisotropic finish in a narrow annulus of the
        // two lids. Brass in the recess, blue-grey on the cut edges, a sharp
        // highlight from each clerestory window along the turned surface.
        let coaxial=i.world-vec3<f32>(0.,-4.87,-630.);
        let radius=length(coaxial.xz);
        if radius<2.521 && radius>1.114 && abs(abs(coaxial.y)-3.645)<0.386 {
            let h=abs(coaxial.y);
            let radial=vec3<f32>(coaxial.x,0.,coaxial.z)/radius;
            let lathe=vec3<f32>(radial.z,0.,-radial.x);
            let fibre=gw_noise(vec2<f32>(radius*249.,h*167.));
            let step=clamp(1.-abs(n.y),0.,1.);
            let plane=normalize(n+0.053*(fibre-0.57)*lathe);
            let ray=reflect(-v,plane);
            let eta=atan2(ray.x,ray.z);
            let arc=fract(eta*1.9098593+0.5)-0.5;
            let porthole=exp(-18.*abs(ray.y+0.11));
            let ledge=exp(-32.*abs(ray.y-0.18));
            let sill=pow(abs(cos(eta*6.+0.77)),17.);
            let joint=pow(abs(cos(eta*12.02+1.29)),67.);
            let reed=pow(max(0.,1.-abs(dot(lathe,ray)-0.169*dot(radial,ray))),4.);
            let axis=normalize(vec3<f32>(0.,-6.846,-630.)-i.world);
            let pilgrim=pow(max(0.,dot(axis,ray)),22.);
            let lamp=pow(max(0.,cos(12.*eta+0.612)),12.)*exp(-14.*abs(ray.y-0.397));
            let ruche=0.77+0.15*reed+0.28*lum;
            let cobalt=vec3<f32>(0.094,0.221,0.429);
            let noon=vec3<f32>(0.641,0.883,1.194);
            let sheen=vec3<f32>(0.911,0.971,1.17);
            let lead=0.31+0.69*smoothstep(0.018,0.061,abs(arc));
            let skywash=(0.21+0.79*lead)*(0.107+0.829*porthole*step+0.536*pilgrim);
            let mirror=skywash*noon+sky*0.37+0.421*cobalt*lip;
            let glint=sheen*(0.34*reed+0.166*sill+0.14*joint+0.274*ledge);
            let alloy=vec3<f32>(1.09,0.754,0.376)*(0.73*lamp+0.103*abs(cos(4.1*eta+ray.y)));
            let body=rgb*(0.577+0.137*grain+0.047*lum);
            rgb=body+(mirror+glint+alloy)*(base*0.561+0.17)*ruche;
        }
        if all(abs(i.uv-41.)<vec2<f32>(1.13)) {
            let st=i.uv-41.;
            let r=length(st);
            let sight=refract(-v,n,0.566);
            let loc=st-vec2<f32>(sight.x*0.17+sight.z*0.127,sight.y*0.277);
            let slice=atan2(loc.x,loc.y);
            let reflection=0.5+0.5*cos(42.91*length(loc)+sin(12.*slice)*1.623);
            let split=0.5+0.5*cos(floor(slice*3.82)*17.322+4.87*sight.y+1.77*sight.z-1.8*sight.x);
            let glow=1.-smoothstep(0.,0.817,r);
            let hue=vec3<f32>(0.036,0.169,0.521)*(0.611+0.62*split);
            let white=vec3<f32>(0.482,0.887,1.);
            let inner=0.65*reflection*split+glow*(0.54+0.08*sin(t*1.97+st.y*5.));
            let table=hue+vec3<f32>(0.089,0.644,0.987)*inner;
            let tip=exp(-48.*abs(r-0.582));
            let light=vec2<f32>(-0.194,0.339)+0.138*vec2<f32>(refl.z,refl.x);
            let gleam=st-light;
            let glint=exp(-41.*dot(gleam,gleam))+exp(-142.*dot(gleam,gleam));
            let pinpoint=vec3<f32>(1.,0.969,0.889)*glint;
            let heart=mix(table,table*vec3<f32>(0.286,0.514,0.681),smoothstep(0.76,1.01,r));
            rgb=heart+0.771*sky+white*(0.287*window+0.41*tip+0.131*lip)+pinpoint;
        }
    }
    if m==244u {
        let q=gw_vessel(i.world);
        let unit=select(0.00845,0.044,q.x==0.);
        let local=(i.world-q)/unit;
        let relative=local+vec3<f32>(0.,44.69,0.);
        let depth=length(relative*vec3<f32>(1.19,0.719,1.19));
        let core=exp(-depth*0.141);
        let ray=reflect(-v,n);
        let reflected=gw_backlight(ray,3.1);
        let az=atan2(ray.z,ray.x);
        let cut=pow(clamp(rim,0.,1.),2.13);
        let shade=0.5+0.5*cos(3.41*n.x+4.14*n.z-2.93*n.y+0.13*t);
        let fire=pow(max(0.,dot(ray,normalize(vec3<f32>(0.29,-0.45,0.93)))),14.);
        let rimlight=pow(max(0.,dot(ray,normalize(vec3<f32>(-0.39,0.882,-0.49)))),5.);
        let lamp=smoothstep(0.81,0.957,cos(az*6.+3.*ray.y))*exp(-abs(ray.y)*3.13);
        let flare=vec3<f32>(1.,0.901,0.754)*(0.93*fire+0.513*lamp);
        let gloss=vec3<f32>(0.624,0.853,0.976)*(0.66*cut+0.751*rimlight+1.062*core);
        // Keep the installed Telepoint's facets. Their different angles look
        // into the same three-dimensional, rotating crystal. The planes of
        // growth should stay imprinted on the stone as the camera moves.
        let crystal=relative+refract(-v,n,0.636)*4.42;
        let theta=u.night.y*0.396;
        let inside=vec3<f32>(crystal.x*cos(theta)+crystal.z*sin(theta),crystal.y,crystal.z*cos(theta)-crystal.x*sin(theta));
        let channel=dot(inside,vec3<f32>(0.631,0.153,-0.343));
        let drive=dot(inside,vec3<f32>(-0.372,-0.043,0.776));
        let wave=dot(inside,vec3<f32>(0.457,-0.672,0.432));
        let lines=0.413*gw_noise(vec2<f32>(channel,wave)*0.713)+0.323*gw_noise(vec2<f32>(drive,channel)*0.58);
        let veins=gw_noise(vec2<f32>(abs(drive)+wave*0.037,channel+lines*0.037)*vec2<f32>(2.73,0.096)+31.);
        let split=abs(2.*fract(inside.y*0.269+0.3*channel+lines*0.227)-1.);
        let quartz=(1.-smoothstep(0.009,0.146,split))*veins;
        let band=sin(0.52*wave+1.612*channel+0.248*lines);
        let fog=smoothstep(0.12,0.8,lines*1.5);
        let ash=mix(vec3<f32>(0.014,0.121,0.384),vec3<f32>(0.262,0.718,0.942),shade);
        let facet=0.816+0.231*fog+0.037*band+0.066*veins;
        let lightpath=length(relative-v*dot(relative,v));
        let spark=exp(-0.219*lightpath);
        let corner=exp(-0.009*depth*depth);
        let bright=vec3<f32>(0.642,0.842,0.982)*0.37*(corner+0.47*spark);
        let edge_light=vec3<f32>(0.454,0.694,0.817)*quartz*0.36;
        let caustics=pow(max(0.,dot(ray,normalize(vec3<f32>(0.672,0.436,0.703)))),49.);
        let gold=vec3<f32>(0.972,0.732,0.384)*0.81*caustics;
        let dusk=mix(vec3<f32>(0.824,0.991,1.),vec3<f32>(0.511,0.732,0.957),smoothstep(12.,38.,relative.y));
        // Inclusions exist in the depth of the mounted stone. Intersect
        // the refracted ray with the successive oblique planes of growth,
        // rather than scrolling a pattern across its front facets.
        let inward=refract(-v,n,0.638);
        let into=vec3<f32>(inward.x*cos(theta)+inward.z*sin(theta),inward.y,inward.z*cos(theta)-inward.x*sin(theta));
        let mineral=normalize(vec3<f32>(0.518,-0.367,0.768));
        let step_dot=dot(into,mineral);
        let breadth=dot(inside,mineral);
        var fractures=vec3<f32>(0.);
        var absorb=0.;
        if abs(step_dot)>0.038 && q.x==0. {
            for(var j=-4;j<=4;j++){
                let plane=f32(j)*1.714+0.42;
                let dist=(plane-breadth)/step_dot;
                if dist< -4.39 || dist>7.39{continue;}
                let o=inside+into*dist;
                let coord=vec2<f32>(o.x-o.z*0.431,o.y+o.x*0.31)+17.426*plane;
                let raw=gw_noise(coord*1.047);
                let crack=gw_noise(coord*vec2<f32>(1.931,0.781)+0.211*raw);
                let lens=abs(raw*0.71+0.363*crack-0.537);
                let flare=exp(-41.13*lens)*smoothstep(0.474,0.74,crack);
                let haze=clamp(1.-0.021*dist*dist,0.,1.)*exp(-abs(breadth)*0.072);
                let splitlight=vec3<f32>(0.277,0.644,0.964)*flare*0.389;
                let hart=vec3<f32>(0.45,0.693,0.911)*smoothstep(0.731,0.938,crack)*0.161;
                fractures+=(splitlight+hart)*haze;
                absorb+=0.067*haze*smoothstep(0.533,0.836,crack+raw*0.121);
            }
        }
        let chisel=0.153*smoothstep(0.31,0.737,shade)*pow(saturate(abs(dot(n,v))),3.);
        let transmission=(ash*facet+edge_light)*dusk*(0.841+chisel-absorb);
        rgb=transmission+gold+reflected*0.554+gloss*0.656+flare*0.64+bright+fractures;
        rgb+=vec3<f32>(0.093,0.246,0.371)*smoothstep(0.874,0.999,1.-abs(dot(n,v)));
        rgb=mix(rgb,vec3<f32>(0.377,0.718,0.991),0.21*smoothstep(17.,38.,relative.y));
        let arrival=u.slot_scale[32].z-13.24-relative.y*0.036;
        let beat=u.slot_scale[32].w*exp(-1.87*arrival*arrival);
        let silver=vec3<f32>(0.38,0.729,0.953)+0.32*vec3<f32>(1.,0.61,0.12)*abs(dot(n,v));
        rgb=rgb+silver*beat*(0.21+0.361*chisel+0.11*length(fractures));

    }
    if m==245u {
        let pool=gw_vessel(i.world);
        let unit=select(0.00845,0.044,pool.x==0.);
        let pos=(i.world.xz-pool.xz)/unit;
        let angle=atan2(pos.y,pos.x);
        let radius=length(pos);
        let field=gw_noise(pos*1.17);
        let bead=gw_noise(pos*6.39);
        let sparkle=smoothstep(0.731,0.947,bead);
        let grit=gw_hash(floor(pos*7.81));
        let twinkle=sparkle*max(0.,sin(2.71*t+field*94.+grit*19.2));
        let arc=radius+0.772*field+0.36*sin(angle*7.+radius*0.312)+0.612*sin(angle*3.);
        let wake=1.-abs(2.*fract(arc*0.211-t*0.681)-1.);
        let shade=0.5+0.34*cos(angle+0.869);
        let wash=mix(vec3<f32>(0.108,0.269,0.521),vec3<f32>(0.681,0.874,0.971),0.14+0.43*shade+0.341*field);
        let luster=0.09*sin(arc*3.176)*smoothstep(5.,21.,radius);
        let soft=1.-smoothstep(0.,32.,radius);
        let sand=wash*(0.701+0.311*bead+0.119*grit+luster)+vec3<f32>(0.329,0.382,0.433)*soft;
        let sparks=mix(vec3<f32>(0.466,0.771,1.),vec3<f32>(1.,0.771,0.369),smoothstep(0.53,0.74,field))*twinkle;
        rgb=sand+sparks+vec3<f32>(0.521,0.79,0.96)*exp(-radius*0.192)*(0.104+0.373*pow(wake,4.));
    }
    if m==246u {
        rgb=base*(1.04+0.119*cos(i.uv.x*40.+t*1.16))*select(0.906,1.104,i.uv.x<1.);
        if i.uv.x>=23. {
            let depth=i.world.y+4.87;
            let envelope=smoothstep(-0.54,-0.07,depth)*(1.-smoothstep(2.62,2.92,depth));
            let visibility=u.slot_scale[32].w*envelope*(0.66+0.32*cos(t*2.73+i.uv.x*12.));
            if visibility<0.142{discard;}
            rgb=base*1.18*visibility;
        }
    }
    if m==250u {if u.slot_scale[35].w<0.5{discard;} rgb=vec3<f32>(1.,0.98,0.71);}
    if m==240u {rgb=vec3<f32>(1.,0.98,0.73);}
    if m==242u {
        let gem=base.g>=0.751&&base.r>0.499;
        let bronze=base.r>0.58&&base.g<0.771;
        let band=gw_swatch(5u,i.world.xz*1.763,mip+2.19);
        let finish=select(0.436,0.682,gem);
        let spec=0.221*pow(max(0.,dot(n,halfdir)),48.)+0.064*rim;
        rgb=rgb*0.641+base*(finish-0.111)+spec;
        if bronze {rgb*=vec3<f32>(1.17,0.969,0.81)*(0.409+1.193*band.rgb);}
        if gem {rgb+=vec3<f32>(0.119,0.181,0.191)*(0.91+0.376*sin(1.361*t+i.world.x));}
    }
    if m==252u{
        let j=i.uv;
        let stripe=j.x+0.31*j.y;
        let cut=gw_noise(vec2<f32>(stripe*7.6,j.y*2.41)+v.xz*0.11);
        let gleam=smoothstep(0.91,1.,abs(dot(n,halfdir)));
        let sheen=pow(0.5+0.5*cos(12.6*stripe+4.32*j.y+v.x*2.09),7.);
        let depth=0.5+0.5*dot(v,n);
        let edge=smoothstep(0.931,0.988,abs(j.x-0.5)*2.);
        let tip=smoothstep(0.473,1.,j.y);
        let pulse=0.79+0.21*cos(t*0.54+i.world.x*0.41);
        let inner=gw_noise(j*vec2<f32>(1.3,3.6)+v.xz*0.49+n.xz);
        let ice=mix(base,vec3<f32>(0.86,0.96,0.97),0.24*inner+0.26*tip);
        rgb=ice*(0.306+0.142*cut+0.182*depth+0.20*ndl+0.182*tip);
        rgb+=vec3<f32>(0.32,0.53,0.57)*(0.145*edge+0.427*gleam+0.105*sheen);
        rgb+=vec3<f32>(0.48,0.63,0.72)*(0.27+0.12*pulse)*pow(tip,4.);
    }
    if m==251u{
        if i.uv.x>20.{
            let age=fract(i.uv.x*0.81419+t*(0.71+0.331*cos(i.uv.x*31.)));
            if age>0.874{discard;}
            rgb=mix(vec3<f32>(1.24,0.893,0.254),vec3<f32>(1.,0.213,0.034),age);
        }else{
            let layer=floor(i.uv.x*0.5);
            let x=fract(i.uv.x);
            let y=i.uv.y;
            let sway=sin(3.49*t-9.07*y+layer*4.61+11.*x);
            let waver=vec2<f32>(0.121*y*sway,0.179*sin(3.1*x+3.131*t));
            let st=vec2<f32>(x,y)+waver;
            let wind=vec2<f32>(layer*3.876,-t*2.718);
            let broad=gw_noise(st*vec2<f32>(7.86,2.69)+wind);
            let fine_flame=gw_noise(st*vec2<f32>(14.68,4.49)+wind*1.931);
            let wave=gw_noise(st*vec2<f32>(24.42,7.7)+wind*3.321);
            let tongue=gw_noise(st*vec2<f32>(23.41,3.89)+0.464*wave+wind*2.191);
            let flame=0.493*broad+0.29*fine_flame+0.061*wave+0.156*tongue;
            let rim2=pow(abs(x*2.-1.),2.77);
            let hot=flame-y*0.728-0.716*rim2+0.048*sin(y*3.04)+0.119+0.037*cos(49.*st.y-11.*t+31.*x);
            if hot<0.192||x<0.003||x>0.998||y>0.994 {discard;}
            let v1=smoothstep(0.166,0.407,hot);
            let v2=smoothstep(0.279,0.547,hot);
            let flame_c=mix(vec3<f32>(1.,0.211,0.021),vec3<f32>(1.184,0.614,0.037),v1);
            rgb=mix(flame_c,vec3<f32>(1.164,0.994,0.656),v2);
            rgb*=0.941+0.166*wave;
            let root=(1.-smoothstep(0.084,0.309,y))*smoothstep(0.436,0.817,tongue);
            rgb=mix(rgb,vec3<f32>(0.183,0.218,0.371),root*0.598);
        }
    }
    if m==248u {
        rgb=vec3<f32>(0.75,1.,0.98)*(0.58+0.24*cos(21.*i.uv.x+t*4.));
    }
    if m==247u && i.uv.x>3.96 {
        let bank=abs(i.uv.x-4.5)*2.;
        let edge=i.uv.y;
        let fan=gw_swatch(8u,i.world.xz*vec2<f32>(1.713,1.024)+vec2<f32>(1.297*t,0.14*t),mip+2.583);
        let wind=gw_swatch(8u,i.world.zx*vec2<f32>(1.483,2.711)+vec2<f32>(-0.193*t,2.03*t)+fan.rg*0.051,mip+3.116);
        let bubble=0.325*wind.a+0.426*fan.a+fan.b*0.227+0.326*wind.g;
        if edge+0.37*bank-bubble*0.62>0.671 || bank>0.843+0.257*fan.r {discard;}
        let depth=smoothstep(0.021,0.164,-1.179-i.world.y);
        let foam=smoothstep(0.176,0.781,0.14+0.636*bubble+0.221*depth-0.183*edge);
        rgb=mix(vec3<f32>(0.132,0.416,0.491),vec3<f32>(0.994,1.04,1.),foam);
        rgb*=vec3<f32>(0.916,0.978,1.)*(0.962-0.433*dark);
    } else if m==247u {
        // UV.y measures distance fallen. Its square root is proportional
        // to time since leaving the lip. Fine filaments accelerate together.
        let metres=max(0.,i.uv.y);
        let a=sqrt(metres+0.013);
        let runoff=i.uv.x>1.8;
        let across=select(i.uv.x,(i.uv.x-2.)*0.117+i.world.z*0.0415,runoff);
        let flow=a-2.013*t;
        let stream=gw_swatch(9u,vec2<f32>(across*0.884,flow*0.433),mip-0.566);
        let folds=gw_swatch(9u,vec2<f32>(across*1.211+stream.r*0.007,(a-1.826*t)*0.747),mip-0.017);
        let veil=gw_swatch(9u,vec2<f32>(across*0.376+0.317,(a-1.157*t)*0.214),mip-1.147);
        let edge=abs(fract(i.uv.x)-0.5)*2.;
        let thin=select(0.061,0.414,runoff)+0.074*smoothstep(4.,22.,metres);
        let holes=veil.r*0.378+stream.r*0.396+folds.r*0.239;
        // Keep the full width at the masonry. Bring the broken edge in
        // gradually beyond the shoulder, without disturbing the falling strands.
        let breakup=select(smoothstep(1.12,2.9,metres),1.,runoff);
        if (metres>0.19 && edge+(0.479-holes)*0.263>mix(1.14,0.984,breakup)) || metres>21.+26.*holes-8.*edge || (metres>0.5&&holes<thin*breakup){discard;}
        let mist=0.393*folds.g+0.467*stream.r+0.196*veil.r;
        let shimmer=stream.a*0.089+folds.g*0.211+folds.b*0.211+0.178*stream.b;
        let lace=smoothstep(0.123,0.89,mist);
        let crest=0.123*exp(-6.4*metres);
        let body=vec3<f32>(0.052,0.274,0.332)+vec3<f32>(0.113,0.237,0.308)*veil.r;
        let bounce=smoothstep(0.61,0.991,edge)*0.183+0.061*sqrt(min(6.,metres));
        let torn=smoothstep(-1.819,-1.207,i.world.y)*smoothstep(51.,53.,i.world.x);
        let light=saturate(0.72*lace+shimmer+crest+bounce-0.142+select(0.,0.065,runoff)+0.371*torn*folds.r);
        rgb=mix(body,vec3<f32>(0.946,1.,1.),light)+0.083*stream.b;
        rgb*=vec3<f32>(0.854,0.941,1.)*(0.762+0.218*mix(daylight,0.362,smoothstep(-1.94,2.1,i.world.y)))*(1.-0.49*dark);
        rgb=mix(rgb,vec3<f32>(0.126,0.196,0.351),smoothstep(5.,41.,metres)*0.82);
    }
    if m==248u && length(i.world.xz)<4. {
        rgb=vec3<f32>(0.781,0.941,1.13)*(0.918+0.197*cos(i.uv.x*17.+t*7.236));
    }
    if m==10u {
        // The six mouths share a speed, not a phase. The stream's width
        // narrows with distance fallen. Bright streaks are the refracted
        // sky, broken by entrained air at the edges and the impact point.
        let st=i.uv;
        let side=abs(st.x);
        let now=u.slot_scale[32].y;
        let origin=atan2(i.world.x,i.world.z);
        let phase=floor(6.*origin/6.283185)*0.139;
        let height=max(0.,st.y);
        let flow=st.y-1.997*now;
        let stream=gw_swatch(9u,vec2<f32>(phase+0.063*st.x,0.66*flow),mip-2.631);
        let swirl=gw_swatch(8u,vec2<f32>(0.177*st.x,0.665*flow)+stream.rg*0.06,mip-1.76);
        let caustic=gw_swatch(8u,vec2<f32>(0.091*st.x+phase,0.832*(flow+0.248*now))+swirl.rg*0.053,mip-1.78);
        let buildup=smoothstep(0.61,0.993,side)+smoothstep(0.84,1.,height);
        if side+(stream.r-0.467)*0.352*height>0.984 {discard;}
        let flex=(swirl.rg+caustic.rg-1.)*0.193;
        let vein=st.x+0.037*sin(8.174*flow+phase*72.)+0.133*flex.x;
        let n2=normalize(n+vec3<f32>(flex.x,0.071*(stream.b-0.5),flex.y));
        let lobe=abs(dot(n2,v));
        let fresnel=pow(max(0.,1.-lobe),1.59);
        let here=reflect(-v,n2);
        let under=0.44+0.413*here.y+0.319*(swirl.r-0.5);
        let col=mix(vec3<f32>(0.214,0.458,0.509),vec3<f32>(0.569,0.911,0.961),saturate(1.-under));
        let body=mix(col,vec3<f32>(0.089,0.298,0.341),0.323+0.146*abs(vein));
        let flash=pow(max(0.,dot(n2,halfdir)),19.)+smoothstep(0.33,0.97,abs(here.y))*0.279;
        let froth=saturate((stream.b+stream.g*0.574+swirl.a-0.562)*0.511+buildup*0.191);
        let curve=smoothstep(0.851,0.961,abs(sin(7.23*vein+0.41*here.y+0.61*swirl.g)));
        let light=0.114*flash+0.213*fresnel+0.091*curve*stream.r;
        let glint=0.071*u.slot_scale[43].x+light+0.12*pow(swirl.b,3.);
        rgb=mix(body,vec3<f32>(0.891,0.957,0.989),froth);
        rgb*=1.-0.46*dark;
        rgb+=glint*vec3<f32>(0.773,0.949,1.)+0.064*swirl.a;
    }
    // The first part of a spill shares its upstream pool's moving bed,
    // caustics and reflection. Over the rounded shoulder it draws into strands.
    let shoulder=m==247u && i.uv.x<=1.81 && i.uv.y<1.12;
    let sheet=rgb;
    if (m==9u || m==241u || shoulder) {
        let local=select(i.world.xz,i.world.xz-vec2<f32>(49.85,-26.),m==241u);
        let radial=length(local);
        let uv=i.world.xz;
        let a=gw_swatch(8u,uv*0.217+vec2<f32>(0.0214,-0.0287)*t,mip+1.447);
        let b=gw_swatch(8u,vec2<f32>(0.675*uv.y+0.737*uv.x,0.675*uv.x-0.737*uv.y)*0.323+vec2<f32>(-0.038,0.041)*t,mip+2.091);
        let c=gw_swatch(8u,uv*0.873-vec2<f32>(0.015,0.074)*t,mip+3.317);
        let wave1=a.r;
        let wave2=b.g;
        let wave3=c.g;
        let flex=(a.rg-0.5)*0.088+(b.gr-0.5)*0.061+(c.rg-0.5)*0.029;
        let ripples=flex.x*0.659+flex.y*0.317;
        let normal=normalize(vec3<f32>(flex.x,-1.,flex.y));
        let reflected=reflect(-v,normal);
        let facet=pow(max(0.,dot(reflected,sun)),307.);
        let fresnel=0.126+0.512*pow(clamp(1.-dot(normal,v),0.,1.),3.8);
        let shallow=select(0.391,smoothstep(2.41,5.82,radial),m==241u);
        let bed_uv=(uv-0.31*v.xz+flex*1.128)*vec2<f32>(0.326,0.337);
        let bed=gw_swatch(10u,bed_uv,mip+1.711);
        let glint=gw_swatch(8u,bed_uv*vec2<f32>(1.021,1.114)+vec2<f32>(0.0106,0.0241)*t+0.034*flex,mip+1.83);
        let caustic=pow(saturate(glint.b*0.794+0.291*a.b+0.177*b.b),2.);
        let deep=vec3<f32>(0.016,0.184,0.267)+vec3<f32>(0.068,0.172,0.129)*a.g;
        let shelf=vec3<f32>(0.064,0.261,0.223)+bed.rgb*vec3<f32>(0.431,0.627,0.613);
        var body=mix(deep,shelf,0.213+0.711*shallow+0.089*bed.r);
        body+=vec3<f32>(0.271,0.468,0.389)*caustic*(0.81+1.074*shallow);
        let sunset=u.night.x;
        var canopy=mix(vec3<f32>(0.621,0.777,0.931),vec3<f32>(0.959,0.562,0.351),sunset)+0.103*a.g;
        canopy=mix(canopy,vec3<f32>(0.071,0.157,0.353)+a.b*0.14,dark);
        if m==241u {
            let proj=local+reflected.xz*(2.07/max(0.3,-reflected.y))+ripples*12.;
            let trees=smoothstep(4.93,6.73,length(proj)+wave1*2.47);
            let grove=vec3<f32>(0.07,0.182,0.19)+vec3<f32>(0.106,0.163,0.051)*wave2;
            canopy=mix(canopy,grove,trees);
            let pool=local-vec2<f32>(4.269,-0.301);
            let reach=length(pool*vec2<f32>(1.027,0.446))+ripples*2.36;
            let boil=gw_swatch(8u,uv*0.646+b.rg*0.03+vec2<f32>(0.112*t,0.),mip+2.881);
            let drift_foam=0.483*a.a+0.467*boil.a+0.486*c.a;
            let bank=pow(smoothstep(4.98,5.392,radial+flex.y*0.511),1.21);
            let hinter=length((local-vec2<f32>(4.32,-0.411))*vec2<f32>(1.624,0.717));
            let plume=smoothstep(0.071,0.857,drift_foam);
            let froth=plume*exp(-reach*reach*0.713);
            let puff=exp(-hinter*hinter*(0.714+0.631*b.g));
            body=mix(body,vec3<f32>(0.847,0.94,0.881),puff*(0.73*plume+0.369*wave1));
            let boil_edge=length(pool+flex*0.87)-fract(t*0.614)*1.247;
            body+=vec3<f32>(0.261,0.412,0.41)*exp(-27.*abs(boil_edge))*pow(sin(fract(t*0.614)*3.14159),2.0);
            body=mix(body,vec3<f32>(0.799,0.982,0.914),0.661*froth+0.57*bank*boil.a);
            body*=1.-0.379*bank;
            let eddy=pow(0.5+0.5*cos(16.*reach-5.33*t+wave1),6.);
            body+=vec3<f32>(0.349,0.423,0.391)*exp(-reach*reach*1.816)*(wave2*0.84+wave3*0.54);
            body+=vec3<f32>(0.54,0.872,0.835)*exp(-1.276*reach)*eddy;
            let wind=1.-smoothstep(0.031,0.088,abs(radial-5.261+0.813*ripples));
            body+=vec3<f32>(0.27,0.43,0.389)*wind;
        }
        if m==9u && radial<3.4{
            let arc=atan2(local.x,local.y);
            let dots=abs(fract(3.*arc/3.14159)-0.5)*2.181;
            let around=length(vec2<f32>(radial-2.146,dots))+ripples;
            let swirl=0.58+0.42*sin(around*36.-6.5*t);
            body+=vec3<f32>(0.706,0.884,0.924)*exp(-around*3.7)*(swirl+wave3);
            let glow=0.26+0.18*wave3+0.14*sin(9.*radial-t*2.+wave1);
            body+=vec3<f32>(0.08,0.34,0.531)*glow;
            canopy+=vec3<f32>(0.29,0.91,1.)*exp(-1.6*length(local+reflected.xz*3.3));
        }
        // Follow the small shoal below the sky pool's surface. Scattered
        // light breaks their outlines where they cross brighter ripples.
        let dock=uv-vec2<f32>(9.8,-39.6);
        if m==9u && dot(dock,dock)<2.43 {
            let rr=length(dock);
            let sheen=0.78+0.43*wave2+0.42*caustic;
            let depth=vec3<f32>(0.019,0.137,0.222)+vec3<f32>(0.024,0.184,0.138)*rr;
            body=depth*sheen+0.068*wave1;
            for(var j=0;j<6;j++){
                let k=f32(j);
                let a=t*(0.428+0.057*k)+1.715*k+0.19*cos(2.33*k+t);
                let n=vec2<f32>(cos(a),sin(a));
                let tangent=vec2<f32>(-n.y,n.x);
                let focus=n*(0.45+0.119*k+0.076*sin(2.86*a));
                let q=dock-focus+ripples*0.119;
                let front=dot(tangent,q);
                let delta=dot(n,q)+0.15*front*sin(13.*front+6.*a+1.74*t);
                let fish=length(vec2<f32>(front*0.311,delta));
                let spot=length(vec2<f32>(front-0.091,delta-0.014));
                let tail=abs(delta)-0.49*(-front-0.109);
                let side=abs(delta)-0.63*(0.071-front);
                let fin=(front< -0.109 && front> -0.192 && tail<0.) || (front> -0.043 && front<0.056 && side<0.);
                let mask=max(1.-smoothstep(0.037,0.049,fish),select(0.,0.73,fin));
                let silver=mix(vec3<f32>(0.257,0.686,0.742),vec3<f32>(0.893,0.626,0.174),select(0.,1.,j==2));
                let width=1.-smoothstep(0.004,0.021,abs(delta));
                body=mix(body,silver*sheen*(0.51+0.373*width+0.134*wave3),mask);
                body=mix(body,vec3<f32>(0.025),1.-smoothstep(0.006,0.011,spot));
            }
            let line=u.slot_scale[50];
            if line.x>0. {
                let hit=1.-smoothstep(0.41,0.74,abs(line.x-line.y));
                let drift=dock+vec2<f32>(0.07*sin(4.*t),0.162*cos(1.73*t));
                let wave=pow(0.5+0.5*cos(51.*length(drift)-8.73*t),5.);
                body+=vec3<f32>(0.54,0.764,0.79)*wave*exp(-4.72*length(drift))*(0.4+hit*1.081);
                let bob=1.-smoothstep(0.057,0.074,length(drift));
                body=mix(body,vec3<f32>(0.969,0.583,0.086),bob*(1.-hit));
            }
            body*=1.-0.39*smoothstep(1.24,1.52,rr);
            canopy=mix(canopy,vec3<f32>(0.083,0.224,0.296),0.243);
        }
        rgb=mix(body*(0.67+daylight*0.328),canopy,fresnel)*(1.-dark*0.546);
        rgb+=facet*vec3<f32>(0.61,0.613,0.517)*daylight*(1.-dark);
        if m==9u&&radial<3.632 {
            let blue=mix(1.,1.12,u.slot_scale[34].x);
            let stir=0.5+0.5*sin((radial+2.*ripples)*14.+1.438*t);
            let crown=exp(-0.47*radial*radial);
            // The central saucer holds the Observer's night even at midday.
            // Bring the stars up through broken reflections, as in the house.
            if i.world.y< -4.588 && radial<1.64 {
                let circ=normalize(vec3<f32>(local.x+0.193*flex.x,-0.781+local.y*0.631,local.y+0.251+0.274*flex.y));
                let map=gw_backlight(circ,clamp(mip+2.71,1.37,4.28));
                let sky_color=map*0.77+vec3<f32>(0.034,0.132,0.243);
                let star=gw_charted(circ,t,map.g);
                let leading=(1.-smoothstep(1.063,1.319,radial))*(0.318+0.237*dark+0.186*u.slot_scale[43].x);
                rgb=mix(rgb,sky_color+0.491*star,leading);
            }
            if u.slot_scale[43].x>0.5{
                let point=exp(-18.*radial*radial);
                let shine=pow(0.5+0.5*cos(23.2*(radial+ripples*0.72)-t*3.78),6.);
                let tide=0.211+smoothstep(0.12,0.73,0.42+0.32*cos(10.*radial-2.39*t))*0.54;
                rgb+=vec3<f32>(0.314,0.578,0.676)*(point+tide*(0.331+0.467*shine));
            }
            let sheen=smoothstep(0.521,0.912,wave2+0.21*stir);
            rgb+=vec3<f32>(0.124,0.411,0.683)*(0.18+dark*0.91)*blue*(sheen*0.47+crown*0.561+0.277);
        }
        if m==241u {
            rgb+=vec3<f32>(0.036,0.132,0.258)*dark*wave1;
            if local.x>1.76 {
                let churn=local-vec2<f32>(4.164,-0.247);
                let ruff=length(churn*vec2<f32>(1.174,0.414))+0.527*flex.y;
                let curds=gw_swatch(8u,local*0.68+vec2<f32>(0.288*t,0.036*sin(1.6*t))+0.16*flex,mip+2.619);
                let bubbles=curds.a*0.614+0.274*a.a+0.263*c.a+0.269*wave3;
                let layer=smoothstep(0.061,0.547,bubbles-0.231*ruff);
                let arc=abs(cos(10.719*ruff-7.93*t+wave2*1.19));
                let trough=smoothstep(0.83,0.996,arc)*0.196;
                let foam=exp(-1.77*ruff*ruff)*(0.318+0.64*layer)+trough*exp(-0.49*ruff*ruff)*(0.279+0.57*wave1);
                rgb=mix(rgb,vec3<f32>(0.817,0.976,0.978)*(0.957-0.386*dark),saturate(foam));
            }
        }
        if m==9u && i.uv.x< -88. {
            let st=i.uv+vec2<f32>(90.,0.);
            let current=st.y-1.142*t+0.15*st.x*st.x;
            let wave=gw_noise(vec2<f32>(st.x*2.11,current*2.44));
            let reed=gw_noise(vec2<f32>(st.x*6.23+0.77*wave,st.y*3.81-t*3.26));
            let lace=abs(st.x+0.18*(reed-0.51));
            let grain=gw_surface(70u,vec2<f32>(st.x*0.38,st.y*0.773)+0.047*vec2<f32>(wave,reed),mip-0.66).g;
            let limestone=vec3<f32>(0.14,0.287,0.232)*(0.671+grain*1.713);
            let water=mix(vec3<f32>(0.024,0.287,0.341),vec3<f32>(0.193,0.629,0.621),0.417*wave1+0.517*wave);
            let caustics=pow(1.-abs(2.*fract(1.32*wave+0.394*reed)-1.),7.);
            let scum=smoothstep(0.836,1.13,lace+0.19*(wave-0.5))*reed+0.37*pow(reed,5.);
            let spark=pow(max(0.,0.61*wave+0.47*reed),8.);
            let surface=0.22*limestone+0.831*water+vec3<f32>(0.136,0.173,0.158)*caustics;
            let shade=0.82+0.18*daylight-0.296*pow(abs(st.x),4.);
            let spill=exp(-4.72*abs(st.y-0.61));
            rgb=(surface*shade+0.106*canopy+vec3<f32>(0.671,0.911,0.983)*(scum+0.53*spill+spark*0.48))*(0.967-0.473*dark);
            rgb+=vec3<f32>(0.03,0.156,0.213)*(0.5+0.31*cos(t*2.26-2.7*st.y)+reed)*dark;
        }
        if m==9u && radial<3.53 && i.uv.x>= -88. {
            // Follow the crystal in the rippled water, down to the two
            // different heights. The lower bowl has a quieter reflection.
            let ice=u.slot_scale[34].x;
            let height=mix(8.82,11.56,ice)+i.world.y;
            let vector=uv+height*reflected.xz/max(0.11,-reflected.y);
            let d=length(vector)/mix(1.799,2.619,ice);
            let corona=exp(-d*d*0.816);
            let prism=exp(-d*d*3.916);
            rgb=mix(rgb,vec3<f32>(0.041,0.217,0.284)+0.704*rgb,0.31);
            rgb+=vec3<f32>(0.163,0.353,0.527)*corona+vec3<f32>(0.321,0.307,0.25)*prism;
        }
        let silver=smoothstep(0.931,1.039,wave2*0.47+wave3*0.39+0.25*c.b);
        rgb+=silver*vec3<f32>(0.367,0.479,0.517);
        if shoulder {
            let elapsed=sqrt(max(0.,i.uv.y));
            let tow=gw_noise(vec2<f32>(i.uv.x*14.1+ripples,elapsed*3.97-2.72*t));
            let roll=smoothstep(0.,1.058,elapsed+(tow-0.5)*0.094);
            let lace=exp(-18.*(elapsed-0.41)*(elapsed-0.41))*smoothstep(0.38,0.93,tow+0.27*ripples);
            rgb=mix(rgb,sheet,roll)+vec3<f32>(0.193,0.242,0.237)*lace*(1.-0.43*dark);
        }
        if code==241u && u.slot_scale[34].z>1.5 {
            for(var k=0u;k<3u;k++){
                let ripple=u.slot_scale[select(45u+k,36u,k==2u)];
                if ripple.w<=0. || ripple.w>1.51 {continue;}
                let radial=i.world.xz-ripple.xz;
                let radius=length(radial);
                let crest=radius-ripple.w*1.78;
                let beads=gw_noise(radial*69.+wave2*0.281);
                let foam=0.61+0.63*beads;
                let wake=exp(-26.*abs(crest))+0.55*exp(-23.*abs(crest+0.278))*smoothstep(0.13,0.24,ripple.w);
                let splash=0.81*exp(-5.78*radius-8.*ripple.w);
                rgb+=vec3<f32>(0.71,0.93,1.)*foam*(exp(-2.63*ripple.w)*wake+splash);
            }
        }
    }
    if i.world.z< -300. {
        if m==5u {rgb=mix(vec3<f32>(0.147,0.251,0.298),vec3<f32>(0.413,0.641,0.708),0.45+0.26*sin(t*0.88+i.world.x*0.29));}
        if m==3u || m==243u {
            let caustic=gw_surface(64u,p*0.8,mip+1.63).g;
            let bloom=gw_noise(p*1.235+grainy*0.619);
            let patina=smoothstep(0.623,0.922,0.71*bloom+0.47*caustic+grainy*0.113);
            rgb*=select(0.547+0.723*caustic+0.178*grainy,0.641+0.346*caustic+0.081*grainy,m==243u);
            if m==3u {rgb=mix(rgb*vec3<f32>(1.228,1.088,0.848),vec3<f32>(0.067,0.186,0.175)*(1.+ndl),patina*0.73);}
        }
        if m==1u||m==2u||m==4u && abs(i.world.y)>0.01 {
            let bone=gw_surface(64u,p*vec2<f32>(0.16,-0.22),mip+0.41).rgb;
            let stain=gw_surface(68u,p*vec2<f32>(0.169,-0.18),mip+0.33).g;
            rgb*=0.391+bone*0.77+stain*0.576;
            rgb=mix(rgb,vec3<f32>(dot(rgb,vec3<f32>(0.281,0.529,0.19))),0.237);
        }
        if m==3u || m==243u || m==4u && i.world.y< -0.14 {
            let to=vec3<f32>(0.,-6.725,-630.)-i.world;
            let d2=dot(to,to);
            let l=normalize(to);
            let face=max(dot(n,l),0.);
            let polished=pow(max(dot(n,normalize(l+v)),0.),21.);
            let blue=vec3<f32>(0.269,0.519,0.867);
            rgb+=(blue*((0.083+0.193*base)*face+0.283*polished))*(1.+u.slot_scale[32].w*0.41)/(1.+0.0231*d2);
            if m==3u || m==243u {
                let brushed=gw_surface(73u,p*vec2<f32>(0.297,0.087),mip+0.719).g;
                let grazing=pow(clamp(rim,0.,1.),2.821);
                let tint=select(vec3<f32>(0.421,0.331,0.188),vec3<f32>(0.578,0.753,0.931),m==243u);
                rgb+=tint*(0.041+0.263*grazing+0.094*polished)*(0.442+brushed+grainy*0.521);
            }
        }
        if m==243u {
            // Compress specular highlights into a small, bright shoulder.
            let light=max(rgb.r,max(rgb.g,rgb.b));
            let shoulder=0.711+0.302*(1.-exp(-max(0.,light-0.711)*2.95));
            rgb*=min(1.,shoulder/max(light,0.0001));
        }
        let phase=u.slot_scale[32].z;
        let turning=u.slot_scale[32].w;
        if turning>0. {
            let q=i.world.xz+vec2<f32>(0.,630.);
            let r=length(q);
            let sector=fract(atan2(q.x,q.y)/6.28318531+1.)*12.;
            // Each sector answers once and holds, in the order of the dials.
            let edge=phase-1.291-floor(sector)*0.67;
            let level=turning*smoothstep(0.,0.934,edge);
            let bright=vec3<f32>(0.31,0.763,1.);
            let warm=vec3<f32>(1.,0.711,0.284);
            let flash=exp(-3.751*(edge-1.1)*(edge-1.1));
            let node=abs(fract(sector)-0.5);
            if (r>4. && r<16.91) {
                if m==249u {rgb+=(level+flash*0.45)*mix(bright,warm,smoothstep(0.59,0.87,base.r));}
                if m==243u || m==244u || m==245u || m==5u {rgb+=bright*level*(0.222+flash*0.24);}
                if -i.world.y<0.15 {
                    let seek=exp(-1.13*abs(r-8.96))*exp(-14.14*node);
                    let pulse=exp(-3.1*abs(r-7.71))*0.32;
                    let path=exp(-45.*node)*smoothstep(5.,9.,r)*smoothstep(-13.,-11.5,-r);
                    rgb+=(0.76+flash*0.37)*level*bright*(0.72*seek+pulse+0.56*path);
                }
            }
            let advance=clamp((phase-9.144)*0.43,0.,1.);
            let crest=turning*advance;
            if r<3.17 {
                if m==243u {rgb+=vec3<f32>(0.188,0.321,0.391)*crest;}
                if m==246u {
                    // A single warm front descends from the Telepoint as the last dial lights.
                    let transit=phase-8.84;
                    let depth=i.world.y+4.87;
                    let d=depth+0.544-0.655*transit-0.063*transit*transit;
                    let shine=exp(-3.2*abs(d))*smoothstep(-0.27,0.,transit);
                    rgb=mix(rgb,vec3<f32>(1.43,0.929,0.391),turning*(0.23+0.74*shine));
                }
                if m==245u {rgb+=vec3<f32>(0.26,0.178,0.153)*crest;}
            }
            if -i.world.y<0.03 {
                let tide=phase-9.797;
                let wave=exp(-2.37*abs(r-2.539*tide))*smoothstep(0.,1.,tide);
                rgb+=vec3<f32>(0.317,0.351,0.487)*wave*turning;
            }
        }
        rgb=gw_ferrule(i.world,n,v,rgb,base,vec2<f32>(grainy,bump),t,m);
        rgb=gw_figure(m,i.world,n,v,sun,rgb,dist,mip,base);
        let relic=length(i.world.xz+vec2<f32>(0.,630.))>44.;
        if relic {
            let rim=pow(clamp(1.-abs(dot(n,v)),0.,1.),1.89);
            let sheen=max(0.,dot(n,normalize(vec3<f32>(-0.34,-0.741,0.51))));
            let edge=pow(sheen,4.)*0.364+0.132*rim;
            let sunbeam=dot(n,vec3<f32>(-0.418,-0.861,0.278));
            let mist=gw_backlight(-v,2.58);
            let coronal=mix(vec3<f32>(0.282,0.514,0.688),mist,0.347);
            let far=exp(-max(0.,dist-68.)*0.00432);
            let depth=vec3<f32>(0.042,0.077,0.159)+0.214*mist;
            let earth=rgb*vec3<f32>(0.617,0.747,0.963)+coronal*edge;
            rgb=mix(depth,earth,far*0.639);
            if m==18u {rgb+=vec3<f32>(0.306,0.616,0.889);}
            if m==3u {rgb+=vec3<f32>(0.374,0.224,0.071)*(0.251+0.679*abs(sunbeam));}
        } else {
            let veil=smoothstep(26.,115.,dist);
            rgb=mix(rgb,vec3<f32>(0.039,0.083,0.18),veil*0.81);
        }

        return vec4<f32>(rgb,1.);
    }
    if !crafted {rgb=gw_figure(m,i.world,n,v,sun,rgb,dist,mip,base);}
    // Reflections run out from the three struck bells. The dial is always readable,
    // including the inactive arcs. The existing game owns both scoring and timing.
    let cymbal=u.slot_scale[47].xyz;
    if cymbal.x>0. && cymbal.x<2.1 && m!=240u {
        let cantor=vec3<f32>(-52.04,-4.89,-26.);
        let point=select(select(vec3<f32>(0.279,0.184,-3.186),vec3<f32>(0.279,-0.184,3.186),cymbal.y<1.5),vec3<f32>(0.27,-2.59,0.),cymbal.y<0.5);
        let wave=distance(i.world,cantor+point);
        let ripple=wave-6.01*cymbal.x;
        let pulse=smoothstep(0.,0.052,cymbal.x)*exp(-1.98*cymbal.x);
        let weight=0.866*exp(-wave*1.39)+0.414*exp(-ripple*ripple*2.94);
        let color=select(vec3<f32>(1.,0.694,0.278),vec3<f32>(0.401,0.819,1.),abs(cymbal.y-1.)<0.1);
        rgb+=color*weight*pulse*(0.53+0.94*cymbal.z);
    }
    let fy=i.world-vec3<f32>(-30.49,-1.85,-28.461);
    let fire_d=dot(fy,fy);
    if fire_d<17.61 && m!=251u && m!=6u && m!=17u && m!=18u {
        let flicker=0.75+0.11*sin(6.01*t)+0.052*cos(15.4*t)+0.171*gw_noise(vec2<f32>(t*7.14,1.));
        let updraft=vec3<f32>(0.101*cos(4.13*t),0.074*sin(5.814*t),0.08*cos(3.111*t));
        let source=normalize(-fy+updraft);
        let warmth=vec3<f32>(1.193,0.328,0.069);
        let shadow=mix(0.466,1.,smoothstep(0.,0.48,fire_d));
        let lobe=max(0.,dot(n,source));
        let facet=pow(max(0.,dot(n,normalize(source+v))),19.);
        let glow=flicker*(1.-smoothstep(6.,17.61,fire_d))/(0.68+fire_d);
        let coal=select(0.167,0.87,m==3u||m==4u||m==230u);
        rgb=rgb*shadow+warmth*glow*(0.059+0.374*lobe*base+0.207*facet*coal);
    }
    if i.world.z>= -300. && m!=28u && m!=29u {
        let floor=i.world.xz;
        let dist2=dot(floor,floor);
        if dist2<441. && m!=9u{
            let sky=u.slot_scale[34].x;
            let lit=exp(-0.019*dist2);
            let height=clamp((8.6+i.world.y)/4.,0.,1.);
            let caustic=gw_noise(floor*2.6+t*0.19);
            let facing=0.09+0.91*max(0.,dot(n,normalize(vec3<f32>(0.,-8.82,0.)-i.world)));
            let blue=(0.327+0.311*caustic+0.086*cos(t*1.14))*lit*facing*height*(1.-0.093*sky);
            rgb+=vec3<f32>(0.319,0.611,1.)*blue*(0.156+0.737*dark+0.251*u.night.x);
        }
        let luma=dot(rgb,vec3<f32>(0.28,0.58,0.14));
        rgb=mix(vec3<f32>(luma),rgb,0.87);
        rgb*=vec3<f32>(0.956,0.96,0.965);
    }
    // Roll off the shoulders of sunlit plaster and polished brass.
    // Preserve the blue heart and the strength of the residential lamps.
    if m!=28u && m!=29u && m!=5u && m!=6u && m!=17u && m!=251u {
        let peak=max(rgb.r,max(rgb.g,rgb.b));
        let above=max(peak-0.777,0.);
        let roll=0.777+0.26*(1.-exp(-3.846*above));
        rgb*=min(1.,roll/max(0.001,peak));
    }
    let atmo=mix(mix(0.00764,0.00893,u.night.x),0.00709,dark);
    var fog=clamp(1.-exp(-pow(max(0.,dist-3.)*atmo,1.629)),0.,0.897);
    var air=u.fog_color.rgb;
    if i.world.z> -300. {
        let horizon=gw_radiance(u.night.x,dark);
        let far=smoothstep(38.,161.,dist);
        let up=smoothstep(0.061,0.34,v.y);
        let cool=mix(vec3<f32>(0.556,0.707,0.894),vec3<f32>(0.793,0.474,0.437),u.night.x);
        let base=mix(cool,vec3<f32>(0.086,0.161,0.291),dark);
        air=mix(air,mix(horizon,base,0.321+0.327*up),far);
        fog*=1.-0.173*far;
        if i.world.y>9. {
            let clouds=gw_neap(-v,dist,u.night.x,dark,t,16);
            rgb=mix(mix(rgb,air,fog),clouds.rgb,clouds.a);
            return vec4<f32>(rgb,1.);
        }
    }
    if i.world.z< -300. && length(i.world.xz+vec2<f32>(0.,630.))>37. {
        // Falling away into the Observer's sky at the far stations.
        let hold=smoothstep(23.,127.,dist);
        let haze=gw_noise(i.world.xz*0.037+i.world.y*0.043);
        rgb=mix(rgb*vec3<f32>(0.739,0.849,0.927),vec3<f32>(0.038,0.081,0.193)+haze*0.041,hold*0.588);
        air=vec3<f32>(0.093,0.147,0.276);
    }
    return vec4<f32>(mix(rgb,air,fog),1.);
}

// Dedicated preview path. The preview places its own mesh in world space.
// Unlike the client's seam renderer, this fragment stage never modifies Z.
// Early depth rejection is particularly valuable looking across the bridges.
struct GwIn {
    @builtin(position) clip:vec4<f32>,
    @location(0) color:vec4<f32>,
    @location(1) uv:vec2<f32>,
    @location(2) world:vec3<f32>,
    @location(3) normal:vec3<f32>
}
fn gw_other_room(p:vec3<f32>)->bool{
    return (p.z< -300.)!=(u.eye.z< -300.);
}
@vertex fn vs_gw(v:VertexIn)->GwIn{
    var o:GwIn;
    o.world=gw_motion(v.pos,v.color,v.uv);
    o.clip=u.view_proj*vec4<f32>(o.world,1.);
    if gw_other_room(o.world) {o.clip=vec4<f32>(0.,0.,-1.,1.);}
    o.normal=gw_orientation(v.normal,v.color,v.uv);
    o.uv=v.uv;
    o.color=v.color;
    return o;
}
@fragment fn fs_gw(i:GwIn)->@location(0) vec4<f32>{
    var v:VertexOut;
    v.color=i.color;
    v.clip=i.clip;
    v.world=i.world;
    v.normal=i.normal;
    v.uv=i.uv;
    let detail=textureSampleGrad(tex,samp,(fract(i.uv*4.)*512.+vec2<f32>(512.,0.))/vec2<f32>(4096.,8192.),dpdx(i.uv)*vec2<f32>(0.5,0.25),dpdy(i.uv)*vec2<f32>(0.5,0.25));
    return gw_material(v,detail);
}
// Limit the depth pass to guaranteed solids. Cutouts, moving surfaces,
// inscription masks and conditional lights never occlude the scenery behind.
@vertex fn vs_gw_occlusion(v:VertexIn)->@builtin(position) vec4<f32>{
    let m=u32(round(v.color.a*255.));
    let solid=(m<=5u||m==7u||m==9u||m==12u||m==13u||m==14u||m==15u||m==17u||m==18u||m==241u||m==243u);
    if !solid || abs(v.uv.x+166.)<0.1 || abs(v.uv.x+177.)<0.092 || v.uv.y>240. || gw_other_room(v.pos){
        return vec4<f32>(0.,0.,-1.,1.);
    }
    return u.view_proj*vec4<f32>(v.pos,1.);
}
@fragment fn fs_gw_occlusion()->@location(0) vec4<f32>{
    return vec4<f32>(0.);
}
