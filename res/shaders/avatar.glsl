// The new body of the hero (hp.Avatar): painted skin that lives. It wears the painting, the old tattoos and the face of the old body, because every corner also
// knows where it was there ("canon" place, see Net.more in avatar.rs); i.rest and i.fq are measured there.
const int HIDE = 25, EYES = 26;
#ifdef BODY_VERT
/* The part of bend() that is there without any expression: it belongs to the old face. */
vec3 still(vec3 q) { float ax = abs(q.x); vec2 e = vec2(ax - VX, q.y - VE) / vec2(.40, .34); return vec3(q.x < 0. ? .050 : -.050, 0, 0) * exp(-dot(e, e)) * smoothstep(0., .22, ax) * smoothstep(.05, .55, q.z); }
/* How well underwear of the old kind covers a place of the skin (0 at its hems), in the measures of Bare.underwear. There the skin gives way a little. */
float below(uint style, bool woman, vec3 s, uint zone) {
    float ax = abs(s.x), y = s.y, al = ((ax - .165) * .5 - (y - 1.385) * .866) / .525, c = 0.; bool trunk = zone == 1u, arm = zone == 2u || zone == 3u;
    if (zone == 8u) return 0.; if (style == 2u) return arm ? smoothstep(.94, .88, al) : smoothstep(.158, .185, y) * (zone == 6u ? 0. : 1.) * smoothstep(1.15, 1.45, length((s - vec3(0, 1.50, .01)) / vec3(.056, .078, .10)));
    float low = style == 4u ? .660 : .800, top = style == 3u ? 1.030 : style == 4u ? 9. : 1.035; if (!arm && zone < 6u) c = smoothstep(low + .010, low + .032, y) * smoothstep(top - .006, top - .028, y);
    if (trunk && y > 1.03 && (style == 4u || woman)) { float bottom = style == 4u ? 0. : style == 3u ? 1.205 : 1.215, deep = style == 4u ? 1.480 : style == 3u ? 1.400 : 1.416; vec3 r = style == 4u ? vec3(.069, .100, .14) : vec3(.075, .099, .18); c = smoothstep(bottom + .004, bottom + .018, y) * smoothstep(1.08, 1.35, length((s - vec3(0, deep, .02)) / r)) * smoothstep(.140, .122, ax) * smoothstep(1.412, 1.390, y); }
    return c; }
#else
const float SHEET = 4096., INKY = 2288.;
/* Share and colour of a tattoo. bits: 6 design, 4 size, 5 turn, 1 mirrored. q: metres from the middle of its place, x to the right of who looks at it, y up. most: size in metres that fits there */
vec4 tattoo(uint bits, vec2 q, float most, float px) {
    uint d = bits & 63u; if (d == 0u) return vec4(0); d -= 1u; float a = float(bits >> 10 & 31u) * .19634954, s = most * (.30 + .070 * float(bits >> 6 & 15u)), c = cos(a), e = sin(a); q = vec2(c * q.x + e * q.y, c * q.y - e * q.x); if ((bits >> 15 & 1u) != 0u) q.x = -q.x;
    vec2 size = vec2(320.), at = vec2(float(d % 12u) * 320., INKY + 592. + float(d / 12u) * 320.); if (d >= 36u) { size = vec2(512., 128.); at = vec2(float((d - 36u) % 8u) * 512., INKY + 1552. + float((d - 36u) / 8u) * 128.); s *= 1.25; }
    vec2 u = vec2(q.x, -q.y) / s * size.x + size * .5; if (u.x < 1. || u.y < 1. || u.x > size.x - 1. || u.y > size.y - 1.) return vec4(0);
    return textureLod(uGear, vec3((at + u) / SHEET, i.layer), clamp(log2(max(px / s * size.x, 1e-3)) - .5, 0., 4.)); }
vec3 worn(vec3 c, vec4 t) { /* black lines take the chosen ink, coloured ones keep theirs; skin still shines through a little */ float own = max(t.r, max(t.g, t.b)) - min(t.r, min(t.g, t.b)), l = luma(t.rgb); vec3 ink = mix(i.ink * (.80 + .5 * l) + .5 * l * l, t.rgb * .92, smoothstep(.08, .30, own)); return mix(c, ink * mix(.80, 1.06, luma(c)), t.a * .90); }
/* All sixteen places of the body. s: place on the old body, n: which way the skin looks there. */
vec3 tattoos(vec3 c, vec3 s) {
    if (i.mood == uvec4(0) && i.look == uvec4(0)) return c; float px = length(fwidth(s)); uint bits[16]; for (int k = 0; k < 4; k++) { bits[k * 2] = i.mood[k] & 0xffffu; bits[k * 2 + 1] = i.mood[k] >> 16; bits[8 + k * 2] = i.look[k] & 0xffffu; bits[9 + k * 2] = i.look[k] >> 16; }
    bool right = s.x < 0.; float ax = abs(s.x), al = ((ax - .165) * .5 - (s.y - 1.385) * .866) / .525, ac = (ax - .165) * .866 + (s.y - 1.385) * .5; bool arm = ax > .150 && al > -.06 && s.y > .70 && ac > -.055; int h = right ? 0 : 1;
    if (arm) { /* unrolled around the bone: the middle of a picture is on the outside of the arm */
        float r = al < .45 ? .046 : mix(.040, .030, smoothstep(.5, 1., al)), an = atan(s.z, ac) * r * (right ? 1. : -1.);
        if (al < 1.02) { c = worn(c, tattoo(bits[4 + h], vec2(an, (.235 - al) * .525), .235, px)); c = worn(c, tattoo(bits[6 + h], vec2(an, (.72 - al) * .525), .220, px)); }
        if (al > .93) c = worn(c, tattoo(bits[8 + h], vec2(s.z * (right ? 1. : -1.), (1.135 - al) * .525) * step(0., ac + .006), .090, px) * smoothstep(-.004, .004, ac)); }
    else if (s.y > .90) { float sx = s.x;
        if (s.z > 0.) { c = worn(c, tattoo(bits[0], vec2(sx, s.y - 1.315), .290, px)); c = worn(c, tattoo(bits[1], vec2(sx, s.y - 1.085), .250, px)); }
        else { c = worn(c, tattoo(bits[2], vec2(-sx, s.y - 1.300), .330, px)); c = worn(c, tattoo(bits[3], vec2(-sx, s.y - 1.050), .270, px)); }
        if (ax > .045) c = worn(c, tattoo(bits[14 + h], vec2((s.z - .005) * (right ? 1. : -1.), s.y - 1.165), .230, px) * smoothstep(.045, .070, ax)); }
    else { float y = s.y, cx = .090, an = atan((s.x - (right ? -cx : cx)) * (right ? -1. : 1.), s.z + .004), r = y > .48 ? .072 : .050, w = (an - .55) * r * (right ? -1. : 1.); c = worn(c, tattoo(bits[10 + h], vec2(w, y - .690), .260, px)); c = worn(c, tattoo(bits[12 + h], vec2(w, y - .300), .220, px)); }
    return c; }
vec3 tattoosHead(vec3 c, vec3 s, vec3 q) { if (i.art == 0u) return c; float px = length(fwidth(s)); if (s.y < 1.50) c = worn(c, tattoo(i.art & 0xffffu, vec2((atan(s.x, s.z + .03) + .95) * .052, s.y - 1.452), .090, px)); if (q.z > .1) c = worn(c, tattoo(i.art >> 16, (q.xy - vec2(.64, -.20)) * .0925, .060, px)); return c; }
/* The eye that was made with the new body, turned towards what it looks at. uv: place on the eye in face units from its middle, x to the character's left. */
void gazeAt(Face f, Look k, vec2 uv, vec3 a, out vec3 c, out float wet, out float shine) {
    const float R = .159, WIDE = .589; float side = a.x > 0. ? 1. : -1., t = (abs(a.x) - VX) / VW, y = a.y - VE, o = max(shut(f, side), 0.), top = VU * pow(max(1. - t * t, 0.), .55), lo = -VL * pow(max(1. - t * t, 0.), .62), up = mix(top, mix(lo, top, .16), o);
    vec2 v = uv - vec2(f.gaze.x * .075 - side * .010, f.gaze.y * .050); float px = max(length(fwidth(uv)), 1e-4), r = length(v) / R; vec3 w = vec3(.90, .88, .865); w = mix(w, vec3(.86, .55, .50), .55 * smoothstep(-.72, -1.0, t) + .12 * smoothstep(.75, 1.05, t));
    vec2 q = v * (1. - .16 * f.pupil * smoothstep(1., .35, r)); vec2 tx = (vec2(560., 2288.) + 128. + vec2(q.x, -q.y) / WIDE * 256.) / SHEET; vec3 p = textureLod(uGear, vec3(tx, i.layer), clamp(log2(px / WIDE * 256.) - .3, 0., 4.)).rgb; float l = luma(p), on = smoothstep(.92, .75, l); vec3 I = mix(p, k.iris * l * 1.65 + l * l * l * .18, on);
    c = mix(w, I, smoothstep(1. + px / R, 1. - px / R - .02, r)); c *= mix(vec3(.44, .42, .48), vec3(1), smoothstep(-.012, .050, up - y)); c *= mix(.82, 1., smoothstep(-.005, .022, y - lo)); c = mix(c, vec3(.96, .98, 1.), .6 * max(f.wet, 0.) * smoothstep(.024, .006, y - lo));
    c *= 1. - .88 * smoothstep(.80, 1., o); wet = .55; shine = .02 + .18 * smoothstep(.90, .97, l) * step(r, 1.); }
#endif
