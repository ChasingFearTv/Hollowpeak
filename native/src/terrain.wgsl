struct Camera {
    vp: mat4x4f,
    eye: vec4f,
    hit: vec4f,
    size: vec4f,
}
@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var tiles: texture_2d_array<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) color: vec3f,
    @location(2) uv: vec2f,
    @location(3) selected: f32,
    @location(4) @interpolate(flat) layer: u32,
}
@vertex fn vs(@builtin(vertex_index) vi:u32, @location(0) face:vec2u) -> Vertex {
    let p=vec3f(vec3u(face.x & 255u,(face.x>>16u)&511u,(face.x>>8u)&255u));
    let side=(face.x>>25u)&7u;
    let axis=side%3u;
    let n=vec3f(vec3u(axis,axis,axis)==vec3u(0,1,2))*select(-1.,1.,side<3u);
    let u=n.zxy*select(-1.,1.,side<3u);
    let v=cross(n,u);
    let uv=vec2f(select(0.,1.,vi==1u||vi==2u||vi==4u),select(0.,1.,vi==2u||vi>=4u));
    let world=p+0.5+n*0.5+u*(uv.x-0.5)+v*(uv.y-0.5);
    let sun=max(0.,dot(n,normalize(vec3f(-0.45,0.86,0.28))));
    let light=vec3f(0.48,0.56,0.68)+n.y*0.15+sun*vec3f(0.74,0.65,0.49);
    let rgb=unpack4x8unorm(face.y).rgb;
    let sky=unpack4x8unorm(face.y).a;
    let layer=face.x>>28u;
    let tint=select(vec3f(1.),pow(rgb,vec3f(2.2)),layer<=1u || (layer>=12u && layer<=14u));
    let tex=select(select(uv,vec2f(uv.x,1.-uv.y),side==5u),vec2f(uv.y,uv.x),axis==0u);
    return Vertex(cam.vp*vec4f(world,1.),world,tint*light*sky,tex,select(0.,1.,all(p==cam.hit.xyz)),layer);
}
@fragment fn fs(in:Vertex)->@location(0) vec4f {
    let d=distance(in.world,cam.eye.xyz);
    let tile=textureSample(tiles,linear_sampler,in.uv,in.layer);
    let leaves=in.layer>=12u && in.layer<=14u;
    if leaves && tile.a<0.42 {discard;}
    let color=in.color*tile.rgb*select(1.,1.8,leaves);
    let edge=max(abs(in.uv.x-0.5),abs(in.uv.y-0.5));
    let outlined=mix(color,vec3f(1.,0.8,0.4),in.selected*smoothstep(0.48,0.49,edge));
    return vec4f(mix(outlined,vec3f(0.48,0.72,0.93),smoothstep(21.,96.,d)),1.);
}
@vertex fn hud(@builtin(vertex_index) vi:u32)->@builtin(position) vec4f{
    let xy=vec2f(select(-1.,3.,vi==1u),select(-1.,3.,vi==2u));
    return vec4f(xy*12./cam.size.xy,0.,1.);
}
@fragment fn crosshair(@builtin(position) p:vec4f)->@location(0) vec4f{
    let d=abs(p.xy-cam.size.xy*0.5);
    if min(d.x,d.y)>1. || max(d.x,d.y)>5. {discard;}
    return vec4f(1.);
}
