// Glass, crystal and ice. Three rounds over the same faces, see Renderer.glass: 0 what has a body of its own (frosted glass, ice, crystal,
// grates), 1 the light that clear and stained panes let through, multiplied onto the picture, 2 what those panes throw back, added to it.
#include "common.glsl"
#include "tex.glsl"
#include "labpbr.glsl"
#include "sky.glsl"
#include "lighting.glsl"
#include "trace.glsl"
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
uniform int uMode, uSide, uClear, uMirror;
layout(location = 0) out vec4 o;
const int CLEAR = 1, STAINED = 2, FROSTED = 3, FROZEN = 4, JEWEL = 5, GRATE = 6, WINDOW = 7;
// What is mirrored: the sky, then the picture on the screen, then the world by ray tracing
vec3 mirror(vec3 rel, vec3 N, vec3 r, float dist, float sky, float noise) {
    vec3 c = atmos(vec3(r.x, abs(r.y) * .96 + .02, r.z)) * max(sky, .03); if (r.y < 0.) c = mix(c, uGnd.rgb * sky * .5, sat(-r.y * 3.));
    if (uMirror > 1) { float st = max(dist * .05, .35), q = st * (.4 + noise); for (int k = 0; k < 20; k++) { vec3 s = rel + r * q; vec4 p = uVPn * vec4(s, 1.); if (p.w <= 0.) break; vec2 u = p.xy / p.w * .5 + .5; if (any(lessThan(u, vec2(0))) || any(greaterThan(u, vec2(1)))) break; float zs = textureLod(uDepthC, u, 0.).r; if (zs > p.z / p.w && zs > 0.) { float a = length(relAt(u, zs)), b = length(s); if (b - a < st * 2.2 + .3) return textureLod(uScene, u, 0.).rgb; break; } q += st; st *= 1.28; } }
    if (uMirror > 2 && uOpt.z > .5 && dist < 80.) { vec3 q = rel + uCamF.xyz + N * .12; Hit h = trace(q, r, 80., 64, noise); if (h.hit) { vec3 hr = r * h.t + rel; c = haze(hitLight(q + r * h.t, h.n, h.id, noise), hr, hr.y + uCam.y, sky); } }
    return c;
}
// Faces in the water are seen through its surface from above, the others from below
int side(bool wet) { return wet != (uFog.z > .5) ? 0 : 1; }
void main() {
    int m = int(i.mat.x * 255. + .5), how = m & 7; bool wet = (m & 8) != 0, picture = (m & 16) != 0, body = how >= FROSTED && how <= GRATE;
    if (side(wet) != uSide || body != (uMode == 0)) discard; if (how == WINDOW && uClear < 2) discard;
    vec3 rel = i.rel, wp = rel + uCam.xyz, rd = normalize(rel), N = i.nor; float dist = length(rel), noise = ign(gl_FragCoord.xy); vec2 uv = gl_FragCoord.xy * uRes.zw;
    uint row = labRow(i.layer); vec2 gx = dFdx(i.uv), gy = dFdy(i.uv); vec4 t = picture ? labColour(row, i.uv, gx, gy) : vec4(1); vec3 tint = lin(i.col.rgb), alb = picture ? lin(t.rgb) : tint; vec4 sf = vec4(0, 0, .05, 0); int metal = 10; if (picture) { vec4 s = labSpec(row, i.uv, gx, gy); sf = vec4(labRelief(row, i.uv, gx, gy).xy, 1. - s.r, s.a); metal = int(s.g * 255. + .5); }
    if (how == GRATE) { if (picture && t.a < .42) discard; }
    // the surface: from the normal map where there is one, else the slow waves of glass that was poured, or the grain of frosted glass
    vec3 tu = abs(N.x) > .5 ? vec3(0, 0, 1) : vec3(1, 0, 0), tv = abs(N.y) > .5 ? vec3(0, 0, 1) : vec3(0, -1, 0); vec2 sl = sf.rg, wq = vec2(dot(wp, tu), dot(wp, tv)); float rough = how == FROSTED ? .8 : how == FROZEN ? .30 : how == JEWEL ? .12 : how == GRATE ? sf.b : how == STAINED ? .12 : .02;
    if (!picture) sl = (vec2(texture(uPaint, wq * .043).r, texture(uPaint, wq * .043 + .37).r) - .5) * .05; if (how == FROSTED && !picture) sl += (vec2(texture(uPaint, wq * .71).b, texture(uPaint, wq * .71 + .5).b) - .5) * .5;
    float far = 1. - smoothstep(24., 70., dist); vec3 Np = normalize(N + (tu * sl.x + tv * sl.y) * (how == STAINED ? .35 : how == JEWEL ? 1.1 : .8) * far);
    vec3 a0 = air(vec3(0), rel, wp.y, i.lt.x, uv), k = max(air(vec3(1), rel, wp.y, i.lt.x, uv) - a0, vec3(0)); // the air in front of it: what it adds, and what it lets through
    if (uMode == 1) { vec3 T = how == STAINED && picture ? stain(alb) : tint; T *= metal >= 230 ? 0. : 1.; o = vec4(mix(vec3(1), T, k), 1); return; } /* lead lets nothing through */
    float cs = sat(dot(Np, -rd)), F = .04 + (max(1. - rough, .04) - .04) * pow(1. - cs, 5.); vec3 r = reflect(rd, Np); if (dot(r, N) < 0.) r = reflect(r, N);
    float ndl = dot(Np, uSun.xyz), sh = shadowAt(rel, N, 1., noise) * cloudShade(wp); vec3 amb = mix(uGnd.rgb, uAmb.rgb, Np.y * .5 + .5) * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y + COOL * i.lt.z * i.lt.z + .004, L = uSunCol.rgb * max(ndl, 0.) * sh + amb;
    vec3 H = normalize(uSun.xyz - rd); float sp = pow(sat(dot(Np, H)), mix(900., 24., sqrt(rough))) * mix(7., .25, sqrt(rough)) * sh * step(0., ndl);
    vec3 S = mirror(rel, N, r, dist, i.lt.x, noise) * F + uSunCol.rgb * sp; if (uHeld.w > 0.) { vec3 hv = uHeldP.xyz - rel; float hd = length(hv); if (hd < uHeld.w) { float a = 1. - hd / uHeld.w; L += uHeld.rgb * a * a; S += uHeld.rgb * a * a * pow(sat(dot(Np, normalize(hv / max(hd, .01) - rd))), 60.) * .8; } }
    if (uMode == 2) { // everything in front of this pane colours what it throws back
        if (how == STAINED) S += alb * L * i.col.a * .5; vec3 front = uClear > 1 && dist < 60. ? through(uCamF.xyz, rd, dist - .04, 80, 3.) : vec3(1); S = S * k * front; if (any(isnan(S))) S = vec3(0); o = vec4(min(S, vec3(40)), 1); return; }
    float op = how == GRATE ? 1. : i.col.a, glow = sf.a; if (picture && how != GRATE) op = sat(op + (luma(alb) - .45) * .45 + pow(1. - cs, 3.) * .2); if (uClear < 2) op = max(op, .72);
    vec3 bg = vec3(0);
    if (op < 1.) { // what is behind: bent by the surface, blurred by its roughness. Nothing in front of the glass is picked up
        float zb = textureLod(uDepthC, uv, 0.).r, bd = zb > 0. ? length(relAt(uv, zb)) : 400., deep = sat((bd - dist) * .5); vec2 ru = uv; if (uClear > 1) { vec4 q = uVPn * vec4(rel + (Np - N) * (how == JEWEL ? .55 : how == FROZEN ? .35 : .12) * deep, 1), p = uVPn * vec4(rel, 1); ru = uv + (q.xy / q.w - p.xy / p.w) * .5; }
        int n = uClear < 2 ? 1 : uClear < 3 ? 6 : 12; float rad = rough * .055 * deep * clamp(5. / dist, .06, 1.), all = 0.; for (int j = 0; j < n; j++) { float a = (float(j) + noise) * 2.3999632, q = n == 1 ? 0. : sqrt((float(j) + .5) / float(n)) * rad; vec2 u = ru + vec2(cos(a) * uRes.y / uRes.x, sin(a)) * q; u = clamp(u, uRes.zw, 1. - uRes.zw); float z = textureLod(uDepthC, u, 0.).r; if (z > 0. && length(relAt(u, z)) < dist - .3) continue; vec3 c = textureLod(uScene, u, 0.).rgb; if (how == JEWEL && uClear > 2) { vec2 s = (ru - uv) * .16; c = vec3(textureLod(uScene, clamp(u + s, vec2(0), vec2(1)), 0.).r, c.g, textureLod(uScene, clamp(u - s, vec2(0), vec2(1)), 0.).b); } bg += min(c, vec3(12)); all += 1.; } bg = all > 0. ? bg / all : textureLod(uScene, uv, 0.).rgb;
    }
    vec3 T = picture && how != GRATE ? mix(tint, sqrt(alb), .35) : tint; float in_ = how == GRATE ? 0. : pow(sat(dot(rd, uSun.xyz)), 3.) * .7 + .15; // light that wanders through the body
    S += alb * (L + uSunCol.rgb * sh * in_ * T) * op + alb * glow * 3.2; vec3 c = bg * mix(vec3(1), T, k) * (1. - op) + S * k + a0 * op; if (any(isnan(c))) c = vec3(0); o = vec4(min(c, vec3(40)), 1);
}
