#include "common.glsl"
#include "tex.glsl"
#include "sky.glsl"
#include "lighting.glsl"
#include "trace.glsl"
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
layout(location = 0) out vec4 o;
uniform int uWaterLook; // see Quality.water
vec2 wave(vec2 p, float t) { vec4 a = texture(uPaint, p * .021 + vec2(t * .011, t * .006)), b = texture(uPaint, p * .047 - vec2(t * .013, -t * .009)); return vec2(a.r + b.b * .6, a.b * .6 + b.r) - .82; }
// The same waves carried along by a current: two copies that drift and take turns, so the pattern never stretches
vec2 carried(vec2 p, vec2 f, float t) { float a = fract(t * .45), b = fract(t * .45 + .5), n = texture(uPaint, p * .03).r; a = fract(a + n); b = fract(b + n); vec2 wa = wave((p - f * a * 2.2) * 1.9, t * .6), wb = wave((p - f * b * 2.2) * 1.9 + 17., t * .6); return mix(wa, wb, abs(a * 2. - 1.)) * 1.25; }
// Streaks of foam that run with the current
float streaks(vec2 p, vec2 f, float t) { float v = length(f); if (v < .05) return 0.; vec2 d = f / v, q = vec2(dot(p, d), dot(p, vec2(-d.y, d.x))); q.y += (texture(uPaint, p * .05).r - .5) * 1.4; float a = texture(uPaint, vec2(q.x * .05 - t * v * .05, q.y * .28)).g, b = texture(uPaint, vec2(q.x * .11 - t * v * .13, q.y * .5 + .3)).b; return a * .55 + b * .55; }
void main() {
    if (i.flag == 9) discard; // glass, drawn by itself
    vec3 rel = i.rel, wp = rel + uCam.xyz, rd = normalize(rel); float dist = length(rel), t = uCam.w; vec2 uv = gl_FragCoord.xy * uRes.zw; bool under = !gl_FrontFacing; float noise = ign(gl_FragCoord.xy);
    if (covered(rel, i.lod)) discard;
    if (i.flag == 8) { // falling water: long strands that speed up on the way down, torn into white by the drop
        bool sheet = i.mat.x > .5; vec2 q = sheet ? vec2(i.uv.x * 16., i.uv.y * 40.) : vec2(wp.x + wp.z, -wp.y); float v = t * 5.2, sp = sqrt(max(q.y, .3)) * 2.1; float a = texture(uPaint, vec2(q.x * .17, sp * .16 - v * .075)).b, b = texture(uPaint, vec2(q.x * .43 + .3, sp * .22 - v * .13)).r, c0 = texture(uPaint, vec2(q.x * .9, sp * .5 - v * .21)).g;
        float white = smoothstep(.34, .66, a * .55 + b * .42 + c0 * .14 + sat(q.y * .05) * .16 + smoothstep(30., 200., dist) * .12), body = i.col.a; float al = sheet ? smoothstep(.08, .42, body * (.55 + .75 * (a * .5 + b * .5))) * mix(.60, .99, white) : mix(.62, .95, white); if (al < .02) discard; al *= smoothstep(.15, .6, abs(dist));
        vec3 L = uSunCol.rgb * .46 * shadowAt(rel, i.nor, 1., noise) * cloudShade(wp) + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y + COOL * i.lt.z * i.lt.z + .01; vec3 c = mix(vec3(.13, .40, .47), vec3(.88, .95, .99), white) * L; float back = pow(sat(dot(rd, uSun.xyz)), 4.) * sat(uSun.w) * .5; c += uSunCol.rgb * back * (1. - white * .5) * .4 * shadowAt(rel, i.nor, 1., noise);
        o = vec4(air(c, rel, wp.y, i.lt.x, uv), al); return; }
    vec2 flow = i.uv.x < .01 ? vec2(0) : (i.uv - 1.) * 5.; float speed = length(flow), run = smoothstep(.12, .6, speed), white = i.col.a;
    vec2 w = mix(wave(wp.xz, t), run > 0. ? carried(wp.xz, flow, t) * (1. + white * 1.6) : vec2(0), run) * mix(1., .25, sat(dist / 160.)); uint cover=surfaceAt(wp.xz);
    if(!under && (cover>>31)!=0u && abs(float(cover&1023u)-wp.y)<1.25){
        w*=1.+.27*length(wxDrift.zw);
        vec2 uvRain=wp.xz*2.2;
        vec2 cell=floor(uvRain);
        float seed=hash12(cell), age=fract(seed+t*1.9);
        vec2 r=fract(uvRain)-.5;float ring=length(r)-age*.47;
        float impulse=sin(ring*57.)*exp(-abs(ring)*22.)*(1.-age);
        w+=normalize(r+vec2(.0001))*impulse*step(seed,wxFall.x)*.46;
    }
    vec3 N = normalize(vec3(w.x * .34 + i.nor.x, 1., w.y * .34 + i.nor.z)); if (under) N = -N; float zb = textureLod(uDepthC, uv, 0.).r; float bd = zb > 0. ? length(relAt(uv, zb)) : 400.; float th = max(bd - dist, 0.);
    vec2 ru = uv + w * .035 * sat(th * .5) / (1. + dist * .03); float z2 = textureLod(uDepthC, ru, 0.).r, d2 = z2 > 0. ? length(relAt(ru, z2)) : 400.; if (d2 < dist) { ru = uv; d2 = bd; } th = max(d2 - dist, 0.); vec3 bed = textureLod(uScene, ru, 0.).rgb;
    if (uWaterLook > 0 && !under && dist < 160. && z2 > 0.) { vec3 bp = relAt(ru, z2) + uCam.xyz; float dp = wp.y - bp.y; if (dp > .02) { float a = textureLod(uPaint, bp.xz * .09 + t * .018, 0.).g, b = textureLod(uPaint, bp.xz * .11 - t * .015 + .4, 0.).g; bed *= 1. + smoothstep(.10, .0, min(a, b) + .02) * exp(-dp * .20) * smoothstep(0., .5, dp) * .9 * cloudShade(wp) * sat(uSun.w); } }
    if (under) { vec3 c = mix(bed, vec3(.10, .50, .62) * (uSun.w * .8 + .1), .35); o = vec4(haze(c, rel, wp.y, 1.), 1.); return; }
    float sh = shadowAt(rel, vec3(0, 1, 0), 1.5, noise) * cloudShade(wp); vec3 L = uSunCol.rgb * sh * .42 + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y * .6 + COOL * i.lt.z * i.lt.z * .8 + .006; vec3 ab = exp(-th * vec3(.34, .085, .06)), body = mix(vec3(.035, .30, .36), vec3(.012, .12, .24), sat(th * .07)) * L; vec3 c = bed * ab + body * (1. - ab);
    vec3 r = reflect(rd, N); r.y = abs(r.y); vec3 sky = atmos(r) * max(i.lt.x, .04); float F = .03 + .80 * pow(1. - sat(dot(N, -rd)), 4.6);
    vec3 refl = sky; bool got = false; // reflections: screen first, then the ray-traced world, then sky
    { float st = max(dist * .06, .5), q = st * (.4 + noise); for (int k = 0; k < (uWaterLook > 1 ? 22 : uWaterLook * 14); k++) { vec3 s = rel + r * q; vec4 c4 = uVPn * vec4(s, 1.); if (c4.w <= 0.) break; vec2 su = c4.xy / c4.w * .5 + .5; if (any(lessThan(su, vec2(0))) || any(greaterThan(su, vec2(1)))) break; float zs = textureLod(uDepthC, su, 0.).r, zc = c4.z / c4.w; if (zs > zc && zs > 0.) { float a = length(relAt(su, zs)), b = length(s); if (b - a < st * 2.2 + 1.) { float e = smoothstep(0., .1, min(min(su.x, 1. - su.x), min(su.y, 1. - su.y))); refl = mix(refl, textureLod(uScene, su, 0.).rgb, e); got = e > .5; } break; } st *= 1.22; q += st; } }
    if (uWaterLook > 1 && !got && uOpt.z > .5 && dist < 100.) { vec3 q = rel + uCamF.xyz + vec3(0, .15, 0); Hit h = trace(q, r, 100., 80, noise); if (h.hit) { vec3 hr = r * h.t + rel; refl = haze(hitLight(q + r * h.t, h.n, h.id, noise), hr, hr.y + uCam.y, i.lt.x); } }
    c = mix(c, refl, sat(F)); vec3 H = normalize(uSun.xyz - rd); float sp = pow(sat(dot(normalize(vec3(w.x * .8, 1., w.y * .8)), H)), 340.); c += uSunCol.rgb * smoothstep(.2, .6, sp) * sh * 1.6;
    // painted foam: rings that lap at the shore and flecks on open water
    float shore = th * (uFogR.w > .5 ? 1. : abs(rd.y)); /* walls of blocks drop straight down: only a thin line of foam runs along them */ float cells = texture(uPaint, wp.xz * .16 + w * .05).g, line = sin(shore * 7. - t * 1.7 + cells * 7.) * .5 + .5; float foam = smoothstep(.55, .0, shore) * smoothstep(.35, .6, line * .7 + (1. - cells) * .45) + smoothstep(.16, .05, shore); foam += smoothstep(.055, .015, cells) * smoothstep(.62, .75, texture(uPaint, wp.xz * .013 + t * .004).r) * .35 * exp(-dist * .012); foam *= 1. - run * .65; if (uWaterLook > 0) { float k = streaks(wp.xz, flow, t); foam += run * (smoothstep(.62, .80, k + white * .42) * (.25 + .75 * white) + smoothstep(.50, .74, k + smoothstep(.5, .06, shore) * .22) * smoothstep(.7, .1, shore) * .6); if (white > .3) { float bub = texture(uPaint, wp.xz * .33 + vec2(t * .09, -t * .07)).g * .6 + texture(uPaint, wp.xz * .61 - vec2(t * .12, t * .05)).b * .5; foam += smoothstep(1.05, .55, bub + (1. - white) * .9) * .9; } } c = mix(c, vec3(.93, .98, 1.) * (L * 1.25 + .02), sat(foam) * .85);
    vec2 q = rel.xz - uPl.xz; float e = length(q); if (e < 3. && abs(rel.y - uPl.y) < 1.8) c += L * .5 * smoothstep(.86, 1., sin(e * 9. - t * 7.)) * smoothstep(3., .4, e);
    o = vec4(air(c, rel, wp.y, i.lt.x, uv), 1.);
}
