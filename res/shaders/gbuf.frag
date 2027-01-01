#include "common.glsl"
#include "tex.glsl"
#include "labpbr.glsl"
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
layout(std430, binding = 9) readonly buffer Palette { uvec2 pal[256]; }; // see trace.glsl
layout(binding = 24) uniform sampler2DArray uGround;                      // close-up textures of natural materials: colour factor * .5, height
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1; layout(location = 2) out vec4 o2; layout(location = 3) out vec4 o3;
uint row; // of the material, see labRow
/* Textures laid on from three sides. Sides with no weight are not read at all, see the weights in main. */
vec4 tri(vec3 p, vec3 w, vec3 gx, vec3 gy) {
    vec4 c = vec4(0);
    if (w.x > 0.) c += textureGrad(uPaint, p.zy, gx.zy, gy.zy) * w.x;
    if (w.y > 0.) c += textureGrad(uPaint, p.xz, gx.xz, gy.xz) * w.y;
    if (w.z > 0.) c += textureGrad(uPaint, p.xy, gx.xy, gy.xy) * w.z;
    return c;
}
// Continuous low-frequency displacement in world space, shared by the surface
// and the parallax ray. The two scales break up straight rows of identical outcrops.
vec3 terrainUV(vec3 p, float layer) {
    // Bound the gradients: high frequency grain here would stretch a texel into a stripe.
    vec3 d = .31*sin(p.zxy*.57 + p.yzx*.29) + .18*sin(p.yzx*.81-p.xyz*.19);
    if (layer==5. || layer==6.) d.y *= .27;
    return d;
}
float groundShine(float layer, float z, vec3 color) {
    float base = layer==9. ? .65 : layer==5. ? .24 : layer==4. || layer==10. ? .15 :
                 layer==15. ? .65 : layer==0. || layer==8. ? .055 : .084;
    return base * mix(.42,1.13,smoothstep(.17,.79,z)) * mix(.8,1.1,sat(luma(color)));
}
// Directional surfaces slide along the grain only. UV offsets are continuous
// along a course, never derived from the camera or a screen-space random seed.
vec2 variation(vec3 world, vec3 N, vec2 uv, int layer) {
    vec2 p = abs(N.y)>.6 ? world.xz : vec2(abs(N.x)>.6 ? world.z : world.x, world.y);
    vec2 flow = .58*sin(p.yx*1.29+p*.74+float(layer)) + .35*sin(p*.93-p.yx*.47);
    bool boards = layer>=26 && layer<=30;
    bool wall = layer>=31 && layer<=35;
    if (wall || boards || layer==40 || layer==41 || layer==46) {
        float row = floor(p.y);
        float shift = wall || boards ? hash12(vec2(row, float(layer))) : 0.;
        if (boards || wall) {
            // Vary widths over long runs. Interpolate between hashed offsets at
            // metre boundaries so the two sides of each joint use the same UV.
            vec2 key = vec2(floor(p.x),row+37.*float(layer));
            float segment = mix(hash12(key),hash12(key+vec2(1.,0.)),smoothstep(0.,1.,fract(p.x)));
            shift += (segment-.5)*(boards ? .36 : .29);
        }
        // Preserve the outer mortar line. A continuous offset along the course
        // reduces the exact one-metre repetition without bending the horizontal joints.
        uv.x += shift + flow.x*(boards ? .23 : wall ? .12 : .07);
    } else if (layer>=18 && layer<=23) {
        // Both faces meeting at a corner must use the very same height offset.
        uv.y += .20*sin(world.y*.85+world.x*.6+world.z*.9) - .32*world.y;
        uv.x += .071*sin(world.x*1.19+world.z*.98+.42*world.y);
    }
    else if (layer==36 || layer==38 || layer==42 || layer==54)
        uv += flow*(layer==42 ? .024 : .19);
    return uv;
}
/* Layered rock seen from above shows broken stone, not stripes. */ float flat_(float l) { return l == 5. || l == 6. ? 4. : l; }
vec4 gtriG(vec3 p, vec3 w, float l, vec3 gx, vec3 gy) {
    vec4 c = vec4(0);
    if (isBed(l)) {
        if (w.x > 0.) c += bedColour(l, p.zy, gx.zy, gy.zy) * w.x;
        if (w.y > 0.) c += bedColour(l, p.xz, gx.xz, gy.xz) * w.y;
        if (w.z > 0.) c += bedColour(l, p.xy, gx.xy, gy.xy) * w.z;
        return c;
    }
    if (w.x > 0.) c += textureGrad(uGround, vec3(p.zy, l), gx.zy, gy.zy) * w.x;
    if (w.y > 0.) c += textureGrad(uGround, vec3(p.xz, flat_(l)), gx.xz, gy.xz) * w.y;
    if (w.z > 0.) c += textureGrad(uGround, vec3(p.xy, l), gx.xy, gy.xy) * w.z;
    return c;
}
uint smoothAt(ivec3 c) { if (c.y < 0 || c.y > 511) return 0u; uint v = texelFetch(uVox, c.yxz & WRAP.yxz, 0).r; return (v & 0x8000u) == 0u && (pal[v & 255u].x >> 24 & 7u) == 1u ? v & 255u : 0u; }
vec3 bump(vec3 N, float h, float k) { vec3 px = dFdx(i.rel), py = dFdy(i.rel); float hx = dFdx(h), hy = dFdy(h); vec3 r1 = cross(py, N), r2 = cross(N, px); float det = dot(px, r1); vec3 g = sign(det) * (hx * r1 + hy * r2), r = abs(det) * N - clamp(k, 0., 1.) * g; float l = dot(r, r); return l > 1e-30 && l < 1e30 ? r * inversesqrt(l) : N; }
/* How rough all blocks are, built and natural: depth of their relief and strength of their bumps. The user found 1 too rough. */ const float ROUGH = .5;
/* Height of the close-up ground texture, only from the planes that matter here. */
float ground(vec3 p, vec3 w, float l, float lod) { float h = 0.; if (isBed(l)) { uint r = labRow(bedOf(l)); lod = max(lod - 1., 0.); if (w.x > .08) h += bedHigh(labHeight(r, p.zy, lod)) * w.x; if (w.y > .08) h += bedHigh(labHeight(r, p.xz, lod)) * w.y; if (w.z > .08) h += bedHigh(labHeight(r, p.xy, lod)) * w.z; return h; } if (w.x > .08) h += textureLod(uGround, vec3(p.zy, l), lod).a * w.x; if (w.y > .08) h += textureLod(uGround, vec3(p.xz, flat_(l)), lod).a * w.y; if (w.z > .08) h += textureLod(uGround, vec3(p.xy, l), lod).a * w.z; return h; }
/* Slope of a bed as its own picture has it, turned into the world, and what it is made of. */
vec3 bedSlope(vec3 p, vec3 w, float l, vec3 gx, vec3 gy) {
    uint r = labRow(bedOf(l)); vec3 n = vec3(0);
    if (w.x > .08) n.zy += labRelief(r, p.zy, gx.zy, gy.zy).xy * w.x;
    if (w.y > .08) n.xz += labRelief(r, p.xz, gx.xz, gy.xz).xy * w.y;
    if (w.z > .08) n.xy += labRelief(r, p.xy, gx.xy, gy.xy).xy * w.z;
    return n;
}
vec4 bedSpec(vec3 p, vec3 w, float l, vec3 gx, vec3 gy) { uint r = labRow(bedOf(l)); return w.y > .4 ? labSpec(r, p.xz, gx.xz, gy.xz) : w.x > w.z ? labSpec(r, p.zy, gx.zy, gy.zy) : labSpec(r, p.xy, gx.xy, gy.xy); }
/* Lets the eye look into the ground: p moves to where the view meets the relief. Returns how much the relief shades itself. deep is in metres. */
float sink(inout vec3 p, vec3 w, float l, vec3 n, float deep, float lod) {
    vec3 v = normalize(-i.rel); float z = max(dot(v, n), .18); int S = int(mix(14., 6., z)); vec3 st = -(v - n * dot(v, n)) / z * deep * ROUGH * .36 / float(S); float was = 1., at = 1., hw = 1., h = ground(p, w, l, lod);
    for (int k = 0; k < S && h < at; k++) { was = at; hw = h; at -= 1. / float(S); p += st; h = ground(p, w, l, lod); } if (at < 1.) { float a = h - at, b = was - hw, t = a / max(a + b, 1e-4); p -= st * t; h = mix(h, hw, t); }
    float s = dot(uSun.xyz, n); if (s < .05) return 0.; vec3 e = (uSun.xyz - n * s) / max(s, .25) * deep * ROUGH * .36; float o = 0.; for (int k = 1; k < 6; k++) { float t = float(k) / 6.; o = max(o, ground(p + e * t * (1. - h), w, l, lod) - mix(h, 1., t)); } return smoothstep(.03, .28, o);
}


/* Relief of block faces. tu and tv are the ways the texture runs, in metres. Moves uv to where the eye really meets the surface; returns how much the relief shades itself from the sun. */
float relief(inout vec2 uv, vec2 gx, vec2 gy, vec3 tu, vec3 tv, vec3 n, float deep) {
    float lod = max(0., log2(max(length(gx), length(gy)) * float(textureSize(uDeep, 0).x))); vec3 v = normalize(-i.rel); vec2 e = vec2(dot(v, tu) / dot(tu, tu), dot(v, tv) / dot(tv, tv)); float z = max(dot(v, n), .16); int S = int(mix(18., 7., z) * mix(2., 1., smoothstep(1.5, 5., length(i.rel)))); vec2 st = -e / z * deep / float(S);
    float was = 1., at = 1., hw = 1., h = labHeight(row, uv, lod); for (int k = 0; k < S && h < at; k++) { was = at; hw = h; at -= 1. / float(S); uv += st; h = labHeight(row, uv, lod); } float a = h - at, b = was - hw; if (at < 1.) { float t = a / max(a + b, 1e-4); uv -= st * t; h = mix(h, hw, t); }
    float s = dot(uSun.xyz, n); if (s < .05) return 0.; e = vec2(dot(uSun.xyz, tu) / dot(tu, tu), dot(uSun.xyz, tv) / dot(tv, tv)) / max(s, .22) * deep; float o = 0.; for (int k = 1; k < 7; k++) { float t = float(k) / 7.; o = max(o, labHeight(row, uv + e * t * (1. - h), lod) - mix(h, 1., t)); } return smoothstep(.02, .22, o);
}
/* Distant land is a plain surface, but the world is made of blocks: a block is solid when its middle lies below the surface. Walks along the view to the block that would be seen and returns the way its face looks; id is a number of its own. */
vec3 blockFace(vec3 N, out float id) {
    vec3 d = normalize(i.rel), p0 = i.rel + uCamF.xyz, sg = vec3(d.x < 0. ? -1. : 1., d.y < 0. ? -1. : 1., d.z < 0. ? -1. : 1.), inv = sg / max(abs(d), 1e-4); float back = .87 / max(-dot(d, N), .12); vec3 o = p0 - d * back, c = floor(o), e = (c + max(sg, 0.) - o) * inv, da = abs(inv), n = N; float plane = dot(N, p0);
    for (int k = 0; k < 14; k++) { if (dot(N, c + .5) < plane) break; if (e.x < e.y && e.x < e.z) { c.x += sg.x; e.x += da.x; n = vec3(-sg.x, 0, 0); } else if (e.y < e.z) { c.y += sg.y; e.y += da.y; n = vec3(0, -sg.y, 0); } else { c.z += sg.z; e.z += da.z; n = vec3(0, 0, -sg.z); } }
    ivec3 q = ivec3(c) + uCamI.xyz; id = hash1(uint(q.x * 7919 ^ q.y * 104729 ^ q.z * 1299709)); return n;
}
/* Mountains seen from afar: cracked rock whose detail keeps its size on the screen at every distance, bare where it is steep, with snow on the ledges and in the gullies. snow: see Gen.white. Returns how much of the ground is bare rock. */
float crags(inout vec3 col, inout vec3 N, vec3 wp, vec3 w, vec3 dx, vec3 dy, float dist, float snow, float rock, float soft, float macro) {
    float px = dist * length(uInv[1].xyz) * 2. * uRes.w, e = log2(max(px * 330., 24.)), f = fract(e), P = exp2(floor(e)); vec3 G = N, warp = 1.7 * sin(wp.zxy * .013 + wp.yzx * .007);
    vec3 k = vec3(.94, .80, 1.06) / P; vec4 a0 = gtriG(wp * k + warp * .1, w, 4., dx * k, dy * k), a1 = gtriG(wp * k * .5 + warp * .1, w, 4., dx * k * .5, dy * k * .5), t = mix(a0, a1, f);
    vec3 kb = vec3(1.1, .62, .9) * exp2(-floor(e * .5) * 2.) * .23; vec4 b = gtriG(wp.zyx * kb + .37, w.zyx, 5., dx.zyx * kb, dy.zyx * kb);
    float h = t.a * .62 + b.a * .38, up = G.y + (h - .5) * .55 + (macro - .5) * .22, bare = max(smoothstep(.66, .50, up), smoothstep(.35, .65, rock + (h - .5) * .8));
    vec3 c0 = i.col.rgb, st = c0.r > c0.g * 1.22 ? c0 : vec3(.47, .465, .455); float lum = luma(c0); vec3 r = st * mix(vec3(1), t.rgb * 2., .85) * mix(.62, 1.22, smoothstep(.15, .85, b.a)) * mix(.86, 1.12, macro) * mix(.70, 1.06, smoothstep(.12, .55, t.a));
    float white = smoothstep(.42, .56, snow + (h - .5) * .22 + (macro - .5) * .3) , ledge = white * mix(1., smoothstep(.36, .56, G.y + (.55 - h) * .75), bare); vec3 sn = vec3(.90, .93, .975) * mix(.86, 1.03, smoothstep(.1, .8, h));
    vec3 land = col; if (snow > .02) { float q = smoothstep(.72, .86, lum) * (1. - white); land = mix(land, vec3(.40, .42, .28) * mix(.8, 1.15, macro), q * .8); } /* the coarse mesh had painted snow here */ land *= mix(.86, 1.10, h);
    col = mix(mix(land, r, bare), sn, ledge); N = bump(G, (t.a * .60 + b.a * .9) * P * .062 * mix(.22, 1., bare * (1. - ledge * .6)), .95); return bare * (1. - ledge);
}
/* How much water natural ground takes up, and how much light wanders through it, as in LabPBR */
float groundInside(float l) { return (l == 9. ? 170. : l == 3. ? 120. : l == 4. || l == 5. || l == 6. || l == 10. ? 20. : l == 2. ? 48. : 50.) / 255.; }
void main() {
    vec3 wp = i.rel + uCam.xyz; float dist = length(i.rel);
    if (covered(i.rel, i.lod)) discard; // distant tiles give way to finished near geometry
    vec3 N = dot(i.nor, i.nor) > 1e-8 ? normalize(i.nor) : vec3(0, 1, 0), col = i.col.rgb; if (i.flag == 6 && !gl_FrontFacing) N = N; vec4 lt = i.lt; float glow = i.col.a, gloss = 0.; int mat = M_GROUND; float bareRock = 0., rock0 = i.mat.y, occ = 1., f0 = 10. / 255., inside = 40. / 255., lab = 1.; vec3 N0 = N; float near2 = uWet.z * .5; /* how far the relief of surfaces is worked out */
    vec3 w = pow(abs(N), vec3(6.)); w /= w.x + w.y + w.z; w = max(w - .03, 0.); w /= w.x + w.y + w.z;
    if (i.flag == 0 || i.flag == 3 && i.layer == 0) {
        float fd = smoothstep(60., 320., dist); float fb = smoothstep(30., 200., dist); vec3 dx = dFdx(i.rel), dy = dFdy(i.rel); vec4 a = vec4(0), b = vec4(0); if (fd < 1.) a += tri(wp * .0469, w, dx * .0469, dy * .0469) * (1. - fd); if (fd > 0.) a += tri(wp * .0072, w, dx * .0072, dy * .0072) * fd; if (fb < 1.) b += tri(wp * .1875, w, dx * .1875, dy * .1875) * (1. - fb); if (fb > 0.) b += tri(wp * .0237, w, dx * .0237, dy * .0237) * fb; float near = exp(-dist * .012), grass = i.mat.x, rock = i.flag == 3 ? 0. : i.mat.y, soft = i.mat.z, bark = i.lod > 0 ? 0. : i.mat.w;
        if (i.flag == 0) {
            float dab = smoothstep(.42, .60, b.r); vec3 cg = col * mix(.84, 1.14, a.r) * mix(.94, 1.06, dab); cg = mix(cg, cg * vec3(1.10, 1.06, .82), smoothstep(.5, .8, a.b));
            float s = wp.y * .21 + a.r * 2.1, band = texture(uPaint, vec2(s * .125, .37)).r, crack = smoothstep(.02, .13, b.g); float seam = smoothstep(.0, .07, a.g); vec3 cr = col * mix(.80, 1.16, band) * mix(.90, 1.07, smoothstep(.40, .62, b.r)) * mix(.78, 1.02, mix(1., seam, .15 + .85 * near)) * mix(.96, 1.04, b.b); crack = seam; cr = mix(cr, cr * vec3(1.06, 1.1, .98) + .03, smoothstep(.35, .9, N.y) * .7);
            float rip = texture(uPaint, wp.xz * vec2(.11, .045) + a.r * .2).b; vec3 cs = col * mix(.92, 1.07, a.r) * mix(.95, 1.05, rip) * mix(.97, 1.03, b.r);
            vec4 q = vec4(.5); vec3 cb = col; if (bark > 0.) { const vec3 K1 = vec3(.16, .021, .16), K2 = vec3(.3, .05, .3); q = tri(wp * K1, w, dx * K1, dy * K1); cb = col * mix(.58, 1.25, q.r) * mix(.8, 1.1, smoothstep(.02, .2, tri(wp * K2, w, dx * K2, dy * K2).g)); cb = mix(cb, vec3(.35, .5, .25), smoothstep(.55, .8, a.r) * smoothstep(-.2, .7, N.y) * .7); }
            float tw = grass + rock + soft + bark + 1e-4; col = (cg * grass + cr * rock + cs * soft + cb * bark) / tw; float far = smoothstep(60., 150., dist), rk0 = rock / tw, real = max(smoothstep(.02, .15, grass / tw), smoothstep(.05, .20, 1. - N.y)); /* lake beds are neither turf nor steep and stay soft */ vec4 f1 = vec4(.5); if (far > 0.) { // far away rock and turf keep a crisp, ragged border and rock keeps its ledges
                const vec3 K3 = vec3(1., .7, 1.) * .0137; f1 = tri(wp * K3, w, dx * K3, dy * K3); float r = rock / tw, s2 = smoothstep(.36, .60, r + (f1.r * .55 + a.r * .45 - .5) * 1.1); if (r > .02 && r < .98 && real > 0.) { vec3 c0 = i.col.rgb, st = c0.r > c0.g * 1.22 ? c0 : vec3(.50, .49, .47) * mix(.9, 1.1, a.r), other = clamp((c0 - st * r) / max(1. - r, .22), c0 * .55, min(c0 * 1.7, vec3(1))); vec3 c1 = mix(other * mix(.88, 1.10, a.r), st * mix(.84, 1.12, band), s2); col = mix(col, c1, far * real * (1. - bark / tw)); rock = mix(rock, s2, far * real); }
                col *= mix(1., mix(.80, 1.14, smoothstep(.25, .72, f1.r * .6 + a.r * .4)), far * rock); }
            float h = far * real * smoothstep(.35, .8, min(rk0, rock)) * (f1.r * 9. + a.r * 2.6 + band * 1.5) * .55 + (rock * (crack * .05 + smoothstep(.35, .65, b.r) * .16 + a.r * .30 + band * .14) + soft * rip * .035 + bark * q.r * .25 + grass * b.r * .05) * near * ROUGH; N = bump(N, h, .9);
            // close up, every material has its own texture; the voxel behind the surface decides which, with a wobbly border
            if (i.lod > 0 && wp.y > uWater.x + 1.) bareRock = crags(col, N0, wp, w, dx, dy, dist, i.mat.w, rock0, soft, f1.r); if (i.lod > 0 && wp.y > uWater.x + 1.) N = N0;
            float cl = i.lod == 0 ? smoothstep(112., 84., dist) : 0.;
            if (cl > 0.) {
                vec4 j = texture(uPaint, wp.xz * .23 + wp.y * .19), j2 = texture(uPaint, wp.zy * .21 + .37); vec3 q = i.rel + uCamF.xyz - N * .36 + (vec3(j.r, j2.b, j2.r) - .5) * vec3(1.5, .5, 1.5) + (vec3(j.b, j2.g, j.g) - .5) * .22; ivec3 c = ivec3(floor(q)) + uCamI.xyz; uint v = smoothAt(c); if (v == 0u) v = smoothAt(c - ivec3(0, 1, 0)); if (v == 0u) v = smoothAt(ivec3(floor(i.rel + uCamF.xyz - N * .8)) + uCamI.xyz);
                if (N.y > .45) { uint up = smoothAt(c + ivec3(0, 1, 0)); if (up != 0u) v = up; }
                if (v != 0u) {
                    uint px = pal[v].x; float l = v >= 198u && v < 222u && look[1535] != 0u ? float(v) - 182. : float(px >> 27), lk = bedLike(l); bool turf = l == 0.; vec3 pc = unpackUnorm4x8(px).rgb, base = i.col.rgb; float same = 1. - smoothstep(.05, .22, length(base / (luma(base) + .05) - pc / (luma(pc) + .05)) * .5 + abs(luma(base) - luma(pc)) * .6); if (!turf) base = mix(pc, base, same); else base = mix(base, base * vec3(1.02, 1.04, .94), .5);
                    vec3 gp = wp * .36 + terrainUV(wp,l), gx = dx * .36, gy = dy * .36; bool rocky = lk == 4. || lk == 5. || lk == 6. || lk == 10.; float deep = lk == 3. || lk == 2. ? .035 : turf ? .06 : l == 9. ? .03 : rocky ? .13 : .085, self = 0.;
                    if (dist < 20. * near2) self = sink(gp, w, l, N, deep * smoothstep(20. * near2, 12. * near2, dist), max(0., log2(max(length(gx), length(gy)) * float(textureSize(uGround, 0).x)))); vec4 t = gtriG(gp, w, l, gx, gy), t2 = gtriG(wp * .083 + .31 + terrainUV(wp*.27,l), w, l, dx * .083, dy * .083); if (rocky && !isBed(l) && dist < 14.) { vec4 t4 = gtriG(wp * 1.31 + .17, w, l, dx * 1.31, dy * 1.31); float d4 = smoothstep(14., 4., dist); t.rgb *= mix(vec3(1), t4.rgb * 2., .45 * d4); t.a += (t4.a - .5) * .22 * d4; } float m = smoothstep(5., 34., dist); vec3 k = mix(t.rgb, t2.rgb, m * .75) * 2.; float hh = mix(t.a, t2.a * 2.2, m * .75); k *= mix(1., mix(.74, 1.16, smoothstep(.1, .85, mix(t.a, t2.a, m * .75))), rocky ? 1. : .6) * (1. - .45 * self * step(.3, lt.x));
                    if (turf) { float shade = smoothstep(.93, .62, lt.x) * smoothstep(.40, .62, a.r * .6 + j.r * .4); if (shade > .01) { vec4 t3 = gtriG(wp * .41, w, 13., dx * .41, dy * .41); k = mix(k, t3.rgb * 2., smoothstep(.35, .6, shade + (t3.a - .5) * .5)); } }
                    float macro = mix(.90, 1.10, a.r) * mix(.96, 1.04, dab); col = mix(col, base * k * macro, cl); gloss = groundShine(l,t.a,t.rgb)*cl; inside = groundInside(l); if (isBed(l)) { vec4 sp = bedSpec(gp, w, l, gx, gy); gloss = sp.r * cl; f0 = sp.g; inside = sp.b; } h = mix(h, hh * (lk == 3. || lk == 2. ? .05 : l == 0. ? .07 : rocky ? .15 : .11) + rock * a.r * .24, cl); N = bump(dot(i.nor, i.nor) > 1e-8 ? normalize(i.nor) : vec3(0, 1, 0), h * ROUGH, .95); if (isBed(l)) N = normalize(N + bedSlope(gp, w, l, gx, gy) * .7 * cl * smoothstep(46., 20., dist));
                }
            }
            float ug = smoothstep(uWater.x + .4, uWater.x - 1.5, wp.y) * step(.2, lt.x); col = mix(col, col * vec3(.72, .84, .82), ug);
        } else { /* turned, forged and carved parts of furnishings: light ones are polished, dark ones rough, none of them quite even */
            vec4 f = tri(wp * 1.9, w, dx * 1.9, dy * 1.9), f2 = tri(wp * .62, w, dx * .62, dy * .62); float sat0 = max(col.r, max(col.g, col.b)) - min(col.r, min(col.g, col.b)); gloss = mix(.10, .30, smoothstep(.35, .7, f2.r)) * mix(.6, 1.15, f.r) * mix(1.5, .8, smoothstep(.0, .3, sat0)); col *= mix(.88, 1.1, b.r) * mix(.94, 1.05, f.b); mat = glow > .1 ? M_GLOW : M_BODY; lab = 0.; N = bump(N, (f.r * .010 + f2.r * .014) * near * ROUGH, .7); }
    } else if (i.flag == 1 || i.flag == 4) {
        vec2 uv = i.uv, gx = dFdx(uv), gy = dFdy(uv); mat = M_BLOCK; float bev = 0., self = 0., dt = gx.x * gy.y - gx.y * gy.x; uint lk = look[i.layer & 255]; row = labRow(i.layer); int land = int(lk >> 24) - 1; vec3 rx = dFdx(i.rel), ry = dFdy(i.rel), tu = vec3(0), tv = vec3(0), n0 = N, wq = wp;
        bool solid = abs(dt) > 1e-14 && (lk & 0x600u) == 0u && dist < 46.; if (solid) { tu = (rx * gy.y - ry * gx.y) / dt; tv = (ry * gx.x - rx * gy.x) / dt; solid = dot(tu, tu) > 1e-6 && dot(tv, tv) > 1e-6 && dot(tu, tu) < 1e4 && dot(tv, tv) < 1e4; }
        if (land >= 0) { /* natural ground runs on from block to block: no joints, no repeated squares, every material as soft or as rough as it is in nature */
            vec3 an = abs(N), w = an.y > .6 ? vec3(0, 1, 0) : an.x > an.z ? vec3(1, 0, 0) : vec3(0, 0, 1), dx = dFdx(i.rel), dy = dFdy(i.rel); float l = float(land), a = tri(wp * .043, w, dx * .043, dy * .043).r, lk2 = bedLike(l); bool rocky = lk2 == 4. || lk2 == 5. || lk2 == 6. || lk2 == 10., softy = lk2 == 2. || l == 3. || l == 0. || l == 9.;
            vec3 gp = wp * (rocky ? .40 : .34) + terrainUV(wp,l), gx3 = dx * (rocky ? .40 : .34), gy3 = dy * (rocky ? .40 : .34); float deep = lk2 == 2. || lk2 == 3. ? .035 : l == 0. ? .06 : l == 9. ? .02 : rocky ? .15 : .09, sf = 0.; if (dist < 20. * near2) sf = sink(gp, w, l, N, deep * smoothstep(20. * near2, 12. * near2, dist), max(0., log2(max(length(gx3), length(gy3)) * 512.)));
            vec4 g1 = gtriG(gp, w, l, gx3, gy3), g2 = gtriG(wp * .083 + .31 + terrainUV(wp*.27,l), w, l, dx * .083, dy * .083); if (rocky && !isBed(l) && dist < 14.) { vec4 g4 = gtriG(wp * 1.31 + .17, w, l, dx * 1.31, dy * 1.31); float d4 = smoothstep(14., 4., dist); g1.rgb *= mix(vec3(1), g4.rgb * 2., .45 * d4); g1.a += (g4.a - .5) * .22 * d4; }
            float m = smoothstep(5., 34., dist), hh = mix(g1.a, g2.a * 2.2, m * .75); vec3 k = mix(g1.rgb, g2.rgb, m * .75) * 2.; k *= mix(1., mix(.76, 1.14, smoothstep(.1, .85, mix(g1.a, g2.a, m * .75))), softy ? .45 : rocky ? 1. : .7) * (1. - (softy ? .30 : .45) * sf * step(.3, lt.x));
            uint e = uint(i.mat.x * 255. + .5); vec2 u = i.uv; vec4 d4 = vec4(u.x, 1. - u.x, 1. - u.y, u.y); float wob = (a - .5) * .10 + (g1.a - .5) * .07, wdt = (softy ? .16 : .10) + fwidth(u.x) * .5; vec4 kk = vec4((e & 1u) != 0u ? smoothstep(wdt, 0., d4.x + wob) : 0., (e & 2u) != 0u ? smoothstep(wdt, 0., d4.y + wob) : 0., (e & 4u) != 0u ? smoothstep(wdt, 0., d4.z + wob) : 0., (e & 8u) != 0u ? smoothstep(wdt, 0., d4.w + wob) : 0.); float rim = max(max(kk.x, kk.y), max(kk.z, kk.w));
            vec3 base = land == 0 ? col * vec3(1.02, 1.04, .94) : vec3(float(look[256 + (i.layer & 255)] >> 16 & 255u), float(look[256 + (i.layer & 255)] >> 8 & 255u), float(look[256 + (i.layer & 255)] & 255u)) / 255.; col = base * k * mix(.88, 1.12, a) * (1. + .10 * rim); gloss = groundShine(l,g1.a,g1.rgb); inside = groundInside(l); if (l == 9.) f0 = 5. / 255.; if (isBed(l)) { vec4 sp = bedSpec(gp, w, l, gx3, gy3); gloss = sp.r; f0 = sp.g; inside = sp.b; } int fr = int(lk >> 16 & 255u) - 1; if (fr >= 0 && w.y == 0.) { /* what grows or lies on top hangs over the edge */
                float s = w.x > 0. ? wp.z : wp.x, hd = 1. - fract(i.rel.y + uCamF.y), n1 = texture(uPaint, vec2(s * .23, .17)).r, edge; if (fr == 0) { float q = s * 7. + n1 * 2., q2 = s * 11.3 + 4.7; edge = max(.07 + .30 * hash12(vec2(floor(q), 3.)) * (1. - abs(fract(q) * 2. - 1.)), .10 + .19 * hash12(vec2(floor(q2), 9.)) * (1. - abs(fract(q2) * 2. - 1.))) + .10 * n1; } else edge = fr == 3 ? .12 + .30 * smoothstep(.25, .75, n1) : .10 + .22 * n1 + .16 * texture(uPaint, vec2(s, wp.y) * .9).b;
                float aa = max(fwidth(hd), .006), t = smoothstep(edge + aa, edge - aa, hd); vec4 f1 = gtriG(wp * .34, w, float(fr), dx * .34, dy * .34); vec3 fc = fr == 0 ? i.col.rgb : fr == 3 ? vec3(.925, .953, .988) : vec3(.384, .541, .282); col *= mix(1., .62, smoothstep(.09, 0., hd - edge) * (1. - t)); col = mix(col, fc * f1.rgb * 2. * mix(1.06, .86, sat(hd / max(edge, .01))), t); hh = mix(hh, f1.a + .8, t); gloss *= 1. - t; } float rough = lk2 == 2. || lk2 == 3. ? .05 : l == 0. ? .07 : rocky ? .15 : .11; N = bump(N, hh * rough, .95); if (isBed(l)) N = normalize(N + bedSlope(gp, w, l, gx3, gy3) * .7 * smoothstep(46., 20., dist));
            vec3 pu = dFdx(i.rel) * dFdy(u.y) - dFdy(i.rel) * dFdx(u.y), pv = dFdy(i.rel) * dFdx(u.x) - dFdx(i.rel) * dFdy(u.x); if (abs(dt) > 1e-12) { pu = normalize(pu * sign(dt)); pv = normalize(pv * sign(dt)); N = normalize(N + (pu * (kk.y - kk.x) + pv * (kk.z - kk.w)) * (softy ? .75 : .55)); } if (l == 9.) { mat = M_GLOSS; }
        } else {
        if (i.flag==1) uv = variation(wp, N, uv, i.layer);
        if (i.flag==4 && i.layer>=18 && i.layer<=23) {
            // The entire circumference owns one UV island. Continue the grain
            // across stacked rings, with a slow twist and no jump at the seam.
            float phase=dot(wp.xz,vec2(.83,.53))+.65*wp.y;
            uv += vec2(.036*sin(phase),-.37*wp.y+.093*sin(phase*.76));
        }
        vec2 origin = uv;
        float depth = i.layer==53 || i.layer==36 || i.layer==42 ? .012 :
                      i.layer>=31 && i.layer<=35 || i.layer==54 ? .043 : .025;
        if (solid && dist < 18. * near2) {
            self = relief(uv, gx, gy, tu, tv, N, ROUGH * depth * (1.-smoothstep(11.*near2,18.*near2,dist)));
            wq += tu * (uv.x - origin.x) + tv * (uv.y - origin.y);
        } vec4 t = labColour(row, uv, gx, gy), rel4 = labRelief(row, uv, gx, gy), sp4 = labSpec(row, uv, gx, gy);
        if ((lk & 0x200u) != 0u) { col = mix(t.rgb, t.rgb * col * 1.9, t.a); } else if ((lk & 0x400u) != 0u) col *= t.rgb * 1.9; else col = i.flag == 4 ? t.rgb : (i.col.r + i.col.g + i.col.b > 2.98 ? t.rgb : t.rgb * col * 1.25);
        col *= mix(.93, 1.07, texture(uPaint, (wp.xz + wp.y * .7) * .06).r); col *= 1. - .42 * self * step(.3, lt.x);
        // crevices lose light from all sides, and a little of the direct light that finds no way in
        occ = mix(1., rel4.z, .85); col *= mix(.72, 1., rel4.z); f0 = sp4.g; inside = sp4.b;
        if (solid) {
            vec2 slope = rel4.xy * ROUGH;
            float up = sqrt(max(.085,1.-dot(slope,slope)));
            vec3 perturbed = N*up + normalize(tu)*slope.x + normalize(tv)*slope.y;
            N = normalize(mix(N,perturbed,1.-smoothstep(20.,46.,dist)));
        }
        if (i.flag == 1) { uint e = uint(i.mat.x * 255. + .5); vec2 u = i.uv; vec4 d4 = vec4(u.x, 1. - u.x, 1. - u.y, u.y); float wdt = .055 + fwidth(u.x) * .5; vec4 k = vec4((e & 1u) != 0u ? smoothstep(wdt, 0., d4.x) : 0., (e & 2u) != 0u ? smoothstep(wdt, 0., d4.y) : 0., (e & 4u) != 0u ? smoothstep(wdt, 0., d4.z) : 0., (e & 8u) != 0u ? smoothstep(wdt, 0., d4.w) : 0.); bev = max(max(k.x, k.y), max(k.z, k.w)); col = mix(col, col * 1.22 + .035, bev * .75);
            vec3 pu = dFdx(i.rel) * dFdy(u.y) - dFdy(i.rel) * dFdx(u.y), pv = dFdy(i.rel) * dFdx(u.x) - dFdx(i.rel) * dFdy(u.x); if (abs(dt) > 1e-12) { pu = normalize(pu * sign(dt)); pv = normalize(pv * sign(dt));
                if ((lk & 0x100u) != 0u) { // long boards that run on across blocks: three metres each, joints staggered per row
                    u = i.uv + uv - origin; float bu = round(dot(wq, pu) - u.x), bv = round(dot(wq, pv) - u.y), row = bv * 4. + floor(u.y * 4.), pl = round(dot(wp, i.nor)), al = (bu + u.x) / 3. + hash12(vec2(row * .73, pl * 3.1)), bd = floor(al), fx = (al - bd) * 3., near = min(fx, 3. - fx), fy = fract(u.y * 4.), aa = fwidth(u.x) + .004;
                    col *= mix(.84, 1.13, hash12(vec2(row + pl * 7., bd * 5.3))); col = mix(col, col * .30, smoothstep(.012 + aa, .006, near) * .85); vec2 nl = vec2(near - .05, min(abs(fy - .28), abs(fy - .72)) * .25); col = mix(col, vec3(.20, .19, .20), smoothstep(.014 + aa, .008, length(nl)) * exp(-dist * .08));
                }
                N = normalize(N + (pu * (k.y - k.x) + pv * (k.z * 1. - k.w)) * .6); } }
        if (i.layer>=31 && i.layer<=35) {
            // Deposits differ on every stone, including adjacent blocks in a single course.
            vec2 wallPos = abs(n0.y)>.6 ? wp.xz : vec2(abs(n0.x)>.6 ? wp.z : wp.x,wp.y);
            float patina = sin(dot(wallPos,vec2(1.85,.91))) * sin(dot(wallPos,vec2(.81,-2.5)));
            float weather = textureLod(uPaint,wallPos*.161,2.).r-.5;
            col *= vec3(1.) + vec3(.19,.145,.085)*patina + vec3(.45,.36,.27)*weather;
        }
        gloss = sp4.r; if ((lk & 255u) != 0u) mat = M_GLOSS;
        if ((lk & 0x8000u) != 0u) glow = max(glow,sp4.a*.92);
        else if ((lk & 0x6800u) != 0u) glow *= sp4.a; else glow = max(glow, sp4.a * .92);
        if (glow > .005) mat = (lk & 0x800u) != 0u ? M_CRYSTAL : M_GLOW;
        }
    } else if (i.flag == 2) { mat = M_CRYSTAL; gloss = .7; lab = 0.; vec3 f = normalize(cross(dFdx(i.rel), dFdy(i.rel))); if (dot(f, i.rel) > 0.) f = -f; N = normalize(mix(N, f, .75)); col *= mix(.85, 1.15, texture(uPaint, wp.xy * .11 + wp.z * .07).r); }
    else if (i.flag == 5) {
        mat = M_GLOW; lab = 0.;
        // Shearing eddies pull rafts of cooling slag apart, exposing the hot melt.
        float t=uCam.w;
        vec2 p=wp.xz-vec2(.23,.095)*t;
        vec2 drift=texture(uPaint,p*.052+vec2(.009,-.014)*t).rg-.5;
        vec2 uv=p+drift*.72+.17*sin(p.yx*2.+t*.47);
        vec2 curl=texture(uPaint,uv*.24+vec2(.013,-.024)*t).gb-.5;
        uv+=.29*curl+.075*(texture(uPaint,uv*.78).rg-.5);
        vec2 cell=uv*vec2(.85,1.18);
        vec2 nearest=vec2(8.);
        for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
            vec2 k=vec2(x,y), id=floor(cell)+k;
            vec3 r=fract(id.xyx*vec3(.1031,.103,.0973));
            r+=dot(r,r.yzx+33.33);
            vec2 seed=fract((r.xx+r.yz)*r.zy);
            vec2 v=k+.5+.31*sin(seed*6.283+t*.51)-fract(cell);
            float d=dot(v,v);
            nearest=vec2(min(nearest.x,d),min(nearest.y,max(nearest.x,d)));
        }
        float seam=nearest.y-nearest.x;
        float grain=texture(uPaint,uv*.27).g+.29*curl.x+.16*(texture(uPaint,uv*.91).r-.5);
        float heat=1.-smoothstep(.012,.255,seam+grain*.21-.08);
        float core=1.-smoothstep(.009,.065,seam);
        float melt=smoothstep(.29,.73,grain+.58*drift.x+.1*sin(t*1.24+p.y));
        col=mix(vec3(.115,.014,.012),vec3(.79,.094,.008),melt);
        col=mix(col,vec3(1.,.39,.018),heat);
        col=mix(col,vec3(1.,.83,.26),core*(.58+.42*melt));
        glow=.36+.4*melt+.24*heat;
    }
    else { row = labRow(i.layer); vec2 gx = dFdx(i.uv), gy = dFdy(i.uv); vec4 t = labColour(row, i.uv, gx, gy), sp4 = labSpec(row, i.uv, gx, gy); f0 = sp4.g; inside = sp4.b; gloss = sp4.r; if (t.a < .4 || dist < 1.3 && fract(52.98 * fract(dot(gl_FragCoord.xy + float(uCamI.w & 15) * 5.59, vec2(.0671, .00584)))) > smoothstep(.55, 1.3, dist)) discard; col = t.rgb * (i.col.r + i.col.g + i.col.b > 2.98 ? vec3(1.) : col * 1.7); mat = M_FOLIAGE; uint lk = i.flag == 10 ? 0u : look[i.layer & 255]; if (i.flag == 10) { if (dist > 54. && ign(gl_FragCoord.xy) < (dist - 54.) / 20.) discard; occ = i.lt.a; if (i.mat.y < .5) { col *= vec3(.84, .80, .86); inside *= .35; } } if ((lk & 0x1000u) != 0u) mat = M_BLOCK; if ((lk & 0x2000u) != 0u) glow = smoothstep(.5, .9, t.b) * .55; if (!gl_FrontFacing && mat == M_BLOCK) N = -N; }
    if (uFogR.w > .5 && i.flag == 0 && i.lod > 0) { // land made of blocks, seen from afar
        float px = dist * length(uInv[1].xyz) * 2. * uRes.w, k = smoothstep(1.5, .45, px); if (k > 0.) { float id; vec3 G = dot(i.nor, i.nor) > 1e-8 ? normalize(i.nor) : vec3(0, 1, 0), f = blockFace(G, id); float turf = i.mat.x / (i.mat.x + i.mat.y + i.mat.z + i.mat.w + 1e-4); vec3 c = col * mix(.975, 1.025, id); if (f.y < .5) c = mix(c, c * .5 + vec3(.29, .205, .135) * .5, turf * .8); col = mix(col, c, k); N = normalize(mix(N, f, k * mix(.85, .45, bareRock))); } }
    if (uWind.w > .5 && i.flag == 0) { vec3 f = normalize(cross(dFdx(i.rel), dFdy(i.rel))); N = dot(f, i.rel) > 0. ? -f : f; }
    // rain: what soaks it up gets darker, what does not gets a film of water, and hollows fill; snow lies on top
    float wet = 0.; if (uFog.z < .5 && (uWet.x > .004 || wxGrid.z > .5) && glow < .05) {
        vec3 film = filmOn(wp, N0, smoothstep(.80, .97, lt.x)) * (1. - smoothstep(0., .05, glow));
        float open = smoothstep(-.35, .35, N0.y) * film.x, por = labPorous(inside), shine = wxOrigin.z; int q = int(f0 * 255. + .5); wet = open * (q >= 230 ? .6 : 1.);
        col *= mix(1., mix(.94, .52, sqrt(por)), wet); gloss = mix(gloss, max(gloss, mix(.80, .46, por)), wet * shine);
        if (N0.y > .93 && lab > .5 && mat != M_FOLIAGE && dist < 90. && i.lod == 0) { float n = texture(uPaint, wp.xz * .061).r * .65 + texture(uPaint, wp.xz * .19 + .4).r * .35, pool = smoothstep(.56, .68, n + film.y * .34 - .10 - .05 * por) * smoothstep(.03, .25, film.y) * open * smoothstep(90., 50., dist); col *= mix(1., .62, pool); gloss = mix(gloss, .96, pool * shine); N = normalize(mix(N, N0, pool * .96)); f0 = mix(f0, 5. / 255., step(.5, pool)); wet = max(wet, pool); }
        if (film.z > .01) { float grain = textureLod(uPaint, wp.xz * .27, 0.).r, frost = smoothstep(.45, .92, N0.y) * smoothstep(.01, .72, film.z * (.62 + grain));
            col = mix(col, vec3(.73, .82, .91) * (.86 + grain * .24), frost); gloss = mix(gloss, .16, frost); N = normalize(mix(N, N0, frost * .6)); wet *= 1. - frost; if (frost > .5) { f0 = 5. / 255.; inside = 170. / 255.; } }
    }
    // targeted block: soft glowing frame plus spreading cracks
    vec3 q = abs(i.rel - uSel.xyz); float m = max(q.x, max(q.y, q.z)); if (uSel.w >= 0. && m < .515 && i.lod == 0) { float mid = q.x + q.y + q.z - m - min(q.x, min(q.y, q.z)); vec3 an = abs(N); float e = an.y > max(an.x, an.z) ? max(q.x, q.z) : an.x > an.z ? max(q.y, q.z) : max(q.x, q.y); float line = i.flag == 0 ? smoothstep(.43, .48, e) : smoothstep(.44, .49, mid); col = mix(col, vec3(1., .97, .82), line * .55); glow = max(glow, line * .18); if (uSel.w > 0.) { float c = tri(wp * .45, w, dFdx(i.rel) * .45, dFdy(i.rel) * .45).g; float k = smoothstep(.02 + uSel.w * .13, .01, c); col = mix(col, col * .18, k * smoothstep(0., .15, uSel.w)); glow = max(glow, k * uSel.w * .25); } }
    if (!(dot(N, N) > .5 && dot(N, N) < 2.)) N = vec3(0, 1, 0); if (!(luma(col) >= 0.)) col = i.col.rgb; o0 = vec4(sqrt(sat(col)), float(mat) / 255.); o1 = vec4(octE(N), glow, i.lt.a * occ); o2 = vec4(lt.xyz, gloss); o3 = vec4(f0, inside, wet, lab);
}
