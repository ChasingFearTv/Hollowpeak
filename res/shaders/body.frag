#include "common.glsl"
#include "tex.glsl"
layout(binding = 10) uniform sampler2DArray uGear; layout(binding = 18) uniform sampler2DArray uGearM; // things made from pictures (engine.anim.Relief): colour and glow; slope across and along, share that takes another colour, shine
in B { vec3 rel; vec3 nor; vec3 rn; vec3 col; vec3 rest; vec2 uv; vec4 lt; vec4 fx; flat int mat; flat int layer; flat uint face; flat float glow; flat uint marks; flat vec3 ink; vec3 fq, fx1, fy1; flat uvec4 mood, look; vec2 lid; flat uint art; flat vec3 cloth; } i;
#ifdef PORTRAIT
layout(location = 0) out vec4 o0;
#elif !defined SHADOW
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1; layout(location = 2) out vec4 o2; layout(location = 3) out vec4 o3;
#endif
int lay; vec3 PX, PY; /* how the place changes from pixel to pixel; must be taken before anything is discarded */
vec3 bump(vec3 N, float h, float k) { vec3 px = PX, py = PY; float hx = dFdx(h), hy = dFdy(h); vec3 r1 = cross(py, N), r2 = cross(N, px); float det = dot(px, r1); vec3 g = sign(det) * (hx * r1 + hy * r2); return normalize(abs(det) * N - k * g); }
#ifndef SHADOW
#include "surfaces.glsl"
#endif
vec4 noi(vec3 p) { vec3 w = pow(abs(normalize(i.rn)), vec3(4.)); w /= w.x + w.y + w.z; return texture(uPaint, p.zy) * w.x + texture(uPaint, p.xz) * w.y + texture(uPaint, p.xy) * w.z; }
float edge(float d) { float w = max(fwidth(d), 1e-5); return 1. - smoothstep(-w * .7, w * .7, d); } // inside where d < 0
#define FACE_PAINT
#include "face.glsl"
#include "visage.glsl"
float seg(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, d = b - a; float t = sat(dot(q, d) / dot(d, d)); return length(q - d * t) - r * (1. - .75 * abs(t * 2. - 1.)); }
float web(vec2 q, float big) { float r = length(q), k = abs(fract(atan(q.x, q.y) * 1.2732) - .5); return max(min((.5 - k) * .785 * r - .035 * big, (abs(fract(r / big * 3.4 * (1. + .22 * (.5 - k)) + .15) - .5) - .10) * big * .29), r - big); }
// Tattoos in the rest pose of the hero: the low four bits choose the face pattern, the next four the body pattern.
float inked(vec3 s) {
    uint fa = i.marks & 15u, bo = i.marks >> 4 & 15u; float t = 0., ax = abs(s.x);
    if (fa > 0u && s.z > .02 && s.y > 1.44) { vec2 q = (s.xy - vec2(0., 1.578)) / .0925; q.x *= .80; q.y += -.235 * smoothstep(-.35, .27, q.y) + .07 * smoothstep(-.25, -.50, q.y); vec2 m = vec2(abs(q.x), q.y); float d = 9.;
        if (fa == 1u) for (int k = 0; k < 3; k++) d = min(d, seg(m, vec2(.42, -.34 - float(k) * .13), vec2(.86, -.18 - float(k) * .13), .042)); if (fa == 2u) d = min(seg(q, vec2(.46, .66), vec2(.40, -.62), .060), seg(q, vec2(.30, -.50), vec2(.54, -.44), .035));
        if (fa == 3u) { d = abs(m.x * 1.5 + abs(q.y - .66)) - .15; d = max(d, -(m.x * 1.5 + abs(q.y - .66) - .07)); for (int k = 1; k < 4; k++) d = min(d, length(m - vec2(.10 + float(k) * .13, .68 - float(k * k) * .018)) - .036); } if (fa == 4u) d = max(length(m - vec2(.50, -.05)) - .40, -(length(m - vec2(.50, .06)) - .40)); if (fa == 4u) d = max(d, m.y + .22);
        if (fa == 5u) { d = min(seg(m, vec2(.0, -.72), vec2(.0, -1.05), .05), seg(m, vec2(.13, -.72), vec2(.11, -1.0), .04)); d = min(d, seg(m, vec2(.0, -.06), vec2(.17, -.10), .035)); } if (fa == 6u) d = max(abs(q.y - .02 - .05 * sin(q.x * 9.)) - .23, -1.); if (fa == 7u) { d = min(seg(m, vec2(.37, -.16), vec2(.36, -.60), .050), length((m - vec2(.36, -.70)) * vec2(1.2, .9)) - .045); d = min(d, seg(m, vec2(.50, -.15), vec2(.49, -.36), .032)); }
        if (fa == 8u) { d = min(seg(q, vec2(0., .86), vec2(0., .50), .040), seg(q, vec2(-.10, .74), vec2(.10, .74), .036)); d = min(d, min(seg(q, vec2(.56, -.18), vec2(.56, -.46), .034), seg(q, vec2(.48, -.27), vec2(.64, -.27), .030))); }
        if (fa == 9u) { float y = q.y * 5.5, k = floor(y), l = m.x - .74 - .035 * sin(q.y * 9.); d = min(abs(l) - .016, seg(vec2(l * (mod(k, 2.) * 2. - 1.), (fract(y) - .5) / 5.5), vec2(0.), vec2(.085, .055), .026)); d = max(d, abs(q.y + .02) - .60); }
        if (fa == 10u) d = web(q - vec2(.84, .52), .62);
        t = max(t, edge(d) * (fa == 6u ? .8 : .95)); }
    if (bo > 0u && s.y < 1.44) { float al = ((ax - .165) * .5 - (s.y - 1.385) * .866) / .525, ac = (ax - .165) * .866 + (s.y - 1.385) * .5, an = atan(s.z, ac); bool arm = ax > .175 && s.y > .84; float d = 9.;
        if (bo == 1u && arm) { d = min(abs(al - .30) - .022, abs(al - .37) - .009); d = min(d, abs(al - .80 - .02 * abs(fract(an * 1.273) * 2. - 1.)) - .012); d = min(d, abs(al - .23 + .02 * abs(fract(an * 1.273) * 2. - 1.)) - .008); }
        if (bo == 2u && arm) { vec2 q = vec2(al - .19, an * .085) / .047; float r = length(q), a = atan(q.x, q.y); d = min(abs(r - .62) - .09, r - .30); float ray = abs(fract(a * 1.9099) - .5); d = min(d, max(max(.86 - r, r - 1.42 + ray * .9), ray - .20 + (r - .86) * .22)); d *= .05; }
        if (bo == 3u) { vec2 q = arm ? vec2(al - .20, an * .11) : vec2(ax - .070, s.y - 1.30) * 2.2; float r = length(q), a = atan(q.x, q.y); d = max(abs(fract(r * 19. - a * .15915) - .5) - .23, r * 19. - 3.4) * .02; if (!arm && s.z > 0.) d = 9.; }
        if (bo == 4u) { vec4 n = texture(uPaint, arm ? vec2(al * .9, an * .10) : vec2(ax * 2.1, s.y * 1.6 + s.z)); d = (abs(n.r - .5) - .022) * .1; d = min(d, (abs(n.b - .52) - .012) * .1); }
        if (bo == 5u && arm) { float cell = al * 15., k = floor(cell); vec2 q = vec2(fract(cell) - .5, an * 1.1); float h = hash12(vec2(k, 3.)); d = min(max(abs(q.y) - .34, abs(q.x) - .07), max(abs(q.x + (h - .5) * .5) - .32, abs(q.y - (h - .5) * .5) - .07)); d = min(d, max(abs(q.x - .22 * (h - .3)) - .06, abs(q.y - .2) - .2)); if (al < .12 || al > .95) d = 9.; d *= .06; }
        if (bo == 6u) { float w = texture(uPaint, vec2(s.y * .8, ax * 1.4)).r; float st = arm ? al * 11. + abs(an) * .55 : s.y * 17. + ax * 4.; d = (abs(fract(st + w * .8) - .5) - .24 + .30 * (arm ? smoothstep(1.2, 2.6, abs(an)) : smoothstep(.04, .11, .13 - ax))) * .05; }
        if (bo == 7u && arm) { float w = al * 4. + an * .1592; d = max(min((abs(fract(w) - .5) - .035) * .13, max(abs(abs(fract(w) - .5) - .09) - .07 + .10 * abs(fract(an * 1.7507 + al * 9.) - .5) * 2., -1.) * .13), max(.04 - al, al - .93) * .5); }
        if (bo == 8u) d = arm ? min(web(vec2(al - .06, an * .085), .15), web(vec2(al - .52, (abs(an) - 1.57) * .070), .085)) : s.z < 0. ? web(vec2(s.x, s.y - 1.40), .115) : 9.;
        if (bo == 9u) { vec2 q; float k = 1.; if (arm) { float c = al * 7.; k = floor(c) - 3.; q = vec2(an * .30, fract(c) - .5) * vec2(2., 1.); if (al < .10 || al > .96) q = vec2(9.); } else { k = 0.; q = (s.z < 0. ? vec2(s.x, s.y - 1.34) : vec2(9.)) * 7.; } float r = length(q) - .30; d = (k == 0. ? min(r, abs(length(q) - .40) - .025) : max(r, -(length(q - vec2(sign(k) * (.10 + .07 * abs(k)), 0.)) - .28))) * .07; }
        if (bo == 10u) { if (arm) { float e = abs(al - .52), l = min(abs(an), 9.); d = max(l * .040 - .006 - .006 * smoothstep(.14, .02, e) - .005 * smoothstep(.34, .46, e), max(.10 - al, al - .95) * .5); d = max(d, .012 - e * .5); } else { float y = (s.y - 1.10 + ax * .35) * 21.; d = max(max((abs(fract(y) - .5) - .20 + ax * .9) / 21., .012 - ax), max(ax - .115, max(1.09 - s.y, s.y - 1.36))); d = min(d, max(ax - .007, max(1.12 - s.y, s.y - 1.38))); } }
        t = max(t, edge(d) * .9); }
    return t;
}
#include "avatar.glsl"
void main() { // material: 0 skin, 1 glossy, 2 glowing, 3 face, 4 fur, 5 textured, 6 cut-out sprite, 7 jelly, 8 stump, 9 cloth, 10 leather, 11 metal, 12 hair, 13 wood, 14 stone, 15 bone, 16 knit, 17 feather, 18 strands of hair, 19 scalp under short hair, 25 skin of the new body, 26 its eyes (avatar.glsl)
    PX = dFdx(i.rel); PY = dFdy(i.rel); lay = i.mat >= 20 ? 0 : i.layer;
    vec4 hs = vec4(0); vec3 HA = vec3(0), HT = vec3(0); if (i.mat == 18) { /* a ribbon of hair: a tuft of single hairs, each with its own place, colour and length. hs: across one hair, its own number, how clearly single hairs can be seen */
        vec2 ux = dFdx(i.uv), uy = dFdy(i.uv); float dt = ux.x * uy.y - ux.y * uy.x; HA = (PX * uy.y - PY * ux.y) * sign(dt); HT = (PY * ux.x - PX * uy.x) * sign(dt); HA = dot(HA, HA) > 0. ? normalize(HA) : vec3(0); HT = dot(HT, HT) > 0. ? normalize(HT) : vec3(0, -1, 0);
        float sd = floor(i.glow * 255. + .5), x = i.uv.x * 6. + .55 * sin(i.uv.y * 5. + sd * 1.7) * i.uv.y, k = floor(x), h = hash12(vec2(k + 3., sd)), h2 = hash12(vec2(sd, k + 9.)), end = .60 + .40 * h, wd = 1.06 - smoothstep(end - .42, end, i.uv.y) - .30 * h2 * smoothstep(.0, .3, i.uv.y) - 1.1 * smoothstep(.05 + .13 * h2, .01 + .10 * h2, i.uv.y), d = abs(fract(x) - .5) * 2., fw = fwidth(x), near = sat(1.35 - fw * 1.1);
        float a = mix(wd, sat((wd - d) / max(fw * 1.6, .05) + .5), near);
#if defined PORTRAIT || defined ICON
        if (a < .5) discard;
#else
        if (a < ign(gl_FragCoord.xy) * .98 + .01) discard;
#endif
        hs = vec4(fract(x) - .5, h, h2, near); }
    if (i.mat == 23) { /* lashes */ float a = lashAt(lookOf(i.look), i.uv, i.layer > 0);
#if defined PORTRAIT || defined ICON
        if (a < .5) discard;
#else
        if (a < ign(gl_FragCoord.xy) * .98 + .01) discard;
#endif
    }
    if (i.mat == 19 && i.glow < .02) discard;
    vec4 t = vec4(1); if (lay > 0) { t = texture(uTex, vec3(i.uv, lay)); if (i.mat == 6 && t.a < .4) discard; } bool ghost = i.fx.z >= 2.; if (i.fx.y < 0. ? ign(gl_FragCoord.xy) < -i.fx.y : ghost ? ign(gl_FragCoord.xy) < (i.fx.z < 7.5 ? i.fx.y : 1. - (1. - i.fx.y) * smoothstep(-.10, .62, i.rest.y)) : i.fx.y > 0. && hash13(floor(i.rest * 38.)) < i.fx.y) discard;
#ifdef SHADOW
    if (ghost) discard; /* the dead cast no shadow */
#endif
#ifndef SHADOW
    vec3 c = i.col, N = normalize(i.nor); if (!gl_FrontFacing && i.mat == 6) N = -N; float glow = i.glow, gloss = 0.; int mat = i.mat == 0 || i.mat == 3 || i.mat == 21 ? M_SKIN : M_BODY; float eyeLit = 1.;
    if (lay > 0) { c = lay == 12 ? mix(t.rgb, t.rgb * c * 1.9, t.a) : lay == 11 ? t.rgb * c * 1.9 : i.col.r + i.col.g + i.col.b > 2.98 ? t.rgb : t.rgb * c * 1.25; mat = M_BLOCK; gloss = .16 * t.a * mix(.5, 1.2, luma(t.rgb)); if (i.mat == 6) { mat = M_FOLIAGE; gloss = 0.; } } else c *= mix(.93, 1.06, texture(uPaint, i.rest.xy * .9 + i.rest.z * .7).r);
    if ((i.marks & 255u) != 0u && (i.mat == 0 || i.mat == 3 || i.mat == 21) && lay == 0) c = mix(c, i.ink * mix(.75, 1.1, luma(c)), inked(i.rest));
    if (i.mat >= 21 && i.mat <= 24) { /* a living head */
        Face F = faceOf(i.mood); Look K = lookOf(i.look); vec3 p = i.fq; float wet = 0., shine = 0.;
        if (i.mat == 21 && i.face > 0u) { paintSkin(F, K, p, normalize(i.rn), i.uv.x, i.uv.y, uCam.w, c, wet); float px = length(fwidth(p.xy)), e = max(.0035, px * .6), h = crease(F, K, p.xy); vec2 g = vec2(crease(F, K, p.xy + vec2(e, 0)) - h, crease(F, K, p.xy + vec2(0, e)) - h) / e; g = clamp(g, -1.2, 1.2) * smoothstep(.2, .5, p.z); N = normalize(N - (normalize(i.fx1) * g.x + normalize(i.fy1) * g.y) * smoothstep(.09, .02, px) * .85); }
        if (i.mat == 22) { paintEye(F, K, i.uv, i.rest.x > 0. ? 1. : -1., c, wet, shine); mat = M_BODY; eyeLit = 0.; }
        if (i.mat == 23) { c = mix(K.brow * .28, vec3(.06, .035, .04), .6); if (!gl_FrontFacing) N = -N; }
        if (i.mat == 24) { float in_ = smoothstep(.02, .30, F.open); c = i.col * mix(.10, 1., in_); if (i.col.r > .85) c *= 1. - .16 * smoothstep(.40, .5, abs(fract(p.x * 9.5) - .5)); wet = .12 * in_; c *= mix(.22, 1., smoothstep(.02, .17, VM - abs(p.x))); }
        gloss = max(gloss, wet); glow = shine; }
    if (i.mat == HIDE) { mat = M_SKIN; /* alpha of the painting: 0 skin, up to .14 the shadow along painted clothes, from .25 on how bright the cloth is */
        vec4 a = texture(uGear, vec3(i.uv, i.layer)), m = texture(uGearM, vec3(i.uv, i.layer)); uint style = i.marks >> 21 & 3u; if (i.face > 0u) { /* around the eyes nothing is painted: folds and lids move there and are drawn by paintSkin */ float o = smoothstep(1., .70, length(vec2(abs(i.fq.x) - VX, i.fq.y - VE - .03) / vec2(.40, .30))) * step(.1, i.fq.z); a.rgb = mix(a.rgb, textureLod(uGear, vec3(i.uv, i.layer), 6.).rgb, o); m.rg = mix(m.rg, vec2(128. / 255.), o); } float cloth = smoothstep(.17, .23, a.a), dark = clamp(a.a / .14, 0., 1.) * (1. - cloth), plain = cloth; if (style == 2u) { /* the whole shadow goes, its faint end too */ dark = max(cloth, smoothstep(0., .02, a.a)); plain = dark; a.rgb = mix(a.rgb, vec3(.933, .780, .639), dark); cloth = 0.; }
        c = a.rgb * i.col * 1.07; /* pale skin keeps its hue where it is brightest */ c *= min(1., .985 / max(c.r, max(c.g, c.b))); gloss = m.a; float wet = 0.; vec2 ux = dFdx(i.uv), uy = dFdy(i.uv), s2 = (m.rg * 255. - 128.) / 120. * (style == 2u ? 1. - plain : 1.); float dt = ux.x * uy.y - ux.y * uy.x; vec3 TU = (PX * uy.y - PY * ux.y) * sign(dt), TV = (PY * ux.x - PX * uy.x) * sign(dt);
        if (i.face > 0u) { Face F = faceOf(i.mood); Look K = lookOf(i.look); vec3 p = i.fq; paintSkin(F, K, p, normalize(i.rn), i.lid.x, i.lid.y, uCam.w, c, wet); float px = length(fwidth(p.xy)), e = max(.0035, px * .6), h = crease(F, K, p.xy); vec2 g = vec2(crease(F, K, p.xy + vec2(e, 0)) - h, crease(F, K, p.xy + vec2(0, e)) - h) / e; g = clamp(g, -1.2, 1.2) * smoothstep(.2, .5, p.z); N = normalize(N - (normalize(i.fx1) * g.x + normalize(i.fy1) * g.y) * smoothstep(.09, .02, px) * .85); }
        if (dot(TU, TU) > 0. && dot(TV, TV) > 0.) N = normalize(N - (normalize(TU) * s2.x + normalize(TV) * s2.y) * .75);
        if ((i.marks & 255u) != 0u) c = mix(c, i.ink * mix(.75, 1.1, luma(c)), inked(i.rest)); c = i.face > 0u ? tattoosHead(c, i.rest, i.fq) : tattoos(c, i.rest);
        if (cloth > 0.) { float l = (a.a - .251) / .749 * .8; c = mix(c, style == 0u ? vec3(l) * vec3(1., 1.005, .975) : i.cloth * l / .62, cloth); if (cloth > .5) mat = M_BODY; } gloss = max(gloss, wet); glow = 0.; }
    if (i.mat == EYES) { mat = M_BODY; float wet, shine; gazeAt(faceOf(i.mood), lookOf(i.look), i.uv - .5, i.fq, c, wet, shine); gloss = wet; glow = shine; eyeLit = 0.; }
    float nr = smoothstep(9., 2., length(i.rel)); vec3 s = i.rest; vec4 lo = noi(s * .9);
    if (i.mat == 9) { float yr = s.y * 1500., xr = (s.x + s.z) * 1500., wv = mix(sin(yr) * sin(xr) * .5 + .5, .5, sat(fwidth(yr) * .5)), fo = noi(vec3(s.x * 1.6, s.y * .35, s.z * 1.6)).r; c *= mix(1., .88 + .22 * wv, nr) * mix(.84, 1.13, smoothstep(.3, .7, fo)); gloss = .07 * mix(.3, 1.3, wv) * mix(.6, 1.2, fo); N = bump(N, fo * .010 + wv * .0006 * nr, .8); }
    if (i.mat == 10) { vec4 g = noi(s * 2.2); float cr = smoothstep(.0, .22, noi(s * 14.).g); c *= mix(1., mix(.86, 1.04, cr), nr) * mix(.80, 1.16, g.r) * mix(.9, 1.06, noi(s * 6.).b); /* worn smooth on the raised grain, dull in the creases */ gloss = mix(.05, mix(.10, .27, g.r), cr); N = bump(N, g.r * .010 + cr * .0016 * nr, .8); }
    if (i.mat == 11) { float st = noi(vec3(s.x * 9., s.y * 9., s.z * .7)).b; c *= mix(.86, 1.12, st) * mix(.9, 1.08, lo.r); { /* fine scratches, small dents and dull patches */ float sc = smoothstep(.05, .0, abs(fract(s.x * 9. + s.y * 23. + st * 1.6) - .5) * (.6 + lo.b)) * smoothstep(.45, .7, noi(s * 3.1).r), wo = noi(s * 1.7 + .3).b, de = noi(s * 6.5).r; gloss = mix(.52, .86, smoothstep(.25, .75, wo)) * mix(.88, 1.04, st) - sc * .22 * nr; c *= 1. + sc * .22 * nr; N = bump(N, (de * .0022 - sc * .0012) * nr + st * .0005 * nr, .7); } vec3 v = normalize(-i.rel); c = mix(c, c * 1.35 + .06, pow(1. - sat(dot(N, v)), 3.)); }
    if (i.mat == 12) { /* carved strands that fall from the crown, with a soft ring of light around the head */ float an = atan(s.x, s.z + .02), al = s.y * .22 + s.z * .3, st = texture(uPaint, vec2(an * .9, al)).b, wv = st * 1.6 + sin(s.y * 26. + an * 3.) * .22, cu = abs(fract(an * 7.2 + wv) - .5) * 2., fi = abs(fract(an * 27. + wv * 3.) - .5) * 2., fw = sat(1. - fwidth(an * 7.2) * 2.), ff = sat(1. - fwidth(an * 27.) * 2.) * nr; c *= mix(.80, 1.14, smoothstep(.28, .74, st)) * mix(1., mix(.74, 1.06, smoothstep(.0, .5, cu)), fw) * mix(1., mix(.90, 1.05, fi), ff); N = bump(N, smoothstep(.0, .6, cu) * .0010 * fw + fi * .0002 * ff, .55);
        float ring = exp(-pow((N.y - .48 + (cu - .5) * .14 + (st - .5) * .5) / .20, 2.)); c = mix(c, c * 1.32 + .03, ring * .42); }
    if (i.mat == 19) { /* the scalp shimmering through: skin at the hairline, closer and closer hair further in, one smooth shade */ float sp = texture(uPaint, vec2(s.x * 3.1 + s.z * 1.7, s.y * 2.3 + s.z)).a, g = smoothstep(.0, .55, i.glow); glow = 0.; mat = M_SKIN; vec3 sk = i.ink.r + i.ink.g + i.ink.b > .01 ? i.ink * mix(.93, 1.06, texture(uPaint, s.xy * .9 + s.z * .7).r) : c * .8; if ((i.marks >> 27 & 1u) != 0u) { /* below full hair: more strands in the shade instead of bare skin */ float an = atan(s.x, s.z + .02), st = texture(uPaint, vec2(an * .9, s.y * .22 + s.z * .3)).b, cu = abs(fract(an * 7.2 + st * 1.6 + sin(s.y * 26. + an * 3.) * .22) - .5) * 2.; c *= .80 * mix(.80, 1.14, smoothstep(.28, .74, st)) * mix(1., mix(.78, 1.06, smoothstep(.0, .5, cu)), sat(1. - fwidth(an * 7.2) * 2.)); float on = smoothstep(.05, .35, i.glow) * mix(.9, 1., sp); c = mix(sk, c, on); if (on > .5) mat = M_BODY; }
        else c = mix(sk, mix(sk, c * .62, .80), g * mix(.80, 1., sp)); }
    if (i.mat == 18 || i.mat == 12) { /* hair seen from its inner side, for example behind the neck: turn its light towards the eye */ vec3 V0 = normalize(-i.rel);
#ifdef PORTRAIT
        V0 = vec3(0, 0, 1);
#endif
        float nv = dot(N, V0); if (nv < .15) { N = normalize(N + V0 * (.15 - nv) * 1.7); c *= mix(1., .62, smoothstep(.15, -.5, nv)); } }
    if (i.mat == 18) { /* light on hair: a narrow bright band and a wider coloured one that lie across the strands and slide along them as one moves */
        glow = 0.; vec3 V1 = normalize(-i.rel), L = uSun.xyz;
#ifdef PORTRAIT
        V1 = vec3(0, 0, 1); L = normalize(vec3(-.45, .75, .5));
#endif
        c *= mix(.80, 1.16, hs.y) * mix(1., 1. - .55 * hs.x * hs.x * 4. * .6, hs.w) * mix(.90, 1.04, smoothstep(.0, .42, i.uv.y)); N = normalize(N + HA * hs.x * .9 * hs.w);
        float sh = (hs.y - .5) * .30 + (hs.z - .5) * .12, t1 = dot(normalize(HT + N * (sh - .10)), normalize(L + V1)), t2 = dot(normalize(HT + N * (sh + .16)), normalize(L + V1)), on = smoothstep(-.15, .35, dot(N, L)), s1 = pow(max(0., 1. - t1 * t1), 60.) * on, s2 = pow(max(0., 1. - t2 * t2), 14.) * on; c = c * (1. + .55 * s2) + (c * .5 + .5) * s1 * mix(.10, .34, hs.z); }
    if (i.mat == 13) { float st = noi(vec3(s.x * 3., s.y * 3., s.z * .25)).b; float gr = noi(vec3(s.x * 13., s.y * 13., s.z * .9)).b; c *= mix(.72, 1.18, st) * mix(1., mix(.86, 1.06, gr), nr); gloss = mix(.06, .24, st) * mix(.7, 1.1, gr); N = bump(N, st * .002 + gr * .0009 * nr, .7); }
    if (i.mat == 14) { vec4 g = noi(s * .55), h = noi(s * 1.9); float cr = smoothstep(.0, .06, g.g); c *= mix(.62, 1.04, cr) * mix(.86, 1.12, smoothstep(.4, .62, h.r)); gloss = mix(.02, .14, cr * h.r); N = bump(N, cr * .02 + h.r * .03, .8); if (N.y > .35) c = mix(c, vec3(.34, .46, .24), smoothstep(.52, .62, lo.r) * smoothstep(.35, .7, N.y) * .8); }
    if (i.mat == 15) { vec4 g = noi(vec3(s.x * 2.6, s.y * .8, s.z * 2.6)); c *= mix(.80, 1.08, g.r) * mix(.88, 1., smoothstep(.0, .05, noi(s * 1.8).g)); /* old bone: polished where it bulges, porous in the pits */ float po = noi(s * 9.).b; gloss = mix(.10, .32, g.r) * mix(.6, 1.1, po); N = bump(N, g.r * .0035 + po * .0010 * nr, .7); }
    if (i.mat == 16) { float v = abs(fract(s.y * 44. + abs(fract((s.x + s.z) * 34.) - .5)) - .5) * 2.; c *= mix(1., .78 + .3 * v, nr) * mix(.9, 1.08, lo.r); gloss = .05 * v; N = bump(N, v * .0024 * nr, .8); }
    if (i.mat == 17) { float v = fract(s.y * 11. + texture(uPaint, vec2(s.x * 3., s.z * 3.)).r); c *= mix(.80, 1.10, v); gloss = mix(.05, .20, v); N = bump(N, v * .0012 * nr, .6); }
    if (i.mat == 20 || i.mat >= 32) { /* painted: the picture, its relief, and another colour where the thing is of another material; col is white for the picture's own */
        vec4 a, m;
        if (i.mat >= 32) {
            int tile = 8 << (i.mat >> 5);
            vec2 dx = dFdx(i.uv), dy = dFdy(i.uv);
            a = propPaint(uGear,tile,dx,dy);
            m = propPaint(uGearM,tile,dx,dy);
        } else {
            a = texture(uGear, vec3(i.uv, i.layer));
            m = texture(uGearM, vec3(i.uv, i.layer));
        }
        bool back = i.glow > .5; c = a.rgb; float L = luma(c); if (i.ink.r < 0.) c *= i.col * 1.12; else if (i.col.r + i.col.g + i.col.b < 2.98) c = mix(c, i.col * L * 2. + L * L * L * .22, m.b);
        glow = back ? 0. : a.a; gloss = m.a; vec2 ux = dFdx(i.uv), uy = dFdy(i.uv), s2 = (m.rg * 255. - 128.) / 120.; float dt = ux.x * uy.y - ux.y * uy.x; vec3 TU = (PX * uy.y - PY * ux.y) * sign(dt), TV = (PY * ux.x - PX * uy.x) * sign(dt); if (dot(TU, TU) > 0. && dot(TV, TV) > 0.) N = normalize(N - (normalize(TU) * s2.x + normalize(TV) * s2.y) * .75);
        if (i.mat >= 32) finishProp(c,N,gloss,m.b,glow);
        if (back) c = mix(vec3(L), vec3(.42, .30, .20) * (.6 + L), .75) * .62; vec3 v = normalize(-i.rel);
#ifdef PORTRAIT
        v = vec3(0, 0, 1);
#endif
        c *= 1. + gloss * .35 * pow(1. - sat(dot(N, v)), 3.); }
    if (i.mat == 1) { vec4 u = noi(s * 2.4), y = noi(s * 11.); gloss = mix(.36, .62, smoothstep(.3, .7, u.r)) * mix(.92, 1.05, y.r); N = bump(N, u.r * .0005, .5); } if (i.mat == 2) { mat = M_GLOW; glow = max(glow, .6); } if (i.mat == 4) { vec4 h = noi(vec3(s.x * 11., s.y * 6.5, s.z * 4.6)), g = noi(s * 1.4); c *= mix(.92, 1.06, smoothstep(.25, .75, h.b)) * mix(.88, 1.10, g.r); gloss = .06 * h.b; N = bump(N, h.b * .0032, .6); }
    if (i.mat == 7) { gloss = .55; float f = pow(1. - sat(dot(N, normalize(-i.rel))), 2.); c = mix(c, c * 1.4 + .1, f); glow = .10 + .14 * f; }
    if (i.mat == 8) { float r = length(i.uv - .5) * 2.; c = r < .30 ? vec3(.93, .90, .80) : r < .40 ? vec3(.80, .60, .52) : mix(c, c * .62, smoothstep(.6, 1., r)); }
    float ember = glow; if (i.fx.y > 0.) glow = max(glow, smoothstep(.12, 0., hash13(floor(i.rest * 38.)) - i.fx.y) * .8); c = mix(c, vec3(1., .82, .78), i.fx.x * .75); glow = max(glow, i.fx.x * .35) + (ghost ? 0. : i.fx.z);
    if (ghost) { /* guardian spirits: light in their own colour, brightest along the edges, with slow veins */
        const vec3 GH[12] = vec3[12](vec3(1., .46, .16), vec3(.70, .48, 1.), vec3(.32, 1., .48), vec3(1., .38, .12), vec3(1., .36, .56), vec3(.28, .62, 1.),
            vec3(.24,.59,1.), vec3(.62,.26,1.), vec3(.30,1.,.60), vec3(1.,.65,.12), vec3(.12,.87,.81), vec3(1.,.06,.26));
        vec3 gc = GH[clamp(int(i.fx.z + .5) - 2, 0, 11)]; float rim = pow(sat(1. - abs(dot(N, normalize(-i.rel)))), 1.7), vein = noi(s * 1.3 + vec3(0., -uCam.w * .05, 0.)).r;
        if (i.fx.z > 7.5) { /* the Veil guardians keep the colours of their models; only a thin edge and the eyes shine */ c = i.col * mix(.82, 1.14, vein); c = mix(c, gc, rim * .50); mat = M_BODY; glow = max(.07 + .05 * vein + .26 * rim, ember); gloss = 0.; }
        else { c = gc * (.16 + .55 * luma(c)) * mix(.7, 1.3, vein) + mix(gc, vec3(1.), .45) * rim * .75; mat = M_GLOW; glow = .22 + .75 * rim + .25 * vein; gloss = 0.; } }
    uint au = i.marks >> 8 & 7u; vec3 V = normalize(-i.rel);
#ifdef PORTRAIT
    V = vec3(0, 0, 1);
#endif
    if (au > 0u) { /* precious things: light along the edges, running shimmer on the best */ vec3 ac = vec3(i.marks >> 25 & 127u, i.marks >> 18 & 127u, i.marks >> 11 & 127u) / 127.; float p = float(au) * .25, f = pow(1. - abs(dot(N, V)), mix(3.2, 1.7, p)), pu = .82 + .18 * sin(uCam.w * 2.6 + dot(s, vec3(5.))), run = au > 2u ? smoothstep(.93, 1., sin(uCam.w * 1.7 - (s.y + s.z * 1.4 + s.x * .5) * 7.)) * (p * 2. - 1.1) : 0.; float k = sat(f * pu * mix(.35, 1.15, p) + run * .6); c = mix(c, mix(ac, vec3(1), run * .5), k * .85); glow = max(glow, k * mix(.35, 1.5, p)); }
#ifdef PORTRAIT
    float dl = dot(N, normalize(vec3(-.5, .7, .62))), sp = pow(sat(dot(reflect(-V, N), normalize(vec3(-.45, .75, .5)))), 24.); bool sk = mat == M_SKIN; c *= sk ? mix(vec3(.80, .66, .68), vec3(1.05, 1.02, .98), smoothstep(-.20, .42, dl)) : mix(vec3(.62, .64, .78), vec3(1.12, 1.08, 1.), smoothstep(-.08, .16, dl)); if (sk) c += vec3(1., .95, .9) * pow(sat(dot(N, normalize(vec3(-.45, .75, .5) + V))), 24.) * .10 * eyeLit; c += gloss * smoothstep(.35, .6, sp) * .55 + vec3(.9, .85, 1.) * pow(1. - sat(N.z), 3.5) * .28; c = mix(c, sk ? c * 1.25 : i.col * 1.25 + .12, sat(glow) * .55); o0 = vec4(sat(c), 1.);
#else
    if (!(dot(N, N) > .5 && dot(N, N) < 2.)) N = vec3(0, 1, 0);
    if(wxGrid.z>.5 && mat!=M_SKIN && glow<.01 && i.mat!=22) {
        vec3 pos=uCam.xyz+i.rel;
        uint film=surfaceAt(pos.xz);
        if(film!=0u && pos.y>=float(film&1023u)-.16){
            float wetFilm=float((film>>10)&127u)/127.;
            c*=1.-.105*wetFilm;
            gloss=max(gloss,.34*wetFilm*wxOrigin.z);
        }
    }
    o0 = vec4(sqrt(sat(c)), float(mat) / 255.); o1 = vec4(octE(N), sat(glow), 1.); o2 = vec4(sat(i.lt.rgb), gloss); o3 = vec4(0);
#endif
#endif
}
