// Port of cloudlib.glsl, cloudsh.frag and clouds.comp. One invocation per low-resolution sky ray.
struct Camera{
 vp:mat4x4f, eye:vec4f, hit:vec4f, size:vec4f, sun_vp:mat4x4f,
 sun:vec4f,sun_color:vec4f,ambient:vec4f,ground:vec4f,prev:mat4x4f,
}
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var smp:sampler;
@group(0) @binding(2) var paint:texture_2d<f32>;
@group(0) @binding(3) var vol:texture_3d<f32>;
@group(0) @binding(4) var sky:texture_storage_2d<rgba16float,write>;
@group(0) @binding(5) var shade:texture_storage_2d<rgba16float,write>;
fn map_at(q:vec2f,m:f32)->f32{
 return textureSampleLevel(paint,smp,q,max(0.,log2(m/16.))).r;
}
fn cover(p:vec2f)->f32{
 let q=p/8192.;
 let f=map_at(q*3.,180.)*.50+map_at(q*8.+.37,360.)*.34+map_at(q*19.+.11,570.)*.16;
 let t=.665-cam.ground.w*.33;
 return smoothstep(t,t+.20,f);
}
fn density(p:vec3f,fine:bool)->f32{
 let h=(p.y-430.)/500.;
 if h<=0.||h>=1.{return 0.;}
 let big=textureSampleLevel(vol,smp,p.xzy/vec3f(819.2,819.2,640.),0.).rg;
 let c=cover(p.xz+(big-.5)*vec2f(260.,-220.)*h);
 if c<=.01{return 0.;}
 let top=mix(.15,1.,c*sqrt(c));let foot=.015+.11*big.g*c;
 let prof=smoothstep(foot,foot+.07,h)*(1.-smoothstep(top*.30,top,h));
 let n=big.r*.56+textureSampleLevel(vol,smp,p.xzy/vec3f(273.067,273.067,240.),0.).r*.44;
 var d=saturate(c*.55+.50)*prof-(1.-n)*.92;
 if d<=-.12{return 0.;}
 if fine{
 let e=textureSampleLevel(vol,smp,p.xzy/vec3f(85.3333,85.3333,78.)-vec3f(0,0,cam.size.z*.02),0.).g;
 let m=textureSampleLevel(vol,smp,p.xzy/vec3f(31.0303,31.0303,30.),0.).g;
 let detail=mix(e,m,.30);d-=(1.-mix(1.-detail,detail,saturate(h*6.)))*.26;
 }
 return saturate(d*2.8);
}
fn shell(mu:f32,h:f32)->f32{
 let b=420000.*mu;return -b+sqrt(max(0.,b*b+h*h+840000.*h));
}
fn hg(mu:f32,g:f32)->f32{return (1.-g*g)/pow(1.+g*g-2.*g*mu,1.5)*.25;}
@compute @workgroup_size(8,8)
fn march(@builtin(global_invocation_id) id:vec3u){
 let p=id.xy;
 if all(p<textureDimensions(shade)){
 let q=(vec2f(p)+.5)*32.;var amount=0.;
 for(var i=0;i<5;i++){amount+=density(vec3f(q.x,430.+500.*(f32(i)+.5)/7.,q.y),false);}
 textureStore(shade,p,vec4f(exp(-amount*.9)));
 }
 let resolved=vec2u(min(ceil(cam.size.xy*.5),vec2f(textureDimensions(sky)*2u)));
 // The resolve cap is twice the march capacity.
 let dims=(resolved+vec2u(1))/2u;
 if any(p>=dims){return;}
 let frame=u32(cam.sun.w);
 let f=frame&3u;
 let sub=vec2u(select(0u,1u,f==1u||f==2u),f&1u);
 let sample_pixel=min(2u*p+sub,resolved-vec2u(1));
 let xy=((vec2f(sample_pixel)+.5)/vec2f(resolved)*2.-1.)*vec2f(1,-1);
 let a=transpose(cam.vp);
 let rd=normalize(a[3].xyz+a[0].xyz*xy.x/dot(a[0].xyz,a[0].xyz)+a[1].xyz*xy.y/dot(a[1].xyz,a[1].xyz));
 let lo=430.-cam.eye.y;let hi=930.-cam.eye.y;
 var start=shell(rd.y,lo);var end=shell(rd.y,hi);
 if lo<=0.{start=0.;end=select(lo/min(rd.y,-.001),hi/max(rd.y,.001),rd.y>0.);}
 if (lo>0.&&rd.y<-.02)||start>=26000.||end<=start{textureStore(sky,p,vec4f(0,0,0,1));return;}
 let dt=min(end-start,5200.)/48.;
 let j=fract(52.9829189*fract(dot(vec2f(p)+5.588238*f32(frame&63u),vec2f(.06711056,.00583715)))+f32((frame>>2u)&31u)*.618034);
 var trans=1.;var color=vec3f(0);var tm=0.;var tw=0.;
 let mu=dot(rd,cam.sun.xyz);let p0=hg(mu,.8)*.55+hg(mu,-.25)*.45;
 let p1=hg(mu,.40)*.6+hg(mu,-.12)*.4;
 let dr=cam.size.z*vec3f(2,0,1)*8192./3600.;
 for(var i=0;i<48&&trans>.015;i++){
 let t=start+dt*(f32(i)+j);
 let w=cam.eye.xyz+rd*t+dr+vec3f(0,t*t/840000.*step(0.,lo),0);
 let d=density(w,true);if d<.005{continue;}
 var s=0.;var last=0.;
 for(var k=1;k<=5;k++){
 let l=9.*pow(2.05,f32(k))-6.;
 s+=density(w+cam.sun.xyz*(last+l)*.5,k<3)*(l-last);last=l;
 }
 s*=.040;let h=saturate((w.y-430.)/500.);
 let c=cam.sun_color.xyz*(p0*exp(-s)*2.2+p1*exp(-s*.42)*1.5+.2375*exp(-s*.14))*mix(1.,1.-exp(-d*6.),.35)
 +cam.ambient.xyz*(.4+.6*h)*(.42+.80*exp(-s*.16))+cam.ground.xyz*.30*(1.-h);
 let alpha=1.-exp(-d*dt*.040);
 color+=trans*alpha*c;tm+=trans*alpha*t;tw+=trans*alpha;trans*=1.-alpha;
 }
 let at=select(start,tm/max(.000001,tw),tw>0.);
 let x=exp(-at*(cam.ambient.w*.55+vec3f(1.2e-5,2.4e-5,5.2e-5)));
 let horizon=mix(vec3f(.046,.086,.185),cam.ambient.xyz*1.75,cam.size.w);
 color=color*x+horizon*(1.-trans)*(1.-x);
 let edge=1.-smoothstep(17000.,26000.,start);
 textureStore(sky,p,vec4f(color*edge,mix(1.,trans,edge)));
}

@group(0) @binding(6) var low:texture_2d<f32>;
@group(0) @binding(7) var history:texture_2d<f32>;
@group(0) @binding(8) var result:texture_storage_2d<rgba16float,write>;
@compute @workgroup_size(8,8)
fn resolve(@builtin(global_invocation_id) id:vec3u){
 let size=min(ceil(cam.size.xy*.5),vec2f(textureDimensions(result)));
 let p=id.xy;
 if any(p>=vec2u(size)){return;}
 let f=u32(cam.sun.w)&3u;
 let sub=vec2u(select(0u,1u,f==1u||f==2u),f&1u);
 let now=all(p==min(2u*(p/2u)+sub,vec2u(size)-vec2u(1)));
 let uv=(vec2f(p)+.5)/size;
 let lp=vec2i(p/2u);
 let limit=vec2i(ceil(size*.5))-1;
 var a=vec4f(1e9);var b=vec4f(-1e9);
 for(var k=0;k<9;k++){
 let v=textureLoad(low,clamp(lp+vec2i(k%3-1,k/3-1),vec2i(0),limit),0);
 a=min(a,v);b=max(b,v);
 }
 var r=select(textureSampleLevel(low,smp,clamp(uv*ceil(size*.5),vec2f(.5),vec2f(limit)+.5)/vec2f(textureDimensions(low)),0.),textureLoad(low,lp,0),now);
 let xy=(uv*2.-1.)*vec2f(1,-1);
 let ax=transpose(cam.vp);
 let rd=normalize(ax[3].xyz+ax[0].xyz*xy.x/dot(ax[0].xyz,ax[0].xyz)+ax[1].xyz*xy.y/dot(ax[1].xyz,ax[1].xyz));
 let pc=cam.prev*vec4f(cam.eye.xyz+rd*5000.,1.);
 if pc.w>0.{
 let pu=pc.xy/pc.w*vec2f(.5,-.5)+.5;
 if all(pu>vec2f(0))&&all(pu<vec2f(1)){
 let h=textureSampleLevel(history,smp,clamp(pu*size,vec2f(.5),size-.5)/vec2f(textureDimensions(history)),0.);
 let pad=(b-a)*.25+.01;
 r=mix(clamp(h,a-pad,b+pad),r,select(.03,.28,now));
 }
 }
 textureStore(result,p,r);
}
