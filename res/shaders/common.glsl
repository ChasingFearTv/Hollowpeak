// Shared by every program. The Frame block mirrors engine.gfx.Frame; Obj mirrors engine.gfx.Scene.
layout(std140, binding = 0) uniform Frame {
    mat4 uVP, uVPn, uInv, uPrev, uSh[4];
    vec4 uCam;      // camera world position, time
    vec4 uCamF;     // fractional camera position; w: depth from which on characters are the viewer's own arms, 0 without
    ivec4 uCamI;    // whole-block camera position, frame number
    vec4 uSun;      // direction to the light, day factor
    vec4 uSunCol, uAmb, uGnd, uZen, uHor, uGlow; // sun or moon light, sky light, light from the ground, night sky above and at the horizon, sunlight outside the air
    vec4 uSunR;     // direction to the real sun, star visibility
    vec4 uFog;      // density, cave amount, underwater, sun shaft strength
    vec4 uHeld, uHeldP; // light carried by the player: colour + radius, position
    vec4 uSel;      // targeted block centre, break progress (-1 none)
    vec4 uWind;     // direction xy, strength, flat-shade switch
    vec4 uRes;      // render size, 1 / render size
    vec4 uMisc;     // grass distance, foliage distance, exposure, held-item flag
    vec4 uOpt;      // ray-traced light, ray-traced shadows, ray-traced reflections, ambient occlusion
    vec4 uRT;       // rays, steps, bounce strength, range
    vec4 uPost;     // bloom, saturation, sharpen, outline
    vec4 uWater;    // sea level, cloud cover, cloud base, cloud top
    vec4 uPl;       // player position, first texture layer of the material library
    vec4 uAir;      // haze per metre, valley mist per metre, height of the mist, thin near haze that shows sun rays
    vec4 uFogR;     // depth of the fog volume, cloud shadow strength, high thin clouds, land made of blocks
    vec4 uMap;      // mist map: origin x and z, 1 / size, present
    // Last member of the original layout. Keep renderer.rs and weather_live::uniforms in sync.
    vec4 uGlowL[16];
    vec4 wxGrid, wxOrigin, wxFall, wxSky, wxDrift;
    vec4 wxClimate[289]; // 17 x 17 world cells: cloud, precipitation, extinction, particulate
    uvec4 wxFilm[576]; // 48 x 48 exterior surfaces, 4 columns per vector
 // moving lights, uHeldP.w of them: position and reach, colour
};
vec4 frontAt(vec2 wp) {
    if(wxGrid.z<.5) return vec4(uWater.y,0,0,0);
    vec2 t=clamp((wp-wxGrid.xy)/128.,vec2(0),vec2(15.999));
    ivec2 p=ivec2(t); vec2 a=fract(t); int k=p.x+p.y*17;
    return mix(mix(wxClimate[k],wxClimate[k+1],a.x),mix(wxClimate[k+17],wxClimate[k+18],a.x),a.y);
}
uint surfaceAt(vec2 wp) {
    ivec2 q=ivec2(floor(wp-wxOrigin.xy));
    if(wxGrid.z<.5||any(lessThan(q,ivec2(0)))||any(greaterThanEqual(q,ivec2(48))))return 0u;
    int i=q.x+q.y*48;
    return wxFilm[i>>2][i&3];
}
vec2 stormDrift(){return wxGrid.z>.5 ? -wxDrift.xy : uCam.w * vec2(2.,1.) * 8192. / 3600.;}
struct Obj { ivec4 org; vec4 scale, bmin, bmax; uvec4 a, b, c; }; // org.w 0 near mesh, 1 mid tile, 2 far tile
// a: baseVertex firstIndex solid cut | b: water grassOff grassN leafOff | c: leafN dark - -
const ivec3 WRAP = ivec3(255, 511, 255); const vec3 VOL = vec3(512, 256, 256); // the voxel window around the camera wraps; its textures are stored y, x, z
const float PI = 3.14159265, TAU = 6.2831853;
float sat(float x) { return clamp(x, 0., 1.); }
vec3 sat(vec3 x) { return clamp(x, 0., 1.); }
float luma(vec3 c) { return dot(c, vec3(.2126, .7152, .0722)); }
vec3 lin(vec3 c) { return c * c * (c * .305306 + .682171) + c * .012523; }
float hash1(uint n) { n = (n << 13) ^ n; n = n * (n * n * 15731u + 789221u) + 1376312589u; return float(n & 0x7fffffffu) / float(0x7fffffff); }
float hash12(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float hash13(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
float ign(vec2 p) { p += 5.588238 * float(uCamI.w & 63); return fract(52.9829189 * fract(dot(p, vec2(.06711056, .00583715)))); }
vec2 octE(vec3 n) { n /= abs(n.x) + abs(n.y) + abs(n.z); vec2 p = n.xz; if (n.y < 0.) p = (1. - abs(p.yx)) * vec2(p.x >= 0. ? 1. : -1., p.y >= 0. ? 1. : -1.); return p; }
vec3 octD(vec2 p) { vec3 n = vec3(p.x, 1. - abs(p.x) - abs(p.y), p.y); if (n.y < 0.) n.xz = (1. - abs(n.zx)) * vec2(n.x >= 0. ? 1. : -1., n.z >= 0. ? 1. : -1.); return normalize(n); }
vec2 octU(uint v) { return max(vec2(int(v << 16) >> 16, int(v) >> 16) / 32767., -1.); }
vec3 relOf(ivec3 org) { return vec3(org - uCamI.xyz) - uCamF.xyz; }
vec3 relAt(vec2 uv, float z) { vec4 p = uInv * vec4(uv * 2. - 1., z, 1.); return p.xyz / p.w; } // depth is reversed: 1 near, 0 far
vec3 dirAt(vec2 uv) { vec4 a = uInv * vec4(uv * 2. - 1., .5, 1.); return normalize(a.xyz / a.w); }
// how much of a foliage list is drawn at a distance; the remaining pieces grow to cover the gaps
float keepLeaf(float d) { return clamp(uMisc.y * 48. / max(d, 1.), .16, 1.); }
float keepGrass(float d) { return clamp(1.15 - d / (uMisc.x * .62), .12, 1.); }
