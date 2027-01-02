// A living head from a real mesh (engine.anim.Visage, made by tools/face.py): free eyelids over real eyeballs, lashes, lips that open onto teeth and a tongue.
// Measured in face units like face.glsl: x to the character's left, y up, z out of the face. The same Face and Look as there say what it shows and how it looks.
// Every corner knows how far it goes when its lid closes, how much of the jaw it follows and how red it is; the rest is bent by place.
const float IRIS = .110, VX = .530, VE = .270, VW = .235, VU = .088, VL = .070, VY = -.545, VM = .335; // eye: middle, half the width, height above and below the middle; mouth: height, half the width. As in tools/face.py
struct Look { vec3 iris, brow, lip, shade; float size, slant, thick, arch; int lash; float paint, age, dots; };
vec4 b4(uint v) { return vec4(v >> 16 & 255u, v >> 8 & 255u, v & 255u, v >> 24) / 255.; }
Look lookOf(uvec4 k) { vec4 a = b4(k.x), b = b4(k.y), c = b4(k.z), d = b4(k.w); uint i = k.x >> 24, j = k.y >> 24, l = k.z >> 24, m = k.w >> 24; return Look(a.rgb, b.rgb, c.rgb, d.rgb, .84 + float(i & 15u) * .0215, .02 + float(i >> 4) * .0165, .55 + float(j & 15u) * .06, float(j >> 4) / 15., int(l & 15u), float(l >> 4) / 15., float(m & 15u) / 15., float(m >> 4) / 15.); }
float shut(Face f, float x) { /* how far the upper lid has come down, 1 is closed; it also follows the eye when that looks down */ float l = x > 0. ? f.lidL : f.lidR, c = l < 0. ? -l : -.24 * l; return clamp(c + .34 * max(-f.gaze.y, 0.) * (1. - c) - .10 * max(f.gaze.y, 0.), -.35, 1.); }
/* Bending by place. ball: 1 for what sits in the eye socket and only follows the size and slant of the eye. */
vec3 bend(Face f, Look k, vec3 q, float ball) {
    vec3 d = vec3(0); float fr = smoothstep(.05, .55, q.z), ax = abs(q.x), s = q.x < 0. ? -1. : 1., up = max(f.cheek, 0.), puff = max(-f.cheek, 0.), sm = max(f.smile, 0.), g;
    vec2 e = vec2(ax - VX, q.y - VE); float n = dot(e / vec2(.40, .27), e / vec2(.40, .27)), in_ = exp(-n * n) * smoothstep(0., .12, ax); d.xy += vec2(e.x * s, e.y * 1.25) * (k.size * 1.04 - 1.) * in_; d.y += (k.slant - .10) * .55 * e.x * in_; /* as far apart as one more eye would need */ d.x -= s * .050 * exp(-dot(e / vec2(.40, .34), e / vec2(.40, .34))) * smoothstep(0., .22, ax); if (ball > .5) return q + d * fr;
    g = gs(vec2(ax - .58, q.y + .17), vec2(.27, .20)); d += vec3(s * .030 * (up + sm * .5), .060 * up + .036 * sm, .050 * up + .034 * sm) * g; g = gs(vec2(ax - .48, q.y + .56), vec2(.26, .24)) * puff; d.x += s * .13 * g; d.z += .08 * g;
    g = gs(vec2(ax, q.y - VY), vec2(.44, .17)); d.x += q.x * (.30 * f.wide + .20 * sm) * g; g = gs(vec2(ax - VM, q.y - VY), vec2(.15, .13)); d.y += f.smile * (f.smile > 0. ? .072 : .056) * g; d.z -= .035 * sm * g; d.y -= .012 * f.smile * gs(vec2(ax, q.y - VY), vec2(.17, .12));
    float b = q.x > 0. ? f.browL : f.browR; g = gs(vec2(ax - .52, q.y - .62), vec2(.34, .15)); d.y += .088 * b * g; d.z += .012 * b * g; g = gs(vec2(ax - .20, q.y - .56), vec2(.17, .14)); d.y -= .075 * f.tilt * g; d.x -= s * .030 * max(f.tilt, 0.) * g; d.z += .022 * max(f.tilt, 0.) * g; d.y += .030 * f.tilt * gs(vec2(ax - .82, q.y - .60), vec2(.18, .13));
    d.z += gs(vec2(q.x, q.y - VY), vec2(.24, .15)) * .085 * max(-f.wide, 0.); d.y += .034 * max(f.teeth, 0.) * f.open * gs(vec2(ax, q.y - VY - .05), vec2(.28, .07)) * step(VY, q.y); return q + d * fr;
}
/* What a corner does by itself. a: way of the upper lid, way of the lower lid, share of the jaw, way forward over the eyeball. */
vec3 stir(Face f, vec3 q, vec4 a, int piece) {
    vec3 d = vec3(0); float c = shut(f, q.x), low = max(f.low, 0.); d.y += -a.x * c + a.y * (max(c, 0.) + low * 1.5 * (1. - max(c, 0.))); d.z += a.w * max(max(c, 0.), a.y > a.x ? low * .6 : 0.);
    float j = f.open * .33 * a.z; if (piece == 3) j *= 1. - .72 * smoothstep(.5, .9, f.teeth) * smoothstep(.5, 1., a.z); d.y -= j; d.z -= j * .22; return d;
}
#ifdef FACE_PAINT
vec2 browOf(Look k, vec2 p) { /* x: distance from the middle of the brow, y: 0 at the nose to 1 at the temple */ float h = (abs(p.x) - .175) / .665, y = .505 + (.055 + .065 * k.arch) * sin(sat(h * .86 + .10) * 3.1416) - .050 * h * h; return vec2(p.y - y, h); }
/* Fine folds that come and go with the expression. */
float crease(Face f, Look k, vec2 p) {
    float ax = abs(p.x), sm = max(f.smile, 0.), h = 0., cr = ax - .24 - (.11 + .05 * sm) * smoothstep(-.14, -.56, p.y); h -= (.0050 * sm + .012 * k.age + .005 * max(f.teeth, 0.) * f.open) * exp(-pow(cr / .030, 2.)) * smoothstep(-.12, -.22, p.y) * smoothstep(-.66, -.46, p.y);
    h -= .014 * max(f.tilt, 0.) * exp(-pow((ax - .070 + (p.y - .46) * .10) / .014, 2.)) * smoothstep(.17, .10, abs(p.y - .47)); float bw = (f.browL + f.browR) * .5; h -= .006 * (sat(bw) * .8 + k.age * .9 + sat(-f.tilt) * .5) * smoothstep(.60, .2, ax) * smoothstep(.15, .05, abs(p.y - .86)) * (.5 - .5 * cos((p.y + .02 * cos(p.x * 5.)) * 82.));
    if (k.age + max(f.low, 0.) > .1) { vec2 c = vec2(ax - VX - .27, p.y - VE); float an = atan(c.y, c.x + .10); h -= .006 * (k.age + max(f.low, 0.) * .35) * smoothstep(.72, .95, cos(an * 9.)) * smoothstep(.18, .10, length(c - vec2(.06, 0))) * step(-.02, c.x); h -= .008 * k.age * exp(-pow((p.y - VE + .17 + .10 * pow(abs(ax - VX) / VW, 2.) * -1.) / .018, 2.)) * smoothstep(1.1, .6, abs(ax - VX) / VW); }
    return h;
}
/* The skin of the head. p: place on the face at rest, n: its normal at rest, red: how much lip, rim: 1 at the upper lid's edge, -1 at the lower one's, 0 away from them. */
void paintSkin(Face f, Look k, vec3 p, vec3 n, float red, float rim, float time, inout vec3 c, out float wet) {
    wet = 0.; float ax = abs(p.x), sm = max(f.smile, 0.), px = max(length(fwidth(p.xy)), 1e-4), fr = smoothstep(.05, .35, p.z), t = (ax - VX) / VW; vec3 skin = c, warm = c * vec3(1.02, .68, .62), dark = c * vec3(.62, .40, .38);
    { vec2 u = vec2(atan(p.x, p.z + .4), p.y); float n = texture(uPaint, u * 1.7).b - .5, m = texture(uPaint, u * 9.).b - .5; c *= 1. + .05 * n + .035 * m * smoothstep(.03, .008, px); c = mix(c, warm, .10 * sat(n * 2.)); } // skin is never one colour
    // blood under the skin: cheeks, nose, ears, chin, around the eyes
    vec3 rose = mix(c * vec3(1.08, .62, .60), vec3(.95, .34, .36), .06 + .24 * smoothstep(.15, .75, luma(c))); float w = max(c.r, max(c.g, c.b)); w = mix(.30, 1., smoothstep(.06, .30, (w - min(c.r, min(c.g, c.b))) / max(w, .01)));
    c = mix(c, rose, w * sat(fr * (gs(vec2(ax - .60, p.y + .14), vec2(.27, .18)) * (.19 + .60 * max(f.blush, 0.)) + gs(vec2(ax, p.y + .12), vec2(.16, .12)) * (.20 + .5 * max(f.blush, 0.)) + gs(vec2(ax, p.y + 1.0), vec2(.16, .10)) * .12) + .34 * smoothstep(1.02, 1.16, ax))); if (f.blush < 0.) c = mix(c, c * vec3(.86, .92, .90), -f.blush * .8 * fr);
    c = mix(c, warm, fr * (.22 * gs(vec2(ax - VX + .06, p.y - VE + .16), vec2(.22, .06)) + .24 * gs(vec2(ax - .24, p.y - VE), vec2(.07, .10)) + .22 * gs(vec2(p.x, p.y - VY + .17), vec2(.15, .035))));
    c = mix(c, dark * .55, .42 * smoothstep(-.60, -1., n.y) * smoothstep(.27, .20, ax) * smoothstep(.02, .05, ax) * smoothstep(-.42, -.34, p.y) * smoothstep(-.12, -.20, p.y) * step(.5, p.z));
    if (k.dots > .05) { vec2 q = p.xy * 17., g = floor(q); float r = hash12(g + 3.); vec2 o = q - g - .3 - .4 * vec2(hash12(g + 11.), hash12(g + 23.)); c = mix(c, c * vec3(.74, .55, .46), fr * .70 * smoothstep(.20 + px * 17., .12, length(o)) * step(r, k.dots * .75) * gs(vec2(ax - .40, p.y + .10), vec2(.40, .17))); }
    float cr = ax - .24 - (.11 + .05 * sm) * smoothstep(-.14, -.56, p.y); c = mix(c, warm, (.14 * sm + .40 * k.age) * exp(-pow(cr / .030, 2.)) * smoothstep(-.12, -.22, p.y) * smoothstep(-.68, -.48, p.y) * fr);
    // the lids: colour that is strongest at the outer corner, a line along the lashes, the moist rim
    float u = max(rim, 0.), l = max(-rim, 0.), out_ = smoothstep(-.9, .9, t); vec3 ink = mix(k.brow * .30, vec3(.10, .055, .06), .55); c = mix(c, mix(k.shade, c * k.shade * 1.3, .35), sat(smoothstep(.05, .85, u) * mix(.45, 1., out_)) * k.paint * .85); c = mix(c, warm, .30 * smoothstep(.3, 1., max(u, l)) * (1. - k.paint));
    if (k.lash == 3) c = mix(c, mix(k.shade * .22, vec3(.035, .025, .035), .5), sat(smoothstep(.12, .75, u) + smoothstep(.45, .95, l) * .8) * .84);
    c = mix(c, vec3(.86, .52, .48) * (.35 + luma(skin)), .55 * smoothstep(.93, 1., l) * step(abs(t), 1.02)); c = mix(c, ink, smoothstep(k.lash == 4 ? .74 : k.lash > 0 ? .88 : .94, k.lash == 4 ? .84 : .985, u) * mix(.60, .95, out_)); wet = .20 * smoothstep(.95, 1., l);
    if (k.lash == 4) { /* a wing that runs out from the corner */ vec2 a = vec2(VX + VW * .86, VE + .012), b = vec2(VX + VW * 1.62, VE + .135), q = vec2(ax, p.y) - a, v = b - a; float h = sat(dot(q, v) / dot(v, v)), d = length(q - v * h) - mix(.028, .002, h); c = mix(c, ink, smoothstep(px, -px, d) * .95 * fr); }
    { // brows: short hairs that lean outwards
        vec2 b = browOf(k, p.xy); float th = .040 * k.thick * smoothstep(-.05, .16, b.y) * mix(1., .28, smoothstep(.35, 1., b.y)), lean = b.y * 44. - b.x * mix(70., 190., sat(b.y * 1.4)) * .42, d = abs(b.x) - th * (1. + .28 * sin(lean * 3.1 + 2. * sin(b.y * 40.))), hair = .5 + .5 * sin(lean * 6.2832 + 3. * texture(uPaint, vec2(b.y * 1.3, b.x * 1.1)).b), fine = smoothstep(.10, .02, px * 6.);
        float a = smoothstep(.012 + px, -.016, d) * step(-.10, b.y) * smoothstep(1.06, .92, b.y) * mix(.82, mix(.66, 1., smoothstep(.2, .8, hair)), fine); c = mix(c, k.brow * mix(.78, .62, hair * fine), a * .93 * fr);
    }
    { // the lips
        float a = smoothstep(.30, .62, red); vec3 L = k.lip * mix(.86, 1.06, smoothstep(VY + .05, VY - .06, p.y)); L *= mix(1., .90 + .16 * smoothstep(.35, .65, texture(uPaint, vec2(p.x * 5., p.y * .7)).b), smoothstep(.06, .02, px)); c = mix(c, L, a * .80); wet = max(wet, a * .22); c = mix(c, dark, .35 * gs(vec2(ax - VM - .012, p.y - VY), vec2(.022 + px * .4, .016 + px * .4)) * fr); }
    if (f.wet > .25) { // tears that well up and roll down the cheek
        for (int i = 0; i < 2; i++) { float a = fract(time * .42 + float(i) * .5 + (p.x > 0. ? .23 : 0.)), y = VE - .09 - a * a * .80, x = VX - .02 + .07 * a; vec2 q = vec2(ax - x, p.y - y); float r = .024 * smoothstep(0., .12, a) * smoothstep(.25, .8, f.wet), d = length(q * vec2(1., q.y > 0. ? .55 : 1.)) - r, tr = max(abs(ax - VX + .02 - .07 * sqrt(sat((VE - .09 - p.y) / .80))) - .006, max(p.y - VE + .09, y - p.y)), m = max(smoothstep(px, -px, d) * step(.003, r), smoothstep(px, -px, tr) * .35 * smoothstep(.3, .9, f.wet)) * fr; c = mix(c, mix(skin * .85 + vec3(.08, .13, .20), vec3(1), smoothstep(.014, .003, length(q - vec2(-.007, .006)))), m * .85); wet = max(wet, m * .7); }
    } else if (f.wet < -.25) { float a = fract(time * .16), y = .70 - a * .22; vec2 q = vec2(p.x - .80, p.y - y); float r = .034 * smoothstep(0., .1, a) * smoothstep(1., .85, a), d = length(q * vec2(1.15, q.y > 0. ? .5 : 1.)) - r, m = smoothstep(px, -px, d) * step(.004, r) * smoothstep(.25, .6, -f.wet) * fr; c = mix(c, mix(skin * .85 + vec3(.08, .13, .20), vec3(1), smoothstep(.016, .004, length(q - vec2(-.010, .008)))), m * .9); wet = max(wet, m * .7); }
}
/* An eyeball. uv: 0 to 1 across the piece, side: 1 on the character's left. */
void paintEye(Face f, Look k, vec2 uv, float side, out vec3 c, out float wet, out float shine) {
    vec2 g = (uv - .5) * 3., p = vec2(g.x * VW, g.y * (VU + VL) * .5 + (VU - VL) * .5); /* x runs the same way in both eyes; t: -1 at the nose, 1 at the temple */ float px = max(length(fwidth(p)), 1e-4), t = g.x * side, o = max(shut(f, side), 0.), top = VU * pow(max(1. - t * t, 0.), .55), lo = -VL * pow(max(1. - t * t, 0.), .62), up = mix(top, mix(lo, top, .16), o);
    vec3 w = vec3(.76, .74, .725) * (1. - .30 * t * t); w = mix(w, vec3(.86, .52, .48), .60 * smoothstep(-.80, -1.02, t) + .14 * smoothstep(.75, 1.05, t)); /* both turn the same way, and a little towards each other, as eyes do that look at something */ vec2 v = (p - vec2(f.gaze.x * .098 - side * .013, f.gaze.y * .042 + .010)) / IRIS; float r = length(v), an = atan(v.y, v.x), st = texture(uPaint, vec2(an * .9, r * .10)).b;
    k.iris = mix(vec3(luma(k.iris)), k.iris, .66) * .74; vec3 I = mix(k.iris * 1.05 + .02, k.iris * .34, smoothstep(.62, .98, r)); I = mix(I, k.iris * 1.35 + .04, smoothstep(.25, -.85, v.y) * smoothstep(.30, .62, r) * smoothstep(1., .74, r) * .85); I *= mix(.70, 1.24, smoothstep(.3, .7, st)); I *= mix(1., .62, smoothstep(-.1, .9, v.y)); float pu = .40 + .12 * f.pupil; I = mix(vec3(.022, .016, .024), I, smoothstep(pu - .05, pu + .07, r)); I = mix(I, k.iris * .18, smoothstep(.84, .95, r) * .85);
    float pr = px / IRIS; c = mix(w, I, smoothstep(1. + pr * .6 + .03, 1. - pr * .6 - .04, r)); c *= mix(.46, 1., smoothstep(-.01, .075, up - p.y)); c *= mix(.80, 1., smoothstep(-.005, .022, p.y - lo));
    float h1 = smoothstep(.17 + pr, .13 - pr, length((v - vec2(-.30, .36)) * vec2(1., .9))), h2 = .35 * smoothstep(.10 + pr, .10 - pr, length(v - vec2(.36, -.40))); h1 *= smoothstep(-.005, .015, up - p.y); c = mix(c, vec3(1.), max(h1 * .95, h2 * .6)); c = mix(c, vec3(.96, .98, 1.), .6 * max(f.wet, 0.) * smoothstep(.024, .006, p.y - lo));
    wet = .60; shine = .02 + .20 * max(h1, h2 * .6);
}
/* Single lashes in the strip that stands on the edge of a lid. uv: along it (0 at the nose), from root to tip. Returns how much hair there is. */
float lashAt(Look k, vec2 uv, bool below) {
    float len = below ? (k.lash > 1 ? .80 : k.lash > 0 ? .55 : .38) : k.lash > 1 ? 1. : k.lash > 0 ? .80 : .50, y = uv.y / len; if (y >= 1.) return 0.; float n = below ? 30. : 34., x = uv.x * n + (uv.x - .35) * y * 1.6, i = floor(x), h = hash12(vec2(i, below ? 7. : 3.)), d = abs(fract(x) - .5 + (h - .5) * .35) * 2., end = .68 + .32 * h, wd = (below ? .30 : .62) * (1. - smoothstep(.0, end, y)) * step(y, end), fw = fwidth(x), sharp = sat((wd - d) / max(fw * 2., .06) + .5);
    float a = mix(sharp, wd * .9, sat(fw * 1.4 - .4)); if (!below) a = max(a, smoothstep(.13, .05, uv.y) * smoothstep(.0, .12, uv.x)); return a * smoothstep(.0, below ? .3 : .10, uv.x);
}
#endif
