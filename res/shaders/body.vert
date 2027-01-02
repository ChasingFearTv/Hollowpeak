// Skinned characters, creatures, tools and dropped items. A vertex is drawn only while its body part is still attached.
#include "common.glsl"
#include "face.glsl"
#include "visage.glsl"
#include "head.glsl"
#define BODY_VERT
#include "avatar.glsl"
struct Inst { uint bones, mask, cuts, face; vec4 tintA, tintB; vec4 fx; uvec4 r, mood, look, head, head2, head3; }; // face: 0 none, otherwise 1 + face set, with its expression in mood and appearance in look (see face.glsl). fx: hurt flash, dissolve, glow boost, light override (-1 none). r.x base vertex, r.y skin marks (bits 0-7) and precious light (bits 8-10 strength 0-4, bits 11-31 its colour, 7 bits a channel), r.z third tint, r.w hidden zones, bit 16 casts no shadow, bit 17 only a shadow, bits 18-19 the face set the head shape is measured in (0 none), bits 20-24 millimetres by which a layer of clothing lies further out
layout(std430, binding = 10) readonly buffer Insts { Inst inst[]; };
layout(std430, binding = 11) readonly buffer Bones { vec4 bone[]; };
layout(std430, binding = 12) readonly buffer BVerts { uint bv[]; };
layout(binding = 23) uniform sampler3D uLit; uniform int uCascade;
out B { vec3 rel; vec3 nor; vec3 rn; vec3 col; vec3 rest; vec2 uv; vec4 lt; vec4 fx; flat int mat; flat int layer; flat uint face; flat float glow; flat uint marks; flat vec3 ink; vec3 fq, fx1, fy1; flat uvec4 mood, look; vec2 lid; flat uint art; flat vec3 cloth; } o; uniform vec4 uFaceRect[16];
void main() {
    Inst q = inst[gl_BaseInstance + gl_InstanceID]; uint i = uint(gl_VertexID) * 9u; vec3 p = uintBitsToFloat(uvec3(bv[i], bv[i + 1u], bv[i + 2u])), n = octD(octU(bv[i + 3u])); vec4 c = unpackUnorm4x8(bv[i + 4u]); uint bi = bv[i + 5u], f = bv[i + 7u], part = f & 31u; vec4 w = unpackUnorm4x8(bv[i + 6u]); vec3 P = vec3(0), N = vec3(0), AX = vec3(0), AY = vec3(0), rest = p, rn = n; o.fq = vec3(9); o.mood = q.mood; o.look = q.look;
    uint mt = f >> 16 & 255u; vec4 own = c; bool more = (f >> 5 & 31u) == 31u; vec3 base = p, grow = vec3(1); uvec4 m4 = uvec4(0); o.lid = vec2(0); o.art = q.cuts; o.cloth = q.tintB.rgb;
    if (more) { /* a corner of the new body: from here to the end of the face it is worked out on the old one, and moves as far as that one does */ uint e = i + 9u; p = uintBitsToFloat(uvec3(bv[e], bv[e + 1u], bv[e + 2u])); rest = p; own = unpackUnorm4x8(bv[e + 3u]); m4 = uvec4(bv[e + 4u], bv[e + 6u], bv[e + 7u], bv[e + 8u]); grow = unpackUnorm4x8(bv[e + 5u]).rgb * 2.; o.lid = vec2(unpackUnorm4x8(m4.x).r, float(m4.x >> 8 & 255u) / 127.5 - 1.); }
    int kind = mt >= 21u && mt <= 24u ? int(mt) - 21 : !more || q.face == 0u ? -1 : mt == 25u ? 0 : mt == 26u ? 1 : mt == 11u || mt == 12u || mt >= 18u && mt <= 20u ? 4 : -1; if (kind >= 0) { /* a living head: lids, lips and jaw go their ways, brows and cheeks are bent by place */ if (kind < 4) c = vec4(1, 1, 1, 0);
        if (q.face > 0u) { vec4 R = uFaceRect[q.face - 1u]; vec3 a = vec3(p.x, p.y - R.y, p.z) / R.z, m; Face F = faceOf(q.mood); Look K = lookOf(q.look); float ball = kind == 1 ? 1. : 0.; if (more) { K.size *= .95; K.slant -= .0355; } o.fq = a; m = bend(F, K, a, ball) + stir(F, a, own * vec4(.25, .25, 1., .25), kind); if (more) m -= still(a);
#ifndef SHADOW
            if (kind == 0) { vec3 t1 = normalize(cross(abs(n.y) < .9 ? vec3(0, 1, 0) : vec3(1, 0, 0), n)), t2 = cross(n, t1), m0 = bend(F, K, a, 0.); n = normalize(cross(bend(F, K, a + t1 * .02, 0.) - m0, bend(F, K, a + t2 * .02, 0.) - m0)); }
#endif
            p = vec3(m.x, m.y + R.y / R.z, m.z) * R.z; } }
    if (part <= 1u && (q.head != uvec4(0) || q.head2 != uvec4(0) || q.head3 != uvec4(0)) && (q.r.w >> 18 & 3u) > 0u) { vec4 R = uFaceRect[(q.r.w >> 18 & 3u) - 1u]; vec3 a = vec3(p.x, p.y - R.y, p.z) / R.z, m0 = a; if (part == 1u || a.y > -1.85) { /* the neck of the trunk follows the head, or a gap would open between them */ m0 = headShape(q.head, q.head2, q.head3, a);
#ifndef SHADOW
        vec3 t1 = normalize(cross(abs(n.y) < .9 ? vec3(0, 1, 0) : vec3(1, 0, 0), n)), t2 = cross(n, t1); n = normalize(cross(headShape(q.head, q.head2, q.head3, a + t1 * .03) - m0, headShape(q.head, q.head2, q.head3, a + t2 * .03) - m0));
#endif
        p = m0 * R.z + vec3(0, R.y, 0); } }
    float dim = 1.;
    if (more && mt == 25u && q.face == 0u) { /* muscles of the new body: as below, less of them through painted clothes */ bool ab = abs(rest.x) < .085 && rest.z > .02 && rest.y > .97 && rest.y < 1.235; float def = float(q.r.y >> (ab ? 16 : 11) & 31u) / 31. * ((q.r.y >> 21 & 3u) == 2u ? 1. : 1. - .65 * own.a); vec3 m = octD(octU(m4.x)); dim = 1. - .45 * def * (1. - sat(dot(n, m))); n = normalize(mix(n, m, max(min(1., def * 1.05), (q.r.y >> 21 & 3u) == 2u ? own.b : 0.))); /* own.b: where the painted clothes end, see Hems in avatar.rs */ }
    if (more) { p = base + (p - rest) * grow; if (mt == 25u && q.face == 0u && (q.r.y >> 21 & 3u) == 2u) { /* the painted clothes are 4 mm thick: without them the skin lies deeper, and a little more below others */ p -= octD(octU(m4.x)) * .0041 * own.a + normalize(n) * .014 * below(q.r.y >> 23 & 7u, (q.r.y >> 26 & 1u) != 0u, rest, f >> 12 & 15u); } vec3 p1 = p, n1 = n; vec4 pull = unpackUnorm4x8(m4.w); for (int k = 0; k < 4; k++) { if (pull[k] <= 0.) continue; /* muscles and soft parts as large as in this person */ uint b = (q.bones + (m4.z >> (k * 8) & 255u)) * 3u; vec4 a = bone[b], d = bone[b + 1u], e = bone[b + 2u], h = vec4(p1, 1.); p += pull[k] * (vec3(dot(a, h), dot(d, h), dot(e, h)) - p1); n += pull[k] * (vec3(dot(a.xyz, n1), dot(d.xyz, n1), dot(e.xyz, n1)) - n1); } n = normalize(n); if (mt == 25u) c.rgb = unpackUnorm4x8(m4.y).rgb * 2.; }
    if ((f >> 16 & 255u) == 0u && (f >> 24) == 0u && bv[i + 8u] != 0u && (q.r.y >> 8 & 7u) == 0u) { /* muscles: the second normal, as strong as this body is trained (see Sculpt.fine) */
        bool ab = abs(p.x) < .085 && p.z > .02 && p.y > .97 && p.y < 1.235; float def = float(q.r.y >> (ab ? 16 : 11) & 31u) / 31.; vec3 m = octD(octU(bv[i + 8u])); dim = 1. - .45 * def * (1. - sat(dot(n, m))); n = normalize(mix(n, m, min(1., def * 1.05))); }
    // Give the two sides of the nape joint the same radial normal. Fade to
    // the sculpted normals before reaching the chin, ears or shoulders.
    if ((q.r.w >> 18 & 3u) == 1u && (mt == 0u || mt == 21u) && rest.y > 1.448 && rest.y < 1.503) {
        vec3 radial = vec3(rest.x,0.,rest.z+.036);
        float blend = smoothstep(1.448,1.472,rest.y)*(1.-smoothstep(1.484,1.503,rest.y))
            *(1.-smoothstep(.008,.038,rest.z))*smoothstep(.024,.042,length(radial));
        n = normalize(mix(n, radial / max(.001,length(radial)), blend));
    }
    p += n * float(q.r.w >> 20 & 31u) * .001;
    for (int k = 0; k < 4; k++) { if (w[k] <= 0.) continue; uint b = (q.bones + (bi >> (k * 8) & 255u)) * 3u; vec4 a = bone[b], d = bone[b + 1u], e = bone[b + 2u]; vec4 h = vec4(p, 1.); P += w[k] * vec3(dot(a, h), dot(d, h), dot(e, h)); N += w[k] * vec3(dot(a.xyz, n), dot(d.xyz, n), dot(e.xyz, n)); AX += w[k] * vec3(a.x, d.x, e.x); AY += w[k] * vec3(a.y, d.y, e.y); } o.fx1 = AX; o.fy1 = AY;
    uint cap = f >> 5 & 31u, tn = f >> 10 & 3u; bool show = (q.mask >> part & 1u) != 0u && (cap == 0u || cap == 31u || (q.cuts >> cap & 1u) != 0u) && (q.r.w >> (f >> 12 & 15u) & 1u) == 0u;
    // Extend the skin mask across the shoulder seam of short sleeves and the
    // waistband. Use bind coordinates so a raised arm cannot move the cut.
    if ((q.r.w >> 18 & 3u) == 1u && mt == 0u) {
        uint zone = f >> 12 & 15u;
        if (zone == 2u && (q.r.w & 2u) != 0u &&
            dot(vec2(abs(rest.x) - .165,rest.y - 1.385), vec2(.5,-.866)) < .130) show = false;
        if (zone == 1u && (q.r.w & 16u) != 0u && rest.y < .963) show = false;
        if (zone == 5u && (q.r.w & 64u) != 0u && rest.y < .133) show = false;
    }
#ifdef SHADOW
    show = show && (q.r.w >> 16 & 1u) == 0u && mt != 18u && mt != 19u && mt != 23u; /* single hairs cast no shadow of their own, the shape below them does */
#else
    show = show && (q.r.w >> 17 & 1u) == 0u;
#endif
    if (!show) P = vec3(uintBitsToFloat(0x7fc00000u));
    vec3 tc = vec3(q.r.z >> 16 & 255u, q.r.z >> 8 & 255u, q.r.z & 255u) / 255.; o.marks = q.r.y; o.ink = tn == 1u && q.tintA.w > 1.5 || tn == 2u && q.tintB.w > 1.5 ? vec3(-1) : tc; o.col = tn == 3u ? c.rgb * tc : tn == 1u ? c.rgb * q.tintA.rgb * 1.02 : tn == 2u ? c.rgb * q.tintB.rgb * 1.02 : c.rgb; o.col *= dim; o.glow = c.a; o.rel = P; o.nor = N; o.rn = rn; o.rest = rest; o.mat = int(mt); o.layer = int(f >> 24); o.face = q.face; o.uv = vec2(bv[i + 8u] & 0xffffu, bv[i + 8u] >> 16) / 16384.; if (mt == 21u) o.uv = vec2(float(bv[i + 8u] & 255u) / 255., float(bv[i + 8u] >> 8 & 255u) / 127.5 - 1.); if (mt == 24u) o.col = unpackUnorm4x8(bv[i + 8u]).rgb; if (mt == 25u) o.ink = tc; o.fx = q.fx;
    vec3 lp = P + normalize(N + 1e-5) * .35 + uCamF.xyz + vec3(uCamI.xyz & WRAP); vec4 l = textureLod(uLit, lp.yxz / VOL, 0.); o.lt = q.fx.w >= 0. ? vec4(q.fx.w, 0, 0, 1) : length(P.xz) > 120. ? vec4(1, 0, 0, 1) : vec4(l.rgb / max(l.a, .1), 1.);
#ifdef SHADOW
    gl_Position = uSh[uCascade] * vec4(P, 1.); gl_Position.xy = gl_Position.xy * 2. - 1.;
#elif defined ICON || defined PORTRAIT
    gl_Position = uSh[0] * vec4(P, 1.);
#else
    gl_Position = uVP * vec4(P, 1.);
#endif
}
