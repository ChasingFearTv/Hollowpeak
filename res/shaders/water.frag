#include "common.glsl"
#include "tex.glsl"
#include "sky.glsl"
#include "lighting.glsl"
#include "trace.glsl"
#include "ripple.glsl"
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
layout(location = 0) out vec4 o;
uniform int uWaterLook; // see Quality.water
vec2 wave(vec2 p, float t) { vec4 a = texture(uPaint, p * .021 + vec2(t * .011, t * .006)), b = texture(uPaint, p * .047 - vec2(t * .013, -t * .009)); return vec2(a.r + b.b * .6, a.b * .6 + b.r) - .82; }
// The same waves carried along by a current: two copies that drift and take turns, so the pattern never stretches
vec2 carried(vec2 p, vec2 f, float t) { float a = fract(t * .45), b = fract(t * .45 + .5), n = texture(uPaint, p * .03).r; a = fract(a + n); b = fract(b + n); vec2 wa = wave((p - f * a * 2.2) * 1.9, t * .6), wb = wave((p - f * b * 2.2) * 1.9 + 17., t * .6); return mix(wa, wb, abs(a * 2. - 1.)) * 1.25; }
// Streaks of foam that run with the current
// Foam drifts for a moment and is drawn out along the current. Nothing is turned to the current itself: far from the middle of the world the smallest bend would tear the pattern.
float streaks(vec2 p, vec2 f, float t) {
    float v = length(f); if (v < .05) return 0.; vec2 d = f / v; float r = t * .4 + texture(uPaint, p * .03).r, a = fract(r), b = fract(r + .5), x = 0., y = 0.;
    for (int k = 0; k < 4; k++) { vec2 o = d * (float(k) - 1.5) * .34; x += texture(uPaint, (p + o - f * a * 2.2) * .21).g; y += texture(uPaint, (p + o - f * b * 2.2) * .21 + .37).g; }
    return .16 + mix(x, y, abs(a * 2. - 1.)) * .25 * 1.05;
}
void main() {
    if (i.flag == 9) discard; // glass, drawn by itself
    vec3 rel = i.rel, wp = rel + uCam.xyz, rd = normalize(rel); float dist = length(rel), t = uCam.w; vec2 uv = gl_FragCoord.xy * uRes.zw; bool under = !gl_FrontFacing; float noise = ign(gl_FragCoord.xy);
    if (covered(rel, i.lod)) discard;
    if (i.flag == 8) { // falling water: long strands that speed up on the way down, torn into white by the drop
        bool sheet = i.mat.x > .5; vec2 q = sheet ? vec2(i.uv.x * 16., i.uv.y * 40.) : vec2(wp.x + wp.z, -wp.y); float v = t * 5.2, sp = sqrt(max(q.y, .3)) * 2.1; float a = texture(uPaint, vec2(q.x * .17, sp * .16 - v * .075)).b, b = texture(uPaint, vec2(q.x * .43 + .3, sp * .22 - v * .13)).r, c0 = texture(uPaint, vec2(q.x * .9, sp * .5 - v * .21)).g;
        if (uRings.z > .5) { // strands of the picture that suits the fall, faster the further they fell
            int k = clamp(i.layer, 0, 2); float d = sqrt(max(q.y, 0.) + 1.4) * 4.4, far = smoothstep(26., 90., dist), kx = k == 1 ? .42 : .24; a = b = 0.;
            vec2 u1 = vec2(q.x * kx, (d - t * 5.6) * .17), u2 = vec2(q.x * kx * 1.9 + .37, (d - t * 7.3) * .23), u3 = vec2(q.x * .6, (q.y * .5 - t * 2.1) * .55);
            float p1 = waterPic(k, u1).a, p2 = waterPic(k == 1 ? 1 : 0, u2).a, lip = smoothstep(2.6, .2, q.y), froth = waterPic(W_CREST, u3).a * lip, deep = sat(q.y * .045);
            float w0 = sat(p1 * .62 + p2 * .30 + p1 * p2 * .6 + froth * .50 + deep * .16), edge = sat(i.col.a), al = sheet ? smoothstep(.04, .55, edge * (.30 + w0 * 1.25)) * mix(k == 1 ? .34 : .46, 1., sat(w0 * 1.5 + far * .3)) : mix(.6, .96, w0);
            if (al < .02) discard; al *= smoothstep(.15, .6, dist);
            vec2 sl = waterSlope(k, u1) * 7. + waterSlope(k, u2) * 4.; vec3 side = normalize(cross(vec3(0, 1, 0), i.nor + vec3(1e-4, 0, 0))), Nf = normalize(i.nor + side * sl.x * .9 + vec3(0, sl.y * .5, 0)), H = normalize(uSun.xyz - rd);
            float s0 = shadowAt(rel, i.nor, 1., noise) * cloudShade(wp), lit = .62 + .38 * sat(dot(Nf, uSun.xyz) * .7 + .5);
            vec3 L = uSunCol.rgb * .46 * s0 * lit + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y + COOL * i.lt.z * i.lt.z + .01, c = mix(vec3(.16, .40, .46), vec3(.88, .95, .99), smoothstep(.12, .95, w0 + far * .06)) * L;
            c += uSunCol.rgb * s0 * (pow(sat(dot(Nf, H)), 60.) * .35 * (1. - far) + pow(sat(dot(rd, uSun.xyz)), 4.) * sat(uSun.w) * .2 * (1. - w0 * .5));
            o = vec4(air(c, rel, wp.y, i.lt.x, uv), al); return; }
        float white = smoothstep(.34, .66, a * .55 + b * .42 + c0 * .14 + sat(q.y * .05) * .16 + smoothstep(30., 200., dist) * .12), body = i.col.a; float al = sheet ? smoothstep(.08, .42, body * (.55 + .75 * (a * .5 + b * .5))) * mix(.60, .99, white) : mix(.62, .95, white); if (al < .02) discard; al *= smoothstep(.15, .6, abs(dist));
        vec3 L = uSunCol.rgb * .46 * shadowAt(rel, i.nor, 1., noise) * cloudShade(wp) + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y + COOL * i.lt.z * i.lt.z + .01; vec3 c = mix(vec3(.13, .40, .47), vec3(.88, .95, .99), white) * L; float back = pow(sat(dot(rd, uSun.xyz)), 4.) * sat(uSun.w) * .5; c += uSunCol.rgb * back * (1. - white * .5) * .4 * shadowAt(rel, i.nor, 1., noise);
        o = vec4(air(c, rel, wp.y, i.lt.x, uv), al); return; }
    vec2 flow = i.uv.x < .01 ? vec2(0) : (i.uv - 1.) * 5.; float speed = length(flow), run = smoothstep(.12, .6, speed), white = i.col.a;
    vec2 w = mix(wave(wp.xz, t), run > 0. ? carried(wp.xz, flow, t) * (1. + white * 1.6) : vec2(0), run) * mix(1., .25, sat(dist / 160.)); vec2 touch = vec2(0);
    if (uRings.z > .5) { float wind = sat(uWind.z), near = 1. - sat(dist / 150.); if (near > 0.) { vec2 wd = uWind.xy * t; w = w * .82 + near * (waterSlope(W_CALM, wp.xz * .061 + wd * .012) * 7. * (1. - wind * .5) + (waterSlope(W_WIND, wp.xz * .137 - wd * .031) * 1.7 + waterSlope(W_WIND, wp.zx * .31 + wd.yx * .047) * .8) * (.35 + wind) * (1. - run * .6)); }
        if (dist < 46.) { float k = smoothstep(46., 30., dist); if (uRings.x > .5) touch = rings(wp, t); float falls = uRings.y > .01 ? uRings.y * rainOn(wp, smoothstep(.7, .95, i.lt.x)) : 0.; if (falls > .01) touch += rainRings(wp.xz, t, falls) * smoothstep(0., .15, falls); touch = clamp(touch * k, -1.2, 1.2); w += touch; } }
    vec3 N = normalize(vec3(w.x * .34 + i.nor.x, 1., w.y * .34 + i.nor.z)); if (under) N = -N; float zb = textureLod(uDepthC, uv, 0.).r; float bd = zb > 0. ? length(relAt(uv, zb)) : 400.; float th = max(bd - dist, 0.);
    vec2 ru = uv + w * .035 * sat(th * .5) / (1. + dist * .03); float z2 = textureLod(uDepthC, ru, 0.).r, d2 = z2 > 0. ? length(relAt(ru, z2)) : 400.; if (d2 < dist) { ru = uv; d2 = bd; } th = max(d2 - dist, 0.); vec3 bed = textureLod(uScene, ru, 0.).rgb;
    if (uWaterLook > 0 && !under && dist < 160. && z2 > 0.) { vec3 bp = relAt(ru, z2) + uCam.xyz; float dp = wp.y - bp.y; if (dp > .02 && uRings.z > .5) bed *= 1. + caustics(bp.xz, dp, t) * 1.5 * cloudShade(wp) * sat(uSun.w) * smoothstep(160., 90., dist); else if (dp > .02) { float a = textureLod(uPaint, bp.xz * .09 + t * .018, 0.).g, b = textureLod(uPaint, bp.xz * .11 - t * .015 + .4, 0.).g; bed *= 1. + smoothstep(.10, .0, min(a, b) + .02) * exp(-dp * .20) * smoothstep(0., .5, dp) * .9 * cloudShade(wp) * sat(uSun.w); } }
    if (under) { vec3 c = mix(bed, vec3(.10, .50, .62) * (uSun.w * .8 + .1), .35); o = vec4(haze(c, rel, wp.y, 1.), 1.); return; }
    float sh = shadowAt(rel, vec3(0, 1, 0), 1.5, noise) * cloudShade(wp); vec3 L = uSunCol.rgb * sh * .42 + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y * .6 + COOL * i.lt.z * i.lt.z * .8 + .006; vec3 eat = vec3(.34, .085, .06), hue = mix(vec3(.035, .30, .36), vec3(.012, .12, .24), sat(th * .07));
    if (uMap.w > .5) { vec2 mu = (wp.xz - uMap.xy) * uMap.z; vec3 k = textureLod(uTint, mu, 0.).rgb * smoothstep(0., .08, min(min(mu.x, mu.y), min(1. - mu.x, 1. - mu.y)));
        eat = mix(mix(mix(eat, vec3(.27, .052, .050), k.r), vec3(.26, .24, .46), k.g), vec3(.36, .13, .10), k.b); hue = mix(mix(mix(hue, mix(vec3(.05, .44, .46), vec3(.015, .22, .36), sat(th * .06)), k.r), vec3(.105, .135, .055), k.g), vec3(.20, .40, .44), k.b); }
    vec3 ab = exp(-th * eat), body = hue * L; vec3 c = bed * ab + body * (1. - ab);
    vec3 r = reflect(rd, N); r.y = abs(r.y); vec3 sky = atmos(r) * max(i.lt.x, .04); float F = .03 + .80 * pow(1. - sat(dot(N, -rd)), 4.6);
    vec3 refl = sky; bool got = false; // reflections: screen first, then the ray-traced world, then sky
    { float st = max(dist * .06, .5), q = st * (.4 + noise); for (int k = 0; k < (uWaterLook > 1 ? 22 : uWaterLook * 14); k++) { vec3 s = rel + r * q; vec4 c4 = uVPn * vec4(s, 1.); if (c4.w <= 0.) break; vec2 su = c4.xy / c4.w * .5 + .5; if (any(lessThan(su, vec2(0))) || any(greaterThan(su, vec2(1)))) break; float zs = textureLod(uDepthC, su, 0.).r, zc = c4.z / c4.w; if (zs > zc && zs > 0.) { float a = length(relAt(su, zs)), b = length(s); if (b - a < st * 2.2 + 1.) { float e = smoothstep(0., .1, min(min(su.x, 1. - su.x), min(su.y, 1. - su.y))); refl = mix(refl, textureLod(uScene, su, 0.).rgb, e); got = e > .5; } break; } st *= 1.22; q += st; } }
    if (uWaterLook > 1 && !got && uOpt.z > .5 && dist < 100.) { vec3 q = rel + uCamF.xyz + vec3(0, .15, 0); Hit h = trace(q, r, 100., 80, noise); if (h.hit) { vec3 hr = r * h.t + rel; refl = haze(hitLight(q + r * h.t, h.n, h.id, noise), hr, hr.y + uCam.y, i.lt.x); } }
    c = mix(c, refl, sat(F)); vec3 H = normalize(uSun.xyz - rd); float sp = pow(sat(dot(normalize(vec3(w.x * .8, 1., w.y * .8)), H)), 340.); c += uSunCol.rgb * (uRings.z > .5 ? smoothstep(.15, .9, sp) * 1.1 : smoothstep(.2, .6, sp) * 1.6) * sh;
    // painted foam: rings that lap at the shore and flecks on open water
    float shore = th * (uFogR.w > .5 ? 1. : abs(rd.y)); /* walls of blocks drop straight down: only a thin line of foam runs along them */ float cells = texture(uPaint, wp.xz * .16 + w * .05).g, line = sin(shore * 7. - t * 1.7 + cells * 7.) * .5 + .5; float foam; if (uRings.z > .5 && dist < 110.) { // lace that the waves push up the shore and pull back
        float beat = sin(t * .9 + texture(uPaint, wp.xz * .021).r * 9.), reach = .62 + .22 * beat; vec2 q = wp.xz + w * .10 + vec2(beat, -beat) * .05; float lace = waterPic(W_LACE, q * .33).a, lace2 = waterPic(W_LACE, q.yx * .71 + .4).a; foam = smoothstep(reach, reach * .25, shore) * (lace * .95 + lace2 * .45 * smoothstep(.4, .1, shore)) + smoothstep(.10, .02, shore) * .55;
    } else foam = smoothstep(.55, .0, shore) * smoothstep(.35, .6, line * .7 + (1. - cells) * .45) + smoothstep(.16, .05, shore);
    foam += smoothstep(.055, .015, cells) * smoothstep(.62, .75, texture(uPaint, wp.xz * .013 + t * .004).r) * .35 * exp(-dist * .012); foam *= 1. - run * .65; if (uWaterLook > 0) { float k = streaks(wp.xz, flow, t); foam += run * (smoothstep(.62, .80, k + white * .42) * (.25 + .75 * white) + smoothstep(.50, .74, k + smoothstep(.5, .06, shore) * .22) * smoothstep(.7, .1, shore) * .6); if (white > .12 && uRings.z > .5) { vec2 f = flow * .35; float a = fract(t * .5), b = fract(t * .5 + .5), m = abs(a * 2. - 1.); vec2 p = wp.xz * .29; float pl = mix(waterPic(W_PLUNGE, p - f * a).a, waterPic(W_PLUNGE, p - f * b + .47).a, m), cr = mix(waterPic(W_CREST, p * 1.9 - f * a * 1.9).a, waterPic(W_CREST, p * 1.9 - f * b * 1.9 + .31).a, m); foam += smoothstep(.12, .85, white) * (pl * 1.1 + cr * .5) + smoothstep(.72, 1., white) * .25; } else if (white > .3) { float bub = texture(uPaint, wp.xz * .33 + vec2(t * .09, -t * .07)).g * .6 + texture(uPaint, wp.xz * .61 - vec2(t * .12, t * .05)).b * .5; foam += smoothstep(1.05, .55, bub + (1. - white) * .9) * .9; } } c = mix(c, vec3(.93, .98, 1.) * (L * 1.25 + .02), sat(foam) * .85);
    c += L * .55 * sat(dot(touch, normalize(uSun.xz + 1e-4)) * 1.4); // rings catch the light
    vec2 q = rel.xz - uPl.xz; float e = length(q); if (uRings.z < .5 && e < 3. && abs(rel.y - uPl.y) < 1.8) c += L * .5 * smoothstep(.86, 1., sin(e * 9. - t * 7.)) * smoothstep(3., .4, e);
    o = vec4(air(c, rel, wp.y, i.lt.x, uv), 1.);
}
