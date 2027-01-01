struct Field {
    proj:mat4x4<f32>,eye:vec4<f32>,right:vec4<f32>,up:vec4<f32>,size:vec4<f32>,
    source:array<vec4<f32>,260>
}
@group(0) @binding(0) var<uniform> u:Field;
@group(0) @binding(1) var scene:texture_2d<f32>;
@group(0) @binding(2) var samp:sampler;
struct Film {
    @builtin(position) clip:vec4<f32>,@location(0) world:vec3<f32>,
    @location(1) normal:vec3<f32>,@location(2) st:vec2<f32>,@location(3) @interpolate(flat) number:u32,
}
fn curve(t:f32)->vec2<f32>{
    let k=1.-t;
    return vec2<f32>(40.,78.)*k*k*k+vec2<f32>(40.,30.)*(3.*t*k*k)+vec2<f32>(6.,14.)*(3.*t*t*k)+vec2<f32>(3.,0.)*t*t*t;
}
@vertex fn glass(@builtin(vertex_index) vi:u32,@builtin(instance_index) n:u32)->Film{
    let idx=array<vec2<u32>,6>(vec2<u32>(0,0),vec2<u32>(1,0),vec2<u32>(1,1),vec2<u32>(0,0),vec2<u32>(1,1),vec2<u32>(0,1))[vi%6u];
    var o:Film;
    o.number=n;
    if n<13u {
        let item=u.source[n];
        let div=select(24u,96u,n==0u);
        let step=select(16u,36u,n==0u);
        let col=(vi/6u)%div+idx.x;
        let row=(vi/6u)/div;
        let k=select(1.,-1.,row>=step);
        let a=6.2831853*f32(col)/f32(div);
        let t=f32(row%step+idx.y)/f32(step);
        let c=curve(t);
        let d=vec3<f32>(cos(a),0.,sin(a));
        o.world=item.xyz+(d*c.x-vec3<f32>(0.,k*c.y,0.))*item.w;
        let slope=curve(t+0.0005)-curve(t-0.0005);
        o.normal=normalize(d+vec3<f32>(0.,k*slope.x/slope.y,0.));
        o.st=vec2<f32>(a,c.y*k);
    }else if n>=245u {
        let p=u.source[n-245u+104u];
        let st=2.*vec2<f32>(idx)-1.;
        let halo=n>=381u;
        let radius=select(0.0039+0.0087*p.w+0.00078*distance(p.xyz,u.eye.xyz),0.213+0.067*p.w,halo)*step(0.001,p.w);
        let ray=(u.eye.xyz-p.xyz)/max(0.15,distance(p.xyz,u.eye.xyz));
        o.world=p.xyz+radius*(st.x*u.right.xyz+st.y*u.up.xyz)+ray*select(0.,0.098,halo);
        o.normal=vec3<f32>(p.w,0.,0.);
        o.st=st;
    }else if n>=101u {
        // A chimney is an actual roof socket. Staggered billows lift and
        // trail downwind, fading before each instance is recycled.
        let k=n-101u;
        let p=u.source[88u+k/9u];
        let age=fract(f32(k%9u)/9.+u.eye.w*0.141*p.w+0.043*p.x);
        let wind=vec3<f32>(1.66,-0.44,0.58)*(0.88+0.16*sin(u.eye.w*0.521+p.z));
        let lift=vec3<f32>(0.026,-3.31,-0.084)*age;
        let phase=u.eye.w*1.217-p.y-4.54*age;
        let centre=p.xyz+wind*age*age+lift+vec3<f32>(cos(phase),0.,sin(phase))*age*0.143;
        let st=2.*vec2<f32>(idx)-1.;
        let r=(0.196+0.813*age)*p.w;
        o.world=centre+(u.right.xyz*st.x*1.13+u.up.xyz*st.y*1.48)*r;
        o.normal=vec3<f32>(age,p.w,f32(k));
        o.st=st;
    } else {
        let src=u.source[n-13u];
        let needle=n<26u;
        let sun=n==26u;
        var p=src.xyz;
        if needle {p.y-=u.size.z*src.w;}
        let light=u.size.w>0.5 && n>=87u;
        let scale=select(select(select(1.54,2.04,sun),42.,needle),3.28,light)*src.w;
        let to=u.eye.xyz-p;
        let f=normalize(to);
        let shift=select(select(select(0.28,1.854,sun),13.7,needle),1.08,light)*src.w;
        let st=2.*vec2<f32>(idx)-1.;
        o.world=p+min(shift,0.45*length(to))*f+scale*(u.right.xyz*st.x+u.up.xyz*st.y);
        o.st=st;
        o.normal=f;
    }
    // Keep the transparent shell and grains at the same depth as their frame.
    o.clip=u.proj*vec4<f32>(o.world-u.eye.xyz,0.)-vec4<f32>(0.,0.,0.1*20000./(20000.-0.1),0.);
    return o;
}
fn salt(q:vec2<f32>)->f32{
    var p=fract(q.xyx*vec3<f32>(0.1031,0.103,0.0973));
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
fn draft(v:vec2<f32>)->f32{
    let a=floor(v); let t=smoothstep(vec2<f32>(0.),vec2<f32>(1.),fract(v));
    return mix(mix(salt(a),salt(a+vec2<f32>(1.,0.)),t.x),mix(salt(a+vec2<f32>(0.,1.)),salt(a+1.),t.x),t.y);
}
@fragment fn film(i:Film)->@location(0) vec4<f32>{
    let time=u.eye.w;
    if i.number>=245u{
        let r=dot(i.st,i.st);
        if r>=1.{discard;}
        if i.number>=381u {
            let fire=i.normal.x*(0.106*exp(-5.24*r)+0.207*exp(-23.8*r));
            return vec4<f32>(mix(vec3<f32>(0.27,0.675,1.),vec3<f32>(0.876,0.971,1.),exp(-18.*r)),fire);
        }
        let glint=(0.451*exp(-8.72*r)+0.171*exp(-3.64*r))*pow(i.normal.x,0.78);
        let gold=select(0.,0.81,(i.number%7u)==2u);
        return vec4<f32>(mix(vec3<f32>(0.745,0.921,1.),vec3<f32>(1.,0.803,0.43),gold),glint);
    }
    if i.number>=101u{
        let age=i.normal.x;
        let st=i.st;
        let radial=dot(st,st);
        if radial>1.{discard;}
        let seed=i.normal.z*17.791;
        let cloudy=draft(st*2.131+seed+vec2<f32>(age*0.29,-age*1.98));
        let fume=draft(st*6.318+cloudy*1.537+seed+vec2<f32>(age*0.721,-age*4.123));
        let body=1.-smoothstep(0.21,0.96,radial+0.409*(fume-0.34)+0.483*(cloudy-0.48));
        let thin=body*smoothstep(0.,0.111,age)*(1.-smoothstep(0.19,0.933,age));
        let light=vec3<f32>(0.734,0.751,0.746)+vec3<f32>(0.21,0.071,0.031)*u.up.w;
        let colour=mix(light,vec3<f32>(0.371,0.414,0.473),u.right.w);
        let cover=thin*(0.141+cloudy*0.119)*smoothstep(1.7,6.3,length(u.eye.xyz-i.world));
        return vec4<f32>(colour,cover);
    }
    if i.number<13u {
        let dir=normalize(u.eye.xyz-i.world);
        let n=normalize(i.normal);
        let face=dot(n,dir);
        if face<=0. {discard;}
        let k=max(0.,1.-face);
        let height=i.st.y;
        let uv=i.clip.xy/u.size.xy;
        let shift=vec2<f32>(dot(n,u.right.xyz),-dot(n,u.up.xyz));
        // Keep a single silhouette behind the glass. Bend the image gently
        // at the rim, bounded in pixels even at close range.
        let span=length(u.eye.xyz-i.world);
        let hero=i.number==0u;
        let top=abs(height)/78.;
        let rim_px=select(0.38,0.82,hero)*smoothstep(0.16,0.88,k);
        let bend=shift*(rim_px*smoothstep(0.,21.,abs(height)))/u.size.xy;
        let base=textureSampleLevel(scene,samp,uv-bend,0.).rgb;
        let reflected=reflect(-dir,n);
        let rim=smoothstep(0.764,0.941,k);
        let edge=pow(k,2.41);
        let line=exp(-118.*abs(face-0.328));
        let hairline=exp(-169.*abs(face-0.427));
        let main=normalize(vec3<f32>(0.502,-0.34,-0.841));
        let highlight=pow(max(0.,dot(reflected,main)),88.);
        let stroke=dot(normalize(vec3<f32>(reflected.x,0.019,reflected.z)),normalize(vec3<f32>(0.71,0.,0.79)));
        let gleam=smoothstep(0.987,0.999,stroke)*(0.203+0.088*cos(0.062*height+0.328*time))*smoothstep(11.,52.,abs(height));
        // Reflect the arch openings in their true bearings. The vault is
        // cobalt on the western side, amber below the archive.
        let pos=i.world.xz-vec2<f32>(0.,-630.);
        let along=dot(reflected.xz,pos);
        let tangent=max(0.0001,dot(reflected.xz,reflected.xz));
        let gap=236.24-dot(pos,pos);
        let run=(sqrt(max(0.,along*along+gap*tangent))-along)/tangent;
        let wall=pos+reflected.xz*run;
        let y= -i.world.y-reflected.y*run;
        let bearing=atan2(wall.x,wall.y);
        let pillar=abs(fract(1.90985932*bearing+0.5)-0.5)*8.04;
        let arch=4.553+sqrt(max(0.,19.481-1.15*(pillar-4.019)*(pillar-4.019)));
        let opening=smoothstep(0.43,0.724,pillar)*smoothstep(0.12,0.64,y)*(1.-smoothstep(arch-0.18,arch+0.18,y));
        let key=smoothstep(0.2,0.56,reflected.x*0.737-reflected.y*0.31-reflected.z*0.423);
        let vault=smoothstep(10.48,13.42,y);
        let bronze=vec3<f32>(0.346,0.201,0.088)*(1.-smoothstep(0.12,0.43,abs(y-4.94)));
        let arch_edge=1.-smoothstep(0.06,0.284,min(abs(y-arch),abs(pillar-0.51)));
        let moon=normalize(vec3<f32>(-0.86,-0.47,0.59));
        let azure=exp(-17.9*abs(length(reflected-moon)-0.221));
        let daylight=vec3<f32>(0.124,0.491,0.928)*(0.421+0.216*sin(bearing*4.91+reflected.y*9.63)+0.516*key);
        let reflected_sky=daylight*opening+vec3<f32>(0.171,0.513,0.919)*azure;
        let wash=vec3<f32>(0.439,0.537,0.749)*vault*(1.-smoothstep(0.09,0.467,abs(pillar-3.77)));
        let fresnel=0.043+0.928*pow(k,3.016);
        let brass=vec3<f32>(0.682,0.536,0.291)*arch_edge*(0.079+0.23*key)*smoothstep(0.,1.,y)*(1.-vault);
        let arch_glow=exp(-9.71*abs(y-4.706)-1.376*pillar);
        let amber=vec3<f32>(1.,0.721,0.413);
        let lamp=amber*(0.133*arch_glow+0.427*exp(-3.342*abs(y-4.706)-6.481*pillar));
        let reflected_room=(brass+bronze+reflected_sky+wash+lamp)*min(0.618,0.72*fresnel+0.284*top)*smoothstep(2.,13.,abs(height));
        let reflection=reflected_room+vec3<f32>(0.577,0.807,1.)*(0.017+0.487*edge+0.51*highlight+gleam+0.189*line+0.037*hairline);
        let az=i.st.x;
        // The blowing mould left an exceptionally fine scalloped acid etch
        // just under each bezel. The broad centre remains clear.
        let petal=abs(fract(az*1.9098593+0.5)-0.5);
        let petal2=abs(fract(az*3.8197186+0.5)-0.5);
        let cusp=(1.-cos(petal*6.2831853))*0.5;
        let crown=68.4+5.81*pow(cusp,0.53);
        let lace=abs(abs(height)-crown);
        let serif=abs(abs(height)-72.38-1.562*cos(24.*az));
        let fillet=exp(-abs(75.39-abs(height))*2.07)+0.62*exp(-abs(76.56-abs(height))*4.2);
        let star=abs(0.431*abs(abs(height)-66.39)+13.1*petal-0.871);
        let leaf=petal2*10.+0.44*abs(abs(height)-72.17);
        let close=select(0.181,1.,hero)*(1.-smoothstep(17.,29.,span));
        let etching=close*(0.73*fillet+0.74*exp(-3.94*lace)+0.443*exp(-5.86*serif)+0.916*exp(-7.47*star)+0.37*exp(-3.36*leaf));
        // Narrow coils of pearl dust run towards the neck. Use a continuous
        // circular coordinate; unwrapped azimuth has a visible vertical seam.
        let axis=vec2<f32>(sin(az),cos(az));
        let spiral=vec2<f32>(cos(0.054*height+0.26*time),sin(0.054*height+0.26*time));
        let fall=dot(axis,spiral);
        let turbulent=draft(axis*3.21+vec2<f32>(height*0.063,time*0.33));
        let vapor=draft(vec2<f32>(fall*4.63+turbulent*1.12,height*0.058+time*0.196)+17.937);
        let silk=exp(-21.*abs(0.66*fall+0.408*(vapor-0.44)+0.23*(turbulent-0.5)));
        let twist=smoothstep(-31.,15.,height)*(1.-smoothstep(30.,68.,height));
        let plume=twist*(0.027+0.246*vapor*vapor+0.24*silk*(0.21+0.79*turbulent));
        let veil=vec3<f32>(0.381,0.611,0.954)*plume;
        let caustic=pow(max(0.,dot(reflected,normalize(vec3<f32>(0.938,0.024,-0.34)))),137.);
        let glint=vec3<f32>(1.,0.847,0.619)*caustic*0.367;
        let second=exp(-84.*abs(face-0.531))*max(0.,sin(4.*az+0.31))*smoothstep(20.,57.,abs(height))*(1.-smoothstep(68.,73.,abs(height)));
        // At shallow angles more of the view passes through the polished
        // rim. Tint the dense path a pale sapphire and catch one line of
        // the warm archive in the silvering.
        let filigree=max(0.,sin(az*5.0+0.023*height));
        let contour=exp(-79.*abs(0.261-face))*smoothstep(0.31,0.941,filigree);
        let rib=sin(13.0*i.st.x+0.123*height)*sin(height*0.171+0.317*i.st.x);
        let corona=exp(-51.*abs(0.421-face))*(0.81+0.16*rib);
        let trim=vec3<f32>(0.711,0.909,1.)*contour*0.641+amber*corona*0.134;
        let blue_edge=exp(-9.46*abs(face-0.352));
        let depth_tint=vec3<f32>(0.576,0.761,0.921)*(1.-0.372*fresnel);
        let lift=vec3<f32>(0.063,0.217,0.471)*blue_edge;
        let sleeve=1.-smoothstep(0.,34.,abs(height));
        let throat=exp(-1.636*abs(height))*exp(-3.19*k);
        let thread=(0.041*sleeve+0.241*throat)*(0.701+0.29*sin(0.781*time+0.218*height));
        let transmission=base*depth_tint+reflection+veil*0.913+glint+lift+trim+vec3<f32>(0.487,0.761,0.92)*(0.781*second+thread);
        let enamel=vec3<f32>(0.855,0.963,1.)*etching;
        let colour=mix(transmission+enamel,vec3<f32>(0.963,0.982,1.),rim);
        let alpha=0.581+0.194*line+0.471*rim+0.15*highlight+0.291*gleam+0.413*etching+0.107*blue_edge;
        return vec4<f32>(colour,min(0.987,alpha));
    }
    let q=i.st;
    let r=length(q);
    let rad=dot(q,q);
    if rad>=1. {discard;}
    let vignette=1.-smoothstep(0.37,1.,r);
    if i.number<26u {
        let pulse=0.91+0.09*cos(time*1.571);
        let flare=exp(-150.*abs(q.x))*exp(-6.*abs(q.y))+exp(-176.*abs(q.y))*exp(-8.*abs(q.x));
        let light=0.281*exp(-rad*586.)+0.087*exp(-rad*36.);
        let glow=0.156*exp(-rad*3.571);
        let alpha=vignette*(light+0.496*flare+glow)*pulse;
        return vec4<f32>(mix(vec3<f32>(0.263,0.64,1.),vec3<f32>(0.941,1.,1.),smoothstep(0.106,0.36,alpha)),alpha);
    }
    if i.number==26u {
        let flare=exp(-128.*abs(q.y)-10.*abs(q.x))+exp(-109.*abs(q.x)-9.*abs(q.y));
        let halo=exp(-4.71*rad)*0.27;
        let light=exp(-39.*rad)+flare*0.39;
        return vec4<f32>(mix(vec3<f32>(0.18,0.41,0.99),vec3<f32>(0.91,0.99,1.),min(light*2.,1.)),
            vignette*(0.81+0.19*sin(time*0.97))*(0.09*light+0.306*halo));
    }
    if u.size.w>0.5 && i.number>=87u {
        let pulse=0.88+0.08*sin(time*1.25+f32(i.number)*0.544);
        let beam=exp(-88.*abs(q.x)-4.*abs(q.y));
        let core=exp(-72.*rad);
        let aura=0.256*exp(-4.288*rad)+0.26*beam;
        let dim=select(0.44,0.82,i.number>=99u);
        return vec4<f32>(mix(vec3<f32>(0.172,0.446,1.),vec3<f32>(0.952,1.,1.),core),dim*pulse*vignette*(core+aura));
    }
    let glow=0.16*exp(-6.*rad)+0.31*exp(-41.*rad);
    let night=0.095+u.right.w+0.49*u.up.w;
    let pulse=0.94+0.06*cos(2.36*time+f32(i.number)*8.);
    return vec4<f32>(vec3<f32>(1.,0.61,0.24),vignette*glow*night*pulse);
}
