// Scene haze and sky presentation. Composed with terrain.wgsl at compile time.
fn horizon()->vec3f{return mix(vec3f(0.046,0.086,0.185),cam.ambient.xyz*1.75,cam.size.w);}
// Shared presentation-only haze. Preserve the existing distance policy above
// water, but avoid bright outdoor fog in unlit caves. Underwater attenuation
// follows original sky.glsl; full atmospheric LUT/fog volume is future work.
fn underwater_haze(c:vec3f,d:f32)->vec3f{
    let f=1.-exp(-d*.055);
    return mix(c*exp(-d*vec3f(.10,.035,.02)),vec3f(.02,.16,.24)*(cam.size.w*.9+.1)+cam.ambient.xyz*.08,f);
}
fn scene_haze(c:vec3f,d:f32,sky_light:f32)->vec3f{
    if cam.eye.w>.5 { return underwater_haze(c,d); }
    let fog=mix(vec3f(.010,.016,.028),horizon(),clamp(sky_light*1.6,0.,1.));
    return mix(c,fog,smoothstep(28.*cam.graphics.x,96.*cam.graphics.x,d));
}
struct SkyPoint{@builtin(position) clip:vec4f,@location(0) ray:vec3f}
@vertex fn sky(@builtin(vertex_index) vi:u32)->SkyPoint{
    let xy=vec2f(select(-1.,3.,vi==1u),select(-1.,3.,vi==2u));
    let axes=transpose(cam.vp);
    let d=axes[3].xyz+axes[0].xyz*xy.x/dot(axes[0].xyz,axes[0].xyz)+axes[1].xyz*xy.y/dot(axes[1].xyz,axes[1].xyz);
    return SkyPoint(vec4f(xy,1,1),d);
}
@fragment fn atmosphere(i:SkyPoint)->@location(0) vec4f{
    if cam.eye.w>.5 { return vec4f(underwater_haze(vec3f(0.),180.),1.); }
    if cam.graphics.z<0.5 { return vec4f(sky_color(normalize(i.ray)),1.); }
    let capacity=vec2f(textureDimensions(cloud_sky));
    let dims=min(ceil(cam.size.xy*.5),capacity);
    let uv=clamp(i.clip.xy/cam.size.xy*dims,vec2f(.5),dims-.5)/capacity;
    let cloud=textureSampleLevel(cloud_sky,linear_sampler,uv,0.);
    return vec4f(cloud.rgb+cloud.a*sky_color(normalize(i.ray)),1.);
}
fn sky_color(ray:vec3f)->vec3f{
    let mu=dot(cam.sun.xyz,ray);
    let zenith=mix(vec3f(0.011,0.024,0.080),cam.ambient.xyz*vec3f(0.22,0.46,0.86),cam.size.w);
    let clear=mix(horizon(),zenith,sqrt(clamp(ray.y*1.45,0.,1.)));
    let disk=smoothstep(0.99994,0.99998,mu);
    let g=0.78;
    let phase=0.119366*(1.-g*g)*(1.+mu*mu)/((2.+g*g)*pow(1.+g*g-2.*g*mu,1.5));
    return clear+cam.sun_color.xyz*(disk+phase*0.09);
}
