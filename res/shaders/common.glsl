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
    vec4 uGlowL[16]; // moving lights, uHeldP.w of them: position and reach, colour
    vec4 uWet;      // wetness and puddles that a test scene asks for; how far relief and reflections go
    // The weather, see weather_live::uniforms. The whole block has to stay below 16384 bytes.
    vec4 wxGrid, wxOrigin, wxFall, wxSky, wxDrift;
    vec4 wxClimate[289]; // 17 x 17 world cells: cloud, precipitation, extinction, particulate
    uvec4 wxFilm[576];   // 48 x 48 exterior surfaces, 4 columns per vector
    uvec4 wxLand[73];    // the cells of wxClimate: wet, puddles, snow at height 114 and at 200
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
vec4 landCell(int k) { return unpackUnorm4x8(wxLand[k >> 2][k & 3]); }
// What the weather left on the open land of a region: wet, puddles, snow
vec3 landFilm(vec3 wp) {
    vec2 t = clamp((wp.xz - wxGrid.xy) / 128., vec2(0), vec2(15.999)), a = fract(t); ivec2 p = ivec2(t); int k = p.x + p.y * 17;
    vec4 q = mix(mix(landCell(k), landCell(k + 1), a.x), mix(landCell(k + 17), landCell(k + 18), a.x), a.y); return vec3(q.xy, mix(q.z, q.w, clamp((wp.y - 114.) / 86., 0., 1.)));
}
vec3 filmOf(uint c) { return vec3(float(c >> 10 & 127u) / 127., float(c >> 24 & 63u) / 63., float(c >> 17 & 127u) / 127.); }
float beyond(vec2 wp) { vec2 d = abs(wp - wxOrigin.xy - 24.); return smoothstep(16., 23., max(d.x, d.y)); }
// The film of the ground at y, running over into the columns beside it: a branch or a roof keeps its own column dry, without a square edge
vec3 filmMix(vec2 at, float y) {
    vec2 p = at - .5, a = smoothstep(.1, .9, fract(p)), b = floor(p) + .5; vec3 s = vec3(0); float all = 0.;
    for (int i = 0; i < 4; i++) { vec2 o = vec2(i & 1, i >> 1); uint c = surfaceAt(b + o); float d = y - float(c & 1023u); if (c == 0u || d > 1.16) continue;
        vec2 q = mix(1. - a, a, o); float k = q.x * q.y + 1e-4; if (d > -.92) s += filmOf(c) * k; all += k; }
    return s / max(all, 1e-4);
}
// The same for one spot. Close by, every column has its own film and its own roof; further away open says how much sky there is.
vec3 filmOn(vec3 wp, vec3 n, float open) {
    vec3 asked = vec3(uWet.xy, 0.) * open; if (wxGrid.z < .5) return asked; float far = beyond(wp.xz); vec3 land = landFilm(wp) * open, f = vec3(0);
    if (far < 1.) { uint c = surfaceAt(wp.xz - n.xz * .03); float h = float(c & 1023u);
        if (c != 0u && wp.y > h + 1.16) f = land; else if (c != 0u && n.y > .5) f = filmMix(wp.xz, wp.y); else if (c != 0u && wp.y > h - .92) f = filmOf(c);
        else if (abs(n.y) < .7) { c = surfaceAt(wp.xz + n.xz * .6); if (c != 0u && wp.y > float(c & 1023u) - .2) f = vec3(filmOf(c).x, 0., 0.); } } // a wall in the open
    return max(asked, mix(f, land, far));
}
// Whether rain reaches this water
float rainOn(vec3 wp, float open) {
    if (wxGrid.z < .5) return open; uint c = surfaceAt(wp.xz); return mix(c != 0u && wp.y > float(c & 1023u) - 1.25 ? 1. : 0., open, beyond(wp.xz));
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
