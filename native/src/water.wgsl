// Water material and optional opaque scene inputs. Composed with terrain.wgsl.
@vertex fn water(@location(0) a:vec4u,@location(1) b:vec3u)->Vertex{
    var v=mesh_vertex(a,b);
    // word 3 is depth for F_WATER and sheet flag for F_FALL. Keep both.
    v.color=vec3f(f32(a.w&255u),unpack4x8unorm(a.z).a,unpack4x8unorm(a.w).x);
    return v;
}
@group(3) @binding(0) var opaque_color:texture_2d<f32>;
@group(3) @binding(1) var opaque_depth:texture_depth_2d;
fn sat(x:f32)->f32{return clamp(x,0.,1.);}
// Original water.frag paint-driven waves, two-phase advection and foam.
// Explicit LOD is required because flow, sheet and refraction branches vary per fragment.
fn water_paint(p:vec2f,footprint:f32)->vec3f{
    // Approximate the original implicit mip selection with a conservative
    // world-space footprint; explicit LOD remains legal in varying branches.
    let lod=clamp(log2(max(1.,footprint*512.)),0.,9.);
    return textureSampleLevel(paint,linear_sampler,p,lod).rgb;
}
fn wave(p:vec2f,t:f32,footprint:f32)->vec2f{
    let a=water_paint(p*.021+vec2f(t*.011,t*.006),footprint*.021);
    let b=water_paint(p*.047-vec2f(t*.013,-t*.009),footprint*.047);
    return vec2f(a.r+b.b*.6,a.b*.6+b.r)-.82;
}
fn carried(p:vec2f,f:vec2f,t:f32,footprint:f32)->vec2f{
    let n=water_paint(p*.03,footprint*.03).r;
    let a=fract(fract(t*.45)+n);
    let b=fract(fract(t*.45+.5)+n);
    return mix(wave((p-f*a*2.2)*1.9,t*.6,footprint*1.9),wave((p-f*b*2.2)*1.9+17.,t*.6,footprint*1.9),abs(a*2.-1.))*1.25;
}
fn streaks(p:vec2f,f:vec2f,t:f32,footprint:f32)->f32{
    let v=length(f);
    if v<.05{return 0.;}
    let d=f/v;
    var q=vec2f(dot(p,d),dot(p,vec2f(-d.y,d.x)));
    q.y+=(water_paint(p*.05,footprint*.05).r-.5)*1.4;
    return water_paint(vec2f(q.x*.05-t*v*.05,q.y*.28),footprint*.28).g*.55+water_paint(vec2f(q.x*.11-t*v*.13,q.y*.5+.3),footprint*.5).b*.55;
}
fn pixel_uv(uv:vec2f)->vec2f{
    let half_pixel=.5/cam.size.xy;
    return clamp(uv,half_pixel,vec2f(1.)-half_pixel);
}
fn screen_ray(uv:vec2f)->vec3f{
    let xy=uv*vec2f(2.,-2.)+vec2f(-1.,1.);
    let axes=transpose(cam.vp);
    return normalize(axes[3].xyz+axes[0].xyz*xy.x/dot(axes[0].xyz,axes[0].xyz)+axes[1].xyz*xy.y/dot(axes[1].xyz,axes[1].xyz));
}
fn scene_distance(uv:vec2f)->f32{
    let coord=vec2i(pixel_uv(uv)*cam.size.xy);
    let z=textureLoad(opaque_depth,coord,0);
    let far=max(180.,180.*cam.graphics.x);
    // glam perspective_rh, WebGPU 0..1 forward depth; recover view-axis depth
    // and divide by the ray's cosine to recover radial distance.
    let view_depth=.04*far/max(.04,far-z*(far-.04));
    let forward=normalize(transpose(cam.vp)[3].xyz);
    return view_depth/max(.001,dot(screen_ray(uv),forward));
}
fn water_light(i:Vertex,sh:f32)->vec3f{
    return cam.sun_color.rgb*sh*.42+cam.ambient.rgb*i.light.x*i.light.x+
        vec3f(1.6,.8,.35)*i.light.y*i.light.y*.6+vec3f(.38,.83,1.55)*i.light.z*i.light.z*.8+.006;
}
// Original native low-cost fallback: no paint reads or scene copies.
fn simple_liquid(i:Vertex)->vec4f{
    let rel=i.world-cam.eye.xyz;
    let d=max(length(rel),.001);
    let ray=rel/d;
    let normal=normalize(i.normal);
    let th=max(.1,i.color.x-.12)/max(.15,abs(ray.y));
    let sh=visibility(i.world,vec3f(0,1,0));
    let light=water_light(i,sh);
    let body=mix(vec3f(.035,.30,.36),vec3f(.012,.12,.24),sat(th*.07))*light;
    let r=reflect(ray,normal);
    let f=.03+.8*pow(1.-sat(dot(normal,-ray)),4.6);
    let sky=sky_color(vec3f(r.x,abs(r.y),r.z))*max(i.light.x,.04);
    let spec=pow(sat(dot(normal,normalize(cam.sun.xyz-ray))),340.);
    let opacity=1.-exp(-.12*th)*(1.-f);
    let color=mix(body,sky,f/max(opacity,.001))+cam.sun_color.xyz*smoothstep(.2,.6,spec)*sh*1.6;
    let foam=select(i.color.y,.65,i.flag==8u);
    return vec4f(scene_haze(mix(color,light,foam),d,i.light.x),mix(opacity,1.,foam));
}
@fragment fn liquid(i:Vertex)->@location(0) vec4f{
    let rel=i.world-cam.eye.xyz;
    let dist=max(length(rel),.001);
    let ray=rel/dist;
    let t=cam.size.z;
    let white=i.color.y;
    let footprint=max(length(dpdx(i.world)),length(dpdy(i.world)));
    if cam.graphics.w<.5 { return simple_liquid(i); }
    if i.flag==8u {
        let sheet=i.color.z>.5;
        let q=select(vec2f(i.world.x+i.world.z,-i.world.y),i.uv*vec2f(16.,40.),sheet);
        let v=t*5.2;
        let sp=sqrt(max(q.y,.3))*2.1;
        let a=water_paint(vec2f(q.x*.17,sp*.16-v*.075),footprint*.17).b;
        let b=water_paint(vec2f(q.x*.43+.3,sp*.22-v*.13),footprint*.43).r;
        let c0=water_paint(vec2f(q.x*.9,sp*.5-v*.21),footprint*.9).g;
        let foam=smoothstep(.34,.66,a*.55+b*.42+c0*.14+sat(q.y*.05)*.16+smoothstep(30.,200.,dist)*.12);
        let alpha=select(mix(.62,.95,foam),smoothstep(.08,.42,white*(.55+.75*(a*.5+b*.5)))*mix(.60,.99,foam),sheet)*smoothstep(.15,.6,dist);
        if alpha<.02{discard;}
        let sh=visibility(i.world,normalize(i.normal));
        let light=water_light(i,sh);
        let back=pow(sat(dot(ray,cam.sun.xyz)),4.)*cam.size.w*.5;
        let c=mix(vec3f(.13,.40,.47),vec3f(.88,.95,.99),foam)*light+cam.sun_color.rgb*back*(1.-foam*.5)*.4*sh;
        return vec4f(scene_haze(c,dist,i.light.x),alpha);
    }
    let flow=select((i.uv-1.)*5.,vec2f(0.),i.uv.x<.01);
    let run=smoothstep(.12,.6,length(flow));
    var w=wave(i.world.xz,t,footprint);
    if run>0. { w=mix(w,carried(i.world.xz,flow,t,footprint)*(1.+white*1.6),run); }
    w*=mix(1.,.25,sat(dist/160.));
    var normal=normalize(vec3f(w.x*.34+i.normal.x,1.,w.y*.34+i.normal.z));
    let under=dot(normal,-ray)<0.;
    if under{normal=-normal;}
    let sh=visibility(i.world,vec3f(0,1,0));
    let light=water_light(i,sh);
    var th=max(.1,i.color.x-.12)/max(.15,abs(ray.y));
    var bed=vec3f(0.);
    let scene=cam.graphics.w>1.5;
    if scene {
        let uv=pixel_uv(i.clip.xy/cam.size.xy);
        let bd=scene_distance(uv);
        th=max(bd-dist,0.);
        var ru=pixel_uv(uv+w*.035*sat(th*.5)/(1.+dist*.03));
        var d2=scene_distance(ru);
        if d2<dist {ru=uv;d2=bd;}
        th=max(d2-dist,0.);
        bed=textureSampleLevel(opaque_color,linear_sampler,ru,0.).rgb;
    }
    let body=mix(vec3f(.035,.30,.36),vec3f(.012,.12,.24),sat(th*.07))*light;
    let r=reflect(ray,normal);
    let f=.03+.8*pow(1.-sat(dot(normal,-ray)),4.6);
    let sky=sky_color(vec3f(r.x,abs(r.y),r.z))*max(i.light.x,.04);
    let spec=pow(sat(dot(normalize(vec3f(w.x*.8,1.,w.y*.8)),normalize(cam.sun.xyz-ray))),340.);
    var opacity=1.-exp(-.12*th)*(1.-f);
    var color=mix(body,sky,f/max(opacity,.001));
    if scene {
        let ab=exp(-th*vec3f(.34,.085,.06));
        color=mix(bed*ab+body*(1.-ab),sky,sat(f));
        opacity=1.;
    }
    color+=cam.sun_color.rgb*smoothstep(.2,.6,spec)*sh*1.6;
    // Original shore rings, current streaks and white-water bubbles. Reversed
    // GLSL smoothstep edges are expressed as 1-smoothstep for defined WGSL.
    let shore=th*abs(ray.y);
    let cells=water_paint(i.world.xz*.16+w*.05,footprint*.16).g;
    let line=sin(shore*7.-t*1.7+cells*7.)*.5+.5;
    var foam=(1.-smoothstep(0.,.55,shore))*smoothstep(.35,.6,line*.7+(1.-cells)*.45)+1.-smoothstep(.05,.16,shore);
    foam+=(1.-smoothstep(.015,.055,cells))*smoothstep(.62,.75,water_paint(i.world.xz*.013+t*.004,footprint*.013).r)*.35*exp(-dist*.012);
    foam*=1.-run*.65;
    if run>0. {
        let k=streaks(i.world.xz,flow,t,footprint);
        foam+=run*(smoothstep(.62,.80,k+white*.42)*(.25+.75*white)+smoothstep(.50,.74,k+(1.-smoothstep(.06,.5,shore))*.22)*(1.-smoothstep(.1,.7,shore))*.6);
        if white>.3 {
            let bub=water_paint(i.world.xz*.33+vec2f(t*.09,-t*.07),footprint*.33).g*.6+water_paint(i.world.xz*.61-vec2f(t*.12,t*.05),footprint*.61).b*.5;
            foam+=(1.-smoothstep(.55,1.05,bub+(1.-white)*.9))*.9;
        }
    }
    let ripple=length(i.world.xz-cam.player.xz);
    if ripple<3. && abs(i.world.y-cam.player.y)<1.8 {
        color+=light*.5*smoothstep(.86,1.,sin(ripple*9.-t*7.))*(1.-smoothstep(.4,3.,ripple));
    }
    color=mix(color,vec3f(.93,.98,1.)*(light*1.25+.02),sat(foam)*.85);
    if under && scene {return vec4f(mix(bed,vec3f(.10,.50,.62)*(cam.size.w*.8+.1),.35),1.);}
    // Opaque scene is already hazed; avoid applying a second full fog pass.
    if !scene {color=scene_haze(color,dist,i.light.x);}
    return vec4f(color,mix(opacity,1.,sat(foam)));
}

