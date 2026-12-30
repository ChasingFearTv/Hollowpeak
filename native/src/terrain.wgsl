struct Camera {
    vp: mat4x4f,
    eye: vec4f,
    hit: vec4f,
    size: vec4f,
    sun_vp:mat4x4f,
    sun:vec4f,
    sun_color:vec4f,
    ambient:vec4f,
    ground:vec4f,
    previous:mat4x4f,
    player:vec4f,
    graphics:vec4f,
}
@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var tiles: texture_2d_array<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var authored:texture_2d_array<f32>;
@group(0) @binding(11) var terrain_sampler: sampler;
fn sample_tile(uv:vec2f,layer:u32,dx:vec2f,dy:vec2f)->vec4f{
    if layer>=128u{return textureSampleGrad(authored,terrain_sampler,uv,layer-128u,dx,dy);}
    return textureSampleGrad(tiles,terrain_sampler,uv,layer,dx,dy);
}
// Port of the MeshWriter ABI in mesh.vert, foliage.vert and common.glsl.
@group(1) @binding(0) var<uniform> origin:vec4f;
@group(2) @binding(0) var shadow_depth:texture_depth_2d;
@group(2) @binding(1) var shadow_sampler:sampler_comparison;
struct Vertex {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) color:vec3f,
    @location(2) uv:vec2f,
    @location(3) normal:vec3f,
    @location(4) light:vec4f,
    @location(5) @interpolate(flat) layer:u32,
    @location(6) @interpolate(flat) flag:u32,
}
fn position(a:vec4u)->vec3f{
    let packed=vec3u(a.x&65535u,a.x>>16u,a.y&65535u);
    return vec3f(packed)/vec3f(1024.,120.,1024.)+vec3f(origin.x-4.,0.,origin.y-4.);
}
fn oct(v:u32)->vec3f{
    let p=unpack2x16snorm(v);
    let y=1.-abs(p.x)-abs(p.y);
    let xz=select(p,(1.-abs(p.yx))*select(vec2f(-1),vec2f(1),p>=vec2f(0)),y<0.);
    return normalize(vec3f(xz.x,y,xz.y));
}
fn lin(v:u32)->vec3f{let c=unpack4x8unorm(v).rgb;return c*c;}
fn mesh_vertex(a:vec4u,b:vec3u)->Vertex {
    var p=position(a);
    let flag=(a.y>>16u)&127u;
    let uv=vec2f(vec2u(b.z&65535u,b.z>>16u))/16384.;
    var n=oct(b.y);
    let t=cam.size.z;
    if flag==7u && n.y>0.5 {
        let fade=1.-smoothstep(48.,115.,distance(p,cam.eye.xyz));
        p.y+=fade*(0.047*sin(dot(p.xz,vec2f(0.86,0.47))-t*1.77)+0.024*sin(dot(p.xz,vec2f(-0.56,1.31))-t*2.26));
        let a1=vec2f(0.86,0.47);
        let a2=vec2f(-0.56,1.31);
        let slope=fade*(0.047*a1*cos(dot(p.xz,a1)-t*1.77)+0.024*a2*cos(dot(p.xz,a2)-t*2.26));
        n-=vec3f(slope.x,0.,slope.y);
    }else if flag==5u{
        p.y+=0.019*sin(dot(p.xz,vec2f(1.12,0.82))-t*1.05)+0.012*sin(dot(p.xz,vec2f(-0.93,1.54))-t*0.78);
    }else if flag==6u{
        p.x+=unpack4x8unorm(a.w).x*0.04*sin(t*2.1+p.x);
    }
    return Vertex(cam.vp*vec4f(p,1),p,lin(a.z),uv,n,unpack4x8unorm(b.x),a.y>>24u,flag);
}
// Reuse the red channel of the original Paint.paint baked for weather.
@group(0) @binding(10) var paint:texture_2d<f32>;
fn wind()->vec3f{
    return vec3f(cos(0.7),sin(0.7),1.+0.35*sin(cam.size.z*0.07));
}
fn leaf_vertex(vi:u32,a:vec4u,normal:u32,casting:bool)->Vertex {
    var p=position(a);
    let d=distance(p,cam.eye.xyz);
    let r=f32((a.y>>16u)&255u)/255.;
    let size=f32(a.y>>24u)/255.*6.*select(mix(0.12,1.,smoothstep(0.5,2.4,d)),1.,casting);
    let q=vec2f(select(-1.,1.,vi==1u||vi==2u||vi==4u),select(-1.,1.,vi==2u||vi>=4u));
    let angle=r*6.283185;
    let qr=mat2x2f(cos(angle),sin(angle),-sin(angle),cos(angle))*q;
    let axes=transpose(cam.vp);
    let offset=normalize(axes[0].xyz)*qr.x+normalize(axes[1].xyz)*qr.y;
    let t=cam.size.z;
    let airflow=wind();
    let gust=textureSampleLevel(paint,linear_sampler,p.xz*0.01-airflow.xy*t*0.035,0.).r;
    let sway=airflow.xy*(gust-0.35)*0.5*airflow.z;
    p+=vec3f(sway.x,0.,sway.y)+vec3f(sin(t*1.7+r*30.),cos(t*1.4+r*50.),sin(t*1.9+r*20.))*0.035*airflow.z+offset*size*0.5;
    return Vertex(cam.vp*vec4f(p,1),p,lin(a.z),q*0.5+0.5,normalize(oct(normal)+offset*0.28),unpack4x8unorm(a.w),a.z>>24u,9u);
}
@vertex fn vs(@location(0) a:vec4u,@location(1) b:vec3u)->Vertex{return mesh_vertex(a,b);}
@vertex fn leaves(@builtin(vertex_index) vi:u32,@location(0) a:vec4u,@location(1) normal:u32)->Vertex{return leaf_vertex(vi,a,normal,false);}
@vertex fn caster(@location(0) a:vec4u,@location(1) b:vec3u)->Vertex{
    var v=mesh_vertex(a,b);
    v.clip=cam.sun_vp*vec4f(v.world,1);
    return v;
}
@vertex fn caster_leaf(@builtin(vertex_index) vi:u32,@location(0) a:vec4u,@location(1) normal:u32)->Vertex{
    var v=leaf_vertex(vi,a,normal,true);
    v.clip=cam.sun_vp*vec4f(v.world,1);
    return v;
}
@fragment fn shadow(i:Vertex){
    if i.flag==7u || i.flag==8u {discard;}
    if i.flag==6u || i.flag==9u {
        var alpha=0.;
        if i.layer>=128u{alpha=textureSampleLevel(authored,linear_sampler,i.uv,i.layer-128u,0.).a;}
        else{alpha=textureSampleLevel(tiles,linear_sampler,i.uv,i.layer,0.).a;}
        if alpha<0.42{discard;}
    }
}
@group(0) @binding(8) var cloud_sky:texture_2d<f32>;
@group(0) @binding(9) var cloud_light:texture_2d<f32>;
fn visibility(p:vec3f,n:vec3f)->f32{
    let s=(cam.sun_vp*vec4f(p+n*0.045,1.)).xyz;
    let uv=s.xy*vec2f(0.5,-0.5)+0.5;
    var cover=1.;
    if cam.graphics.y>0.5 { cover=textureSampleCompareLevel(shadow_depth,shadow_sampler,uv,s.z-0.00009); }
    let at=p.xz+cam.sun.xz/max(cam.sun.y,.18)*(430.-p.y);
    var shade=1.;
    if cam.graphics.z>0.5 { shade=textureSampleLevel(cloud_light,linear_sampler,at/8192.+cam.size.z*vec2f(2,1)/3600.,0.).r; }
    return mix(cover,1.,smoothstep(0.84,1.,max(abs(s.x),abs(s.y))))*select(1.,shade,cam.sun.y>=.05);
}
@vertex fn grass(@builtin(vertex_index) vi:u32,@location(0) a:vec4u)->Vertex{
    var p=position(a);
    let d=distance(p,cam.eye.xyz);
    let delta=p.xz-cam.player.xz;
    let far=length(origin.xy+16.-cam.eye.xz)>=38.;
    let count=select(9u,3u,far);
    let blade=vi/count;
    let k=vi%count;
    // T = 0,1,3,0,3,2,2,3,4
    let j=select(select((0x32230310u>>(4u*k))&15u,4u,k==8u),select(k,4u,k==2u),far);
    let t=select(select(0.,0.52,j>=2u),1.,j==4u);
    let sx=select(select(-1.,1.,(j&1u)==1u),0.,j==4u);
    let r=f32(a.z>>24u)/255.;
    let angle=r*41.+f32(blade)*2.17;
    let r2=fract(r*7.13+f32(blade)*0.37);
    let f=vec2f(cos(angle),sin(angle));
    let lush=textureSampleLevel(paint,linear_sampler,p.xz*0.011,0.).r;
    let h=(0.24+0.30*r2)*mix(0.6,1.8,smoothstep(0.3,0.75,lush))*(1.-smoothstep(0.72,1.,d/cam.player.w))*mix(0.25,1.,smoothstep(0.4,1.5,d));
    let wd=(0.013+0.010*r2)*(1.+d*0.085)*select(1.,0.72,t>0.3);
    let off=vec2f(cos(angle*1.7),sin(angle*1.7))*(0.04+0.19*r2);
    let airflow=wind();
    let gust=textureSampleLevel(paint,linear_sampler,p.xz*0.0085-airflow.xy*cam.size.z*0.045,0.).r;
    let bend=(smoothstep(0.32,0.8,gust)*1.05+0.10+0.07*sin(cam.size.z*2.6+r*40.+p.x))*airflow.z;
    let e=length(vec3f(delta,(p.y-cam.player.y)*0.7));
    let lean=airflow.xy*bend+f*0.22+normalize(delta+0.0001)*1.7*(1.-smoothstep(0.25,1.,e));
    let drift=off+vec2f(-f.y,f.x)*sx*wd+lean*h*t*t*0.75;
    let hue=textureSampleLevel(paint,linear_sampler,p.xz*0.021+0.4,0.).r;
    var c=lin(a.z)*mix(vec3f(0.88,1.,1.02),vec3f(1.12,1.,0.86),smoothstep(0.32,0.68,hue+(r2-0.5)*0.3));
    c=(c*mix(0.6,1.14,t)+vec3f(0.030,0.032,0.012)*t*t*smoothstep(0.35,0.8,gust)*airflow.z)*mix(0.9,1.1,fract(r2*5.3));
    if fract(r*13.7)>0.93 && blade==0u{c=mix(c,vec3f(0.42,0.36,0.17),t*0.75);}
    p+=vec3f(drift.x,t*h*(1.-0.28*dot(lean,lean)*t)-0.03,drift.y);
    let nn=unpack4x8snorm(a.y).zw;
    let n=normalize(vec3f(nn.x,sqrt(max(1.-dot(nn,nn),0.05)),nn.y)+vec3f(f.x,0,f.y)*0.16);
    let light=unpack4x8unorm(a.w);
    return Vertex(cam.vp*vec4f(p,1),p,c,vec2f(0),n,vec4f(light.xyz,light.w*mix(0.74,1.,t)),0u,10u);
}
@fragment fn fs(i:Vertex)->@location(0) vec4f {
    let d=distance(i.world,cam.eye.xyz);
    let n=normalize(i.normal);
    var color=i.color;
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    let gx=dpdx(i.world)*0.36;
    let gy=dpdy(i.world)*0.36;
    var tile=vec4f(1.);
    if i.flag==9u || i.flag==6u || i.flag==1u || i.flag==4u {tile=sample_tile(i.uv,i.layer,dx,dy);}
    if i.flag==9u || i.flag==6u{
        if tile.a<0.42{discard;}
        color*=tile.rgb*select(1.75,1.,all(color>vec3f(0.98)));
    }else if i.flag==1u||i.flag==4u{
        color=tile.rgb*select(color*1.25,vec3f(1.),i.flag==4u||all(color>vec3f(0.98)));
    }else if i.flag==0u{
        // Grounds stores half-intensity RGB modulation in unorm bytes.
        let p=i.world*0.36;
        let weights=pow(abs(n),vec3f(4.));
        let w=weights/max(0.001,dot(weights,vec3f(1.)));
        let tx=sample_tile(p.zy,i.layer,gx.zy,gy.zy);
        let ty=sample_tile(p.xz,i.layer,gx.xz,gy.xz);
        let tz=sample_tile(p.xy,i.layer,gx.xy,gy.xy);
        let ground=tx*w.x+ty*w.y+tz*w.z;
        color*=pow(ground.rgb,vec3f(1./2.2))*2.;
    }else if i.flag==7u||i.flag==8u{
        color=vec3f(0.05,0.29,0.42);
    }
    let sun=max(0.,dot(n,cam.sun.xyz));
    let lt=i.light;
    let ambient=mix(cam.ground.xyz,cam.ambient.xyz,n.y*0.5+0.5);
    let direct=sun*cam.sun_color.xyz*visibility(i.world,n)*smoothstep(0.42,1.,lt.x);
    let lamps=lt.y*lt.y*vec3f(1.6,0.8,0.35)+lt.z*lt.z*vec3f(0.38,0.83,1.55);
    color*=0.025+(ambient*lt.x+direct+lamps)*lt.w;
    if i.flag==5u{color+=vec3f(1.,0.19,0.01);}
    let q=abs(i.world-cam.hit.xyz-0.5);
    let m=max(q.x,max(q.y,q.z));
    let mid=q.x+q.y+q.z-m-min(q.x,min(q.y,q.z));
    if cam.hit.w>0. && m<0.515 {color=mix(color,vec3f(1.,0.97,0.82),smoothstep(0.44,0.49,mid)*0.55);}
    return vec4f(mix(color,horizon(),smoothstep(28.*cam.graphics.x,96.*cam.graphics.x,d)),1.);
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
fn horizon()->vec3f{return mix(vec3f(0.046,0.086,0.185),cam.ambient.xyz*1.75,cam.size.w);}
struct SkyPoint{@builtin(position) clip:vec4f,@location(0) ray:vec3f}
@vertex fn sky(@builtin(vertex_index) vi:u32)->SkyPoint{
    let xy=vec2f(select(-1.,3.,vi==1u),select(-1.,3.,vi==2u));
    let axes=transpose(cam.vp);
    let d=axes[3].xyz+axes[0].xyz*xy.x/dot(axes[0].xyz,axes[0].xyz)+axes[1].xyz*xy.y/dot(axes[1].xyz,axes[1].xyz);
    return SkyPoint(vec4f(xy,1,1),d);
}
@fragment fn atmosphere(i:SkyPoint)->@location(0) vec4f{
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
@group(0) @binding(4) var ui:texture_2d<f32>;
struct Quad{@builtin(position) clip:vec4f,@location(0) uv:vec2f}
@vertex fn slot(@builtin(vertex_index) vi:u32,@location(0) rect:vec4f)->Quad{
    let uv=vec2f(select(0.,1.,vi==1u||vi==2u||vi==4u),select(0.,1.,vi==2u||vi>=4u));
    let pos=(rect.xy+rect.z*uv*vec2f(1.,select(1.,0.59,rect.w==512.)))/cam.size.xy*vec2f(2,-2)+vec2f(-1,1);
    let tile=vec2f(rect.w%16.,floor(rect.w/16.));
    return Quad(vec4f(pos,0,1),(tile+(0.5+95.*uv)/96.)/vec2f(16,34));
}
@fragment fn icon(q:Quad)->@location(0) vec4f{return textureSample(ui,linear_sampler,q.uv);}
// Static Gear models use the color and material sheets from engine.anim.Models.
@group(0) @binding(5) var gear:texture_2d_array<f32>;
@group(0) @binding(6) var detail:texture_2d_array<f32>;
struct ObjectIn{
    @location(0) local:vec3f,@location(1) packed:vec3u,
    @location(2) at:vec3f,@location(3) instance_data:vec2u,
}
fn turn(p:vec3f,q:u32)->vec3f{
    var v=select(p,vec3f(-p.z,p.y,p.x),(q&1u)!=0u);
    if q>=2u{v=vec3f(-v.x,v.y,-v.z);}
    return v;
}
fn object_vertex(i:ObjectIn)->Vertex{
    let p=i.at+turn(i.local,i.instance_data.x);
    let n=turn(oct(i.packed.x),i.instance_data.x);
    let uv=vec2f(vec2u(i.packed.y&65535u,i.packed.y>>16u))/16384.;
    let l=i.instance_data.y;
    let light=vec4f(vec4u(l>>12u,(l>>8u)&15u,(l>>4u)&15u,15u))/15.;
    return Vertex(cam.vp*vec4f(p,1),p,vec3f(1),uv,n,light,i.packed.z,11u);
}
@vertex fn model(i:ObjectIn)->Vertex{return object_vertex(i);}
@vertex fn caster_model(i:ObjectIn)->Vertex{
    var v=object_vertex(i);
    v.clip=cam.sun_vp*vec4f(v.world,1);
    return v;
}
@fragment fn model_color(i:Vertex)->@location(0) vec4f{
    let a=textureSample(gear,linear_sampler,i.uv,i.layer);
    let m=textureSample(detail,linear_sampler,i.uv,i.layer);
    let x=dpdx(i.world);let y=dpdy(i.world);
    let ux=dpdx(i.uv);let uy=dpdy(i.uv);
    let det=sign(ux.x*uy.y-ux.y*uy.x);
    let tu=(x*uy.y-y*ux.y)*det;
    let tv=(y*ux.x-x*uy.x)*det;
    let slope=(m.rg*255.-128.)/120.;
    var n=normalize(i.normal);
    if dot(tu,tu)>0. && dot(tv,tv)>0.{
        n=normalize(n-(normalize(tu)*slope.x+normalize(tv)*slope.y)*0.75);
    }
    let view=normalize(cam.eye.xyz-i.world);
    let spec=pow(max(0.,dot(n,normalize(view+cam.sun.xyz))),32.)*m.a;
    let sun=cam.sun_color.xyz*visibility(i.world,n)*smoothstep(0.42,1.,i.light.x);
    let sky=mix(cam.ground.xyz,cam.ambient.xyz,n.y*0.5+0.5)*i.light.x;
    let lamp=vec3f(1.6,0.8,0.35)*i.light.y*i.light.y+vec3f(0.38,0.83,1.55)*i.light.z*i.light.z;
    let c=a.rgb*(sky+lamp+0.025+sun*max(0.,dot(n,cam.sun.xyz))+a.a)+sun*spec;
    return vec4f(mix(c,horizon(),smoothstep(28.*cam.graphics.x,96.*cam.graphics.x,distance(i.world,cam.eye.xyz))),1.);
}
@vertex fn water(@location(0) a:vec4u,@location(1) b:vec3u)->Vertex{
    var v=mesh_vertex(a,b);
    v.color=vec3f(f32(a.w&255u),unpack4x8unorm(a.z).a,0.);
    return v;
}
// water.frag sky fallback with column depth instead of resolved scene depth.
@fragment fn liquid(i:Vertex)->@location(0) vec4f{
    let ray=normalize(i.world-cam.eye.xyz);
    let normal=normalize(i.normal);
    let th=max(0.1,i.color.x-0.12)/max(0.15,abs(ray.y));
    let sh=visibility(i.world,vec3f(0,1,0));
    let light=cam.sun_color.rgb*sh*0.42+cam.ambient.rgb*i.light.x*i.light.x+
        vec3f(1.6,0.8,0.35)*i.light.y*i.light.y*0.6+vec3f(0.38,0.83,1.55)*i.light.z*i.light.z*0.8+0.006;
    let body=mix(vec3f(0.035,0.30,0.36),vec3f(0.012,0.12,0.24),clamp(th*0.07,0.,1.))*light;
    let r=reflect(ray,normal);
    let f=0.03+0.8*pow(1.-clamp(dot(normal,-ray),0.,1.),4.6);
    let sky=sky_color(vec3f(r.x,abs(r.y),r.z))*max(i.light.x,0.04);
    let spec=pow(max(0.,dot(normal,normalize(cam.sun.xyz-ray))),340.);
    let opacity=1.-exp(-0.12*th)*(1.-f);
    let color=mix(body,sky,f/opacity)+cam.sun_color.xyz*smoothstep(0.2,0.6,spec)*sh*1.6;
    let foam=select(i.color.y,0.65,i.flag==8u);
    return vec4f(mix(color,light,foam),mix(opacity,1.,foam));
}


@group(0) @binding(7) var<storage,read> bones:array<vec4f>;
struct Skin{
 @location(0) pos:vec3f,
 @location(1) attrs:vec4u,
 @builtin(instance_index) id:u32,
}
fn skin(i:Skin)->Vertex{
 let base=i.id*386u;
 let org=bones[base];let sc=bones[base+1u];
 let weights=unpack4x8unorm(i.attrs.w);
 let norm=oct(i.attrs.x);
 var p=vec3f(0);var n=vec3f(0);
 for(var j=0u;j<4u;j++){
  if weights[j]==0.{continue;}
  let b=base+2u+3u*((i.attrs.z>>(j*8u))&255u);
  let m=mat3x4f(bones[b],bones[b+1u],bones[b+2u]);
  p+=weights[j]*(vec4f(i.pos,1)*m);
  n+=weights[j]*(vec4f(norm,0)*m);
 }
 let rot=mat3x3f(vec3f(sc.y,0,-sc.x),vec3f(0,1,0),vec3f(sc.x,0,sc.y));
 let world=org.xyz+rot*p;
 var c=unpack4x8unorm(i.attrs.y).rgb;
 let dye=(i.attrs.y>>24u)&3u;
 let zone=i.attrs.y>>26u;
 let hidden=i.id==32u && (u32(bones[base+385u].x)&(1u<<zone))!=0u;
 if i.id==32u && dye>0u{
 let rgb=u32(select(sc.z,sc.w,dye==2u));
 c*=vec3f(vec3u(rgb>>16u,(rgb>>8u)&255u,rgb&255u))/255.;
 }
 return Vertex(cam.vp*vec4f(world,1),world,c,vec2f(0),rot*n,vec4f(org.w),0u,select(0u,7u,hidden));
}
@vertex fn animal(i:Skin)->Vertex{return skin(i);}
@vertex fn caster_animal(i:Skin)->Vertex{
 var v=skin(i);v.clip=cam.sun_vp*vec4f(v.world,1);return v;
}
@fragment fn fur(i:Vertex)->@location(0) vec4f{
 if i.flag==7u {discard;}
 let n=normalize(i.normal);
 let sky=mix(cam.ground.xyz,cam.ambient.xyz,n.y*.5+.5);
 let sun=cam.sun_color.xyz*visibility(i.world,n)*max(dot(n,cam.sun.xyz),0.);
 let c=i.color*(sky+sun)+i.light.x*vec3f(.65,.08,.05);
 return vec4f(mix(c,horizon(),smoothstep(28.*cam.graphics.x,96.*cam.graphics.x,distance(i.world,cam.eye.xyz))),1.);
}
