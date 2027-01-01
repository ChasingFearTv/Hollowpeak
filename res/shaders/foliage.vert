// GRASS: tufts of three blades. LEAF: camera-facing leaf cards with round, tree-shaped normals.
#include "common.glsl"
layout(std430, binding = 1) readonly buffer Objs { Obj objs[]; };
layout(std430, binding = 3) readonly buffer Pieces { uint pb[]; };
layout(binding = 1) uniform sampler2D uPaint; layout(binding = 17) uniform usampler2D uMask;
uniform int uCascade; uniform vec3 uRight, uUp; uniform vec4 uTread[24]; uniform int uTreads; // who stands in the grass (radius above 0) and who lies in it (below 0)
out F { vec3 rel; vec3 nor; vec3 col; vec4 lt; vec2 uv; flat int layer; } o;
void main() {
    Obj b = objs[gl_BaseInstance]; vec3 base = relOf(b.org.xyz);
#ifdef GRASS
    uint i = (b.b.y + uint(gl_InstanceID)) * 4u, w1 = pb[i + 1u], w2 = pb[i + 2u]; vec3 rel = base + vec3(pb[i] & 0xffffu, pb[i] >> 16, w1 & 0xffffu) * b.scale.xyz - vec3(4, 0, 4); rel.y -= b.bmin.w; float d = length(rel); int v = gl_VertexID; bool far = v >= 45; if (far) v -= 45;
    int bl = far ? v / 3 : v / 9, k = far ? v % 3 : v % 9; const int T[9] = int[9](0, 1, 3, 0, 3, 2, 2, 3, 4); int p = far ? (k == 2 ? 4 : k) : T[k]; float t = p < 2 ? 0. : p < 4 ? .52 : 1., sx = p == 4 ? 0. : (p & 1) == 0 ? -1. : 1.;
    float r = float(w2 >> 24) / 255.; vec3 wp = rel + uCam.xyz; float a = r * 41. + float(bl) * 2.17, r2 = fract(r * 7.13 + float(bl) * .37); vec2 f = vec2(cos(a), sin(a)); float lush = textureLod(uPaint, wp.xz * .011, 0.).r;
    float h = (.24 + .30 * r2) * mix(.60, 1.80, smoothstep(.3, .75, lush)) * (1. - smoothstep(.72, 1., d / uMisc.x)), wd = (.013 + .010 * r2) * (1. + d * .085) * (t > .3 ? .72 : 1.);
#ifndef SHADOW
    h *= mix(.25, 1., smoothstep(.4, 1.5, d));
#endif
    vec2 off = vec2(cos(a * 1.7), sin(a * 1.7)) * (.04 + .19 * r2); float gust = textureLod(uPaint, wp.xz * .0085 - uWind.xy * uCam.w * .045, 0.).r, bend = (smoothstep(.32, .8, gust) * 1.05 + .10 + .07 * sin(uCam.w * 2.6 + r * 40. + wp.x)) * uWind.z; vec2 lean = uWind.xy * bend + f * .22;
    vec2 q = rel.xz - uPl.xz; float e = length(vec3(q, (rel.y - uPl.y) * .7)); lean += normalize(q + 1e-4) * 1.7 * smoothstep(1., .25, e);
    if (d < 34.) for (int i = 0; i < uTreads; i++) { vec4 T = uTread[i]; vec3 g = rel - T.xyz; g.xz += off; float R = abs(T.w), D = length(vec3(g.xz, g.y * .6)) / R; if (D < 1.) { float s = smoothstep(1., .45, D); lean += normalize(g.xz + 1e-4) * s * (T.w < 0. ? .9 : 1.5); if (T.w < 0.) h *= 1. - .80 * s; } }
    vec3 P = rel + vec3(off.x, -.03, off.y); P.xz += vec2(-f.y, f.x) * sx * wd + lean * h * t * t * .75; P.y += h * t * (1. - .28 * dot(lean, lean) * t);
    vec3 c = lin(unpackUnorm4x8(w2).rgb); float hue = textureLod(uPaint, wp.xz * .021 + .4, 0.).r; c *= mix(vec3(.88, 1.0, 1.02), vec3(1.12, 1.0, .86), smoothstep(.32, .68, hue + (r2 - .5) * .3)); c = c * mix(.60, 1.14, t) + vec3(.030, .032, .012) * t * t * smoothstep(.35, .8, gust) * uWind.z; c *= mix(.90, 1.10, fract(r2 * 5.3)); if (fract(r * 13.7) > .93 && bl == 0) c = mix(c, vec3(.42, .36, .17), t * .75); uint weather=surfaceAt(wp.xz);
    float frost=float((weather>>17)&127u)/127.;
    o.col=mix(c,vec3(.69,.76,.84),frost*t*.77); vec4 l = unpackUnorm4x8(pb[i + 3u]); o.lt = vec4(l.xyz, l.w * mix(.74, 1., t)); vec2 nn = vec2(int(w1 << 8) >> 24, int(w1) >> 24) / 127.; o.nor = normalize(vec3(nn.x, sqrt(max(1. - dot(nn, nn), .05)), nn.y) + vec3(f.x, 0, f.y) * .16); o.uv = vec2(0); o.layer = -1;
#else
    uint i = (b.b.w + uint(gl_InstanceID)) * 5u, w1 = pb[i + 1u], w2 = pb[i + 2u]; vec3 rel = base + vec3(pb[i] & 0xffffu, pb[i] >> 16, w1 & 0xffffu) * b.scale.xyz - vec3(4, 0, 4); rel.y -= b.bmin.w; float d = length(rel), size = float(w1 >> 24) / 255. * 6., r = float(w1 >> 16 & 255u) / 255.;
    if (b.org.w > 0) { ivec2 c = (uCamI.xz + ivec2(floor(rel.xz + uCamF.xz))) >> 5; if (d < 900. && (texelFetch(uMask, c & 63, 0).r & 1u) != 0u || b.org.w > 1 && d < 6000. && (texelFetch(uMask, c >> 3 & 63, 0).r & 2u) != 0u) size = 0.; } else size *= inversesqrt(keepLeaf(d)) * mix(1., .9, step(keepLeaf(d), .99));
#ifndef SHADOW
    size *= mix(.12, 1., smoothstep(.5, 2.4, d)); // leaves right in front of the eye shrink instead of filling the picture
#endif
    const vec2 Q[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, -1), vec2(1, 1), vec2(-1, 1)); vec2 q = Q[gl_VertexID % 6]; float a = r * TAU; vec2 qr = mat2(cos(a), sin(a), -sin(a), cos(a)) * q; vec3 wp = rel + uCam.xyz;
    float g = textureLod(uPaint, wp.xz * .01 - uWind.xy * uCam.w * .035, 0.).r; vec3 P = rel; P.xz += uWind.xy * (g - .35) * .5 * uWind.z; P += vec3(sin(uCam.w * 1.7 + r * 30.), cos(uCam.w * 1.4 + r * 50.), sin(uCam.w * 1.9 + r * 20.)) * .035 * uWind.z; P += (uRight * qr.x + uUp * qr.y) * size * .5;
    vec4 cc = unpackUnorm4x8(w2); o.layer = int(w2 >> 24); o.uv = q * .5 + .5; o.lt = unpackUnorm4x8(pb[i + 3u]); vec3 n = octD(octU(pb[i + 4u])); o.nor = normalize(n + (uRight * qr.x + uUp * qr.y) * .28); uint weather=surfaceAt(wp.xz);
    float frost=float((weather>>17)&127u)/127.;
    o.col=mix(lin(cc.rgb),vec3(.72,.80,.87),frost*smoothstep(-.2,.9,n.y)*.86);
#endif
    o.rel = P;
#ifdef SHADOW
    gl_Position = uSh[uCascade] * vec4(P, 1.); gl_Position.xy = gl_Position.xy * 2. - 1.;
#else
    gl_Position = uVP * vec4(P, 1.);
#endif
}
