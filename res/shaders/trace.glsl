// Voxel ray tracing over a 256 x 512 x 256 window that wraps around the camera. Positions are relative to the camera's block (rel + uCamF).
// Palette: x = rgb | type << 24 (0 air, 1 smooth ground, 2 block, 3 leaves, 4 light source) | ground texture layer << 27, y = emitted rgb | level << 24
layout(std430, binding = 9) readonly buffer Palette { uvec2 pal[384]; };
/* Blocks 79, 252 and 253 carry the material library, see Blocks.what and Blocks.shape. */
bool isLib(uint v) { uint i = v & 255u; return i == 79u || i == 252u || i == 253u; }
uint pid(uint v) { return isLib(v) ? 256u + (v >> 8 & 127u) : v & 255u; }
uint form(uint v) { uint i = v & 255u, h = v >> 15 & 1u; if ((i == 252u || i == 253u) && (pal[pid(v)].x >> 27 & 1u) != 0u) return i - 240u; return i == 79u ? h : i == 252u ? 3u + h : i == 253u ? 5u + h : v >> 8 & 127u; }
layout(std430, binding = 6) readonly buffer LightCells { uint lightCell[]; }; // 32^3 cells of 8 blocks: count, then up to 15 light numbers
layout(std430, binding = 7) readonly buffer LightList { ivec4 lightPos[]; };  // block xyz, rgb | level << 24
struct Hit { bool hit; float t; vec3 n; uint id; };
uint voxAt(ivec3 c) { return (c.y < 0 || c.y > 511) ? 0u : texelFetch(uVox, c.yxz & WRAP.yxz, 0).r; }
uint vtype(uint v) { uint t = pal[pid(v)].x >> 24 & 7u; return t == 1u && (v & 0x8000u) != 0u ? 2u : t; }
float denAt(vec3 p) { return texture(uDen, (p + vec3(uCamI.xyz & WRAP)).yxz / VOL).r; }
vec4 litAt(vec3 p) { vec4 l = texture(uLit, (p + vec3(uCamI.xyz & WRAP)).yxz / VOL); return vec4(l.rgb / max(l.a, .08), l.a); }
float hitShape(uint s, vec3 lo, vec3 o, vec3 d, float t0, float t1, inout vec3 n) { // partial blocks; returns entry distance or -1
    if (s == 0u || s >= 3u && s <= 6u || s >= 15u) return t0; if (s >= 11u) return -1.;
    vec3 pn = s == 1u ? vec3(0, 1, 0) : s == 2u ? vec3(0, -1, 0) : s == 7u ? vec3(-1, 1, 0) : s == 8u ? vec3(1, 1, 0) : s == 9u ? vec3(0, 1, -1) : vec3(0, 1, 1); float k = s == 1u ? .5 : s == 2u ? -.5 : s == 7u || s == 9u ? 0. : 1.;
    float a = dot(o + d * t0 - lo, pn) - k; if (a <= 0.) return t0; float b = dot(o + d * t1 - lo, pn) - k; if (b > 0.) return -1.; n = normalize(pn); return mix(t0, t1, a / (a - b));
}
Hit trace(vec3 o, vec3 d, float tmax, int steps, float rnd) {
    Hit h; h.hit = false; h.t = tmax; h.n = -d; h.id = 0u; vec3 sg = vec3(d.x < 0. ? -1. : 1., d.y < 0. ? -1. : 1., d.z < 0. ? -1. : 1.), id = sg / max(abs(d), 1e-6); float t = 0.; vec3 n = -d; float cy = float(uCamI.y);
    for (int i = 0; i < steps; i++) {
        vec3 p = o + d * (t + 1e-3); if (t > tmax || p.y + cy >= 512. || p.y + cy < 0.) break; ivec3 c = ivec3(floor(p)) + uCamI.xyz; uint occ = texelFetch(uBrick, (c.yxz & WRAP.yxz) >> 2, 0).r;
        if (occ == 0u) { vec3 e = (vec3(((c >> 2) << 2) - uCamI.xyz) + max(sg, 0.) * 4. - o) * id; float te = min(e.x, min(e.y, e.z)); n = -sg * vec3(lessThanEqual(e, vec3(te))); t = max(te, t + 1e-3); continue; }
        vec3 lo = vec3(c - uCamI.xyz), e = (lo + max(sg, 0.) - o) * id; float te = min(e.x, min(e.y, e.z)); uint v = voxAt(c), ty = vtype(v);
        if (ty == 2u) { vec3 m = n; float q = hitShape(form(v), lo, o, d, t, te, m); if (q >= 0.) { h.hit = true; h.t = q; h.n = m; h.id = v; return h; } }
        else if (ty == 4u) { float q = dot(lo + .5 - o, d); vec3 w = o + d * q - lo - .5; if (dot(w, w) < .09 || (pal[v & 255u].y >> 24) == 14u && (v & 255u) == 31u) { h.hit = true; h.t = max(t, q - .2); h.n = -d; h.id = v; return h; } }
        else if (ty == 3u && fract(rnd + float(i) * .618034) < .5) { h.hit = true; h.t = mix(t, te, .5); h.n = normalize(n - d * .5); h.id = v; return h; }
        if ((occ & 2u) != 0u) {
            float m = mix(t, te, .5), dm = denAt(o + d * m), de = denAt(o + d * te);
            if (dm > 0. || de > 0.) {
                float a = dm > 0. ? t : m, b = dm > 0. ? m : te; for (int k = 0; k < 4; k++) { float q = .5 * (a + b); if (denAt(o + d * q) > 0.) b = q; else a = q; } vec3 hp = o + d * b; const vec2 E = vec2(.6, 0);
                vec3 g = vec3(denAt(hp - E.xyy) - denAt(hp + E.xyy), denAt(hp - E.yxy) - denAt(hp + E.yxy), denAt(hp - E.yyx) - denAt(hp + E.yyx)); h.hit = true; h.t = b; h.n = dot(g, g) > 1e-7 ? normalize(g) : n;
                uint w = voxAt(ivec3(floor(hp - h.n * .5)) + uCamI.xyz); if (vtype(w) != 1u) w = voxAt(ivec3(floor(hp - vec3(0, .7, 0))) + uCamI.xyz); h.id = vtype(w) == 1u ? w : 3u; return h;
            }
        }
        n = -sg * vec3(lessThanEqual(e, vec3(te))); t = max(te, t + 1e-4);
    } return h;
}
// Colour that stained glass gives to the light behind it. The dark lead between the pieces lets nothing through.
vec3 stain(vec3 a) { return min(a * (1.1 + a * 7.), vec3(1)); }
// What a ray keeps of its light on the way through glass, crystal and ice. Panes count each, blocks of one material together.
vec3 through(vec3 o, vec3 d, float tmax, int steps, float lod) {
    vec3 T = vec3(1), sg = vec3(d.x < 0. ? -1. : 1., d.y < 0. ? -1. : 1., d.z < 0. ? -1. : 1.), id = sg / max(abs(d), 1e-6), n = vec3(0, 1, 0); float t = 0., cy = float(uCamI.y); uint was = 0u;
    for (int i = 0; i < steps; i++) {
        vec3 p = o + d * (t + 1e-3); if (t > tmax || p.y + cy >= 512. || p.y + cy < 0.) break; ivec3 c = ivec3(floor(p)) + uCamI.xyz; uint occ = texelFetch(uBrick, (c.yxz & WRAP.yxz) >> 2, 0).r;
        if ((occ & 4u) == 0u) { vec3 e = (vec3(((c >> 2) << 2) - uCamI.xyz) + max(sg, 0.) * 4. - o) * id; float te = min(e.x, min(e.y, e.z)); n = -sg * vec3(lessThanEqual(e, vec3(te))); t = max(te, t + 1e-3); was = 0u; continue; }
        vec3 lo = vec3(c - uCamI.xyz), e = (lo + max(sg, 0.) - o) * id; float te = min(e.x, min(e.y, e.z)); uint v = voxAt(c), q = isLib(v) ? pid(v) : 0u, how = q > 0u ? pal[q].x >> 28 & 7u : 0u;
        if (how > 0u && how != 6u) {
            uint s = form(v); float at = t; bool hit = v != was; vec3 m = n;
            if (s >= 12u) { int k = s == 12u ? 2 : 0; at = (lo[k] + .5 - o[k]) * id[k]; hit = at >= t && at <= te && at < tmax; m = vec3(0); m[k] = 1.; } else if (s == 1u) hit = hit && min(o.y + d.y * t, o.y + d.y * te) - lo.y < .5;
            if (hit) { vec3 a = o + d * at - lo; vec2 uv = abs(m.x) > .5 ? vec2(a.z, 1. - a.y) : abs(m.y) > .5 ? a.xz : vec2(a.x, 1. - a.y); T *= how == 2u && uPl.w > 0. ? stain(lin(textureLod(uTex, vec3(uv, uPl.w + float(q - 256u)), lod).rgb)) : lin(unpackUnorm4x8(pal[q].y).rgb); if (max(T.r, max(T.g, T.b)) < .01) return vec3(0); }
            was = s < 12u ? v : 0u;
        } else was = 0u;
        n = -sg * vec3(lessThanEqual(e, vec3(te))); t = max(te, t + 1e-4);
    } return T;
}
vec3 voxCol(uint v) { return lin(unpackUnorm4x8(pal[pid(v)].x).rgb); }
vec3 voxGlow(uint v) { uint e = pal[pid(v)].y; float l = float(e >> 24) / 15.; return lin(unpackUnorm4x8(e).rgb) * l * l; }
// Light leaving a surface a ray has hit: sun with a shadow-map test, flood-filled light as the next bounce, and glow.
vec3 hitLight(vec3 hp, vec3 n, uint id, float noise) {
    vec3 rel = hp - uCamF.xyz + n * .3, a = voxCol(id); vec4 l = litAt(hp + n * .6); float nl = max(dot(n, uSun.xyz), 0.); vec3 s = nl > 0. ? uSunCol.rgb * nl * shadowAt(rel, n, .6, noise) : vec3(0);
    return a * (s + mix(uGnd.rgb, uAmb.rgb, n.y * .5 + .5) * l.x * l.x + WARM * l.y * l.y * 1.1 + COOL * l.z * l.z) + voxGlow(id) * 5.;
}
