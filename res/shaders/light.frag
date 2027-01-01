#include "common.glsl"
#include "tex.glsl"
#include "sky.glsl"
#include "lighting.glsl"
#include "trace.glsl"
#include "shine.glsl"
#include "ripple.glsl"
uniform int uStained; // sunlight takes the colour of the glass it falls through
in vec2 uv; layout(location = 0) out vec4 o;
vec3 skyFull(vec3 rd) {
    vec3 c = atmos(rd); float s = dot(rd, uSunR.xyz); { float q = sat((1. - s) / 6.2e-5 * .5); if (rd.y > -.01) c += mix(uSunCol.rgb / max(max(uSunCol.r, uSunCol.g), .2), vec3(1), .25) * 26. * smoothstep(1., .82, q) * (1. - .5 * q) * sat(uSunR.y * 10. + .5) * step(uSun.y * uSunR.y, 9.); } if (uFogR.z > 0. && rd.y > .02) { vec2 q = rd.xz / (rd.y + .10); q = mat2(.8, .6, -.6, .8) * q + uCam.w * .0009; float a = textureLod(uPaint, q * vec2(.055, .21), 0.).r, b = textureLod(uPaint, q * vec2(.17, .73) + a * .12, 0.).r, k = smoothstep(.52, 1.0, a * .62 + b * .46) * uFogR.z * smoothstep(.02, .22, rd.y); c = mix(c, uSunCol.rgb * (.24 + .9 * pow(sat(s), 24.)) + uAmb.rgb * .62, k * .42); } float m = dot(rd, -uSunR.xyz);
    if (uSunR.w > .01 && rd.y > -.05) { vec3 d = rd; vec2 q = d.xz / (1. + abs(d.y)) * 130.; vec2 g = floor(q); vec2 f = fract(q) - .5; float h = hash12(g); vec2 of = (vec2(hash12(g + 7.), hash12(g + 13.)) - .5) * .6; float st = smoothstep(.10 * (.4 + h), .0, length(f - of)) * step(.86, h) * (.6 + .4 * sin(uCam.w * (1. + h * 3.) + h * 40.)); float milky = textureLod(uPaint, vec2(d.x * .5 + d.z * .2, d.y * .3 + d.z * .4), 0.).r; c += (st * mix(vec3(.7, .85, 1.), vec3(1., .85, .7), hash12(g + 3.)) * 1.3 + vec3(.10, .10, .22) * smoothstep(.45, .8, milky) * smoothstep(.7, .1, abs(d.x + d.z * .5)) * .35) * uSunR.w * sat(rd.y * 5. + .2);
        float disc = smoothstep(.9990, .9992, m); vec3 mr = normalize(cross(-uSunR.xyz, vec3(0, 1, 0))), mu = cross(mr, -uSunR.xyz); vec2 mq = vec2(dot(rd, mr), dot(rd, mu)) * 24.; float cr = textureLod(uPaint, mq * .23 + .3, 0.).r; c += (disc * mix(1.1, 1.9, smoothstep(.35, .6, cr)) * vec3(.85, .93, 1.) + pow(max(m, 0.), 220.) * .18 * vec3(.5, .65, 1.)) * uSunR.w; }
    return c;
}
vec3 reflectScene(vec3 rel, vec3 N, vec3 r, float sky, float noise) { // ray-traced reflection of the voxel world
    vec3 f = atmos(r) * max(sat(sky * 1.3), .05); if (uOpt.z > .5 && length(rel) < 90.) { vec3 q = rel + uCamF.xyz + N * .22; Hit h = trace(q, r, 90., 72, noise); if (h.hit) { vec3 hr = r * h.t + rel; f = haze(hitLight(q + r * h.t, h.n, h.id, noise), hr, hr.y + uCam.y, sky); } } return f;
}
// What a smooth surface shows: the picture of the last moment where the way leads past something visible, then the world by ray tracing, then the sky
vec3 mirrored(vec3 rel, vec3 N, vec3 r, float dist, float sky, float noise) {
    float got = 0.; vec3 c = vec3(0);
    if (uWet.w > .5) { float st = max(dist * .05, .3), q = st * (.4 + noise); for (int k = 0; k < 18; k++) { vec3 s = rel + N * .03 + r * q; vec4 p = uVPn * vec4(s, 1.); if (p.w <= 0.) break; vec2 u = p.xy / p.w * .5 + .5; if (any(lessThan(u, vec2(0))) || any(greaterThan(u, vec2(1)))) break; float zs = textureLod(uDepth, u, 0.).r;
        if (zs > p.z / p.w && zs > 0.) { vec3 h = relAt(u, zs); if (length(s) - length(h) < st * 2.2 + .3) { vec4 o = uPrev * vec4(h, 1.); vec2 v = o.xy / o.w * .5 + .5, e = min(v, 1. - v); if (o.w > 0. && min(e.x, e.y) > 0.) { c = min(textureLod(uScene, v, 0.).rgb, vec3(20)); got = smoothstep(0., .08, min(e.x, e.y)); if (any(isnan(c))) got = 0.; } } break; } q += st; st *= 1.3; } }
    return got > .99 ? c : mix(uWet.w > 1.5 ? reflectScene(rel, N, r, sky, noise) : atmos(vec3(r.x, abs(r.y), r.z)) * max(sat(sky * 1.3), .05), c, got);
}
void main() {
    ivec2 p = ivec2(gl_FragCoord.xy); float z = texelFetch(uDepth, p, 0).r; vec3 rd = dirAt(uv); vec4 cl = textureLod(uCloud, uv, 0.); 
    if (z <= 0.) { vec3 c = skyFull(rd) * cl.a + cl.rgb;
        // a curtain of rain hangs below its clouds, darker than the air around it; whoever stands in it sees no edge
        float shaft=0.,here=frontAt(uCam.xz).y; if(wxGrid.z>.5&&rd.y<.45) for(int k=0;k<3;k++) { float far=k==0?380.:k==1?640.:960.; vec2 at=uCam.xz+rd.xz*far;
            float rain=frontAt(at).y; shaft=max(shaft,rain*(1.-.8*here)*(1.-smoothstep(.35,1.,rd.y*far/(uWater.z-uCam.y+40.)))*smoothstep(.2,.7,textureLod(uPaint,(at+stormDrift())*.0012,2.).r+.25*rain)); }
        c=mix(c,fogColor(rd)*.72,sat(shaft)*.8); float in_ = uFog.y; c = mix(c, vec3(.010, .016, .028), in_ * .6); if (uFog.z > .5) c = vec3(.02, .16, .24) * (uSun.w * .9 + .1); else { vec4 f = textureLod(uFogVol, vec3(uv, 1.), 0.); c = c * f.a + f.rgb; } o = vec4(min(c, vec3(60.)), 1.); return; }
    vec4 g0 = texelFetch(uG0, p, 0), g1 = texelFetch(uG1, p, 0), g2 = texelFetch(uG2, p, 0); int mat = int(g0.a * 255. + .5); vec3 rel = relAt(uv, z), wp = rel + uCam.xyz, V = -rd, N = octD(g1.xy), alb = lin(g0.rgb * g0.rgb); vec4 g3 = texelFetch(uG3, p, 0); bool lab = g3.a > .5; int fq = int(g3.r * 255. + .5); bool metal = lab && fq >= 230; vec3 dif = metal ? alb * .04 : alb; float thin = lab ? labThin(g3.g) : 0.; float dist = length(rel), glow = g1.z, noise = ign(gl_FragCoord.xy); float ao = mix(1., textureLod(uAO, uv, 0.).r, uOpt.w) * g1.w;
    float ndl = dot(N, uSun.xyz), vis = 0.; if (ndl > -.30 || mat == M_FOLIAGE) { bool own = uCamF.w > 0. && z > uCamF.w && (mat == M_BODY || mat == M_SKIN); vis = shadowAt(own ? rel + uSun.xyz * .40 : rel, N, mat == M_FOLIAGE ? 1.5 : 1., noise) * cloudShade(wp); if (dist > 420.) vis *= smoothstep(.02, .3, g2.x); }
    // half-resolution ray results, picked from samples on this same surface
    vec4 gi = vec4(0); float rs = 0., gw = 0.; bool rt = uOpt.x + uOpt.y > .5 && dist < uRT.w; if (rt) { ivec2 S = textureSize(uGI, 0); vec2 q = uv * vec2(S) - .5; ivec2 b = ivec2(floor(q)); vec2 f = q - vec2(b); float vd = (uVPn * vec4(rel, 1.)).w; for (int k = 0; k < 4; k++) { ivec2 t = clamp(b + ivec2(k & 1, k >> 1), ivec2(0), S - 1); vec4 v = texelFetch(uGI, t, 0); if (v.a <= 0.) continue; float w = ((k & 1) == 1 ? f.x : 1. - f.x) * ((k >> 1) == 1 ? f.y : 1. - f.y) + .02; w *= exp(-abs(v.a - vd) / (vd * .03 + .05) * 2.) * pow(sat(dot(octD(textureLod(uG1, (vec2(t) + .5) / vec2(S), 0.).xy), N)) + .01, 8.) + 1e-5; gi += v * w; rs += texelFetch(uRTS, t, 0).r * w; gw += w; } if (gw > 0.) { gi /= gw; rs /= gw; } else rt = false; }
    float rf = rt ? smoothstep(uRT.w, uRT.w * .75, dist) : 0.; if (uOpt.y > .5) vis *= mix(1., rs, rf);
    bool skin = mat == M_SKIN, body = mat == M_BODY || skin; float d = skin ? smoothstep(-.22, .34, ndl) * .84 + smoothstep(.30, .75, ndl) * .16 : mat == M_FOLIAGE ? mix(toon(ndl), smoothstep(-.4, .7, ndl), .45) : body ? smoothstep(-.02, .06, ndl) * .8 + smoothstep(.45, .5, ndl) * .2 : toon(ndl); vec3 sun = uSunCol.rgb * d * vis; if (uStained > 0 && d * vis > .01 && dist < 90. && uSun.y > .04) sun *= mix(through(rel + uCamF.xyz + N * .06, uSun.xyz, 56., 72, 1.5 + dist * .05), vec3(1), smoothstep(60., 90., dist)); float sky = g2.x * sqrt(g2.x);
    if (body) ao = mix(ao, 1., .45); vec3 hemi = mix(uGnd.rgb, uAmb.rgb, smoothstep(-1., .8, N.y)) * sky * ao, warm = WARM * (g2.y * g2.y * 1.5 + pow(g2.y, 6.) * 1.2), cool = COOL * (g2.z * g2.z * 1.15); vec3 amb = hemi + (warm + cool) * mix(1., ao, .6);
    if (uOpt.x > .5 && rf > 0.) { vec3 r = gi.rgb * mix(1., ao, .55) + (warm + cool) * .30 * ao + hemi * .12; amb = mix(amb, r, rf); }
    /* under trees: light that comes through and between the leaves, never in caves, never in the open */ amb += mix(uGnd.rgb, uAmb.rgb, .55) * vec3(.92, 1.06, .88) * smoothstep(.05, .45, g2.x) * mix(1., ao, .45) * ((1. - g2.x) * (mat == M_FOLIAGE ? 1.35 : .95) + (1. - vis) * .20);
    // light the player carries
    vec3 hv = uHeldP.xyz - rel; float hd = length(hv); if (uHeld.w > 0. && hd < uHeld.w) { float a = 1. - hd / uHeld.w; amb += uHeld.rgb * a * a * (toon(dot(N, hv / max(hd, .01))) * .75 + .25) * ao; }
    for (int i = 0; i < int(uHeldP.w); i++) { vec4 q = uGlowL[i * 2]; vec3 v = q.xyz - rel; float l2 = dot(v, v); if (l2 < q.w * q.w) { float l = sqrt(l2), a = 1. - l / q.w; amb += uGlowL[i * 2 + 1].rgb * a * a * (toon(dot(N, v / max(l, .01))) * .75 + .25) * ao; } }
    if (body) amb += hemi * .22 + (uAmb.rgb * .16 + uGnd.rgb * .10) * sky; if (skin) amb += (uSunCol.rgb * .045 + uAmb.rgb * .08) * sky * vec3(1.1, .92, .86); amb += vec3(.0045, .0065, .012) * ao; vec3 c = dif * (sun + amb);
    /* ice, snow, wax and flesh let light wander past the shade line and through */ if (thin > 0. && mat != M_FOLIAGE) c += dif * uSunCol.rgb * vis * thin * (.34 * smoothstep(-.45, .15, ndl) * (1. - smoothstep(.1, .6, ndl)) + .30 * pow(sat(dot(rd, uSun.xyz)), 4.)) + dif * amb * thin * .14;
    if (skin) { /* porcelain clay: light bleeds warmly through the shade line and a soft satin sheen lies on top */ float edge = smoothstep(-.30, .02, ndl) * smoothstep(.42, .06, ndl); c += alb * vec3(.62, .16, .09) * uSunCol.rgb * edge * vis * .42; float ho = pow(sat(dot(N, normalize(uSun.xyz + V))), 22.); c += uSunCol.rgb * vis * ho * .055 + uAmb.rgb * sky * ao * pow(sat(dot(N, normalize(vec3(0, 1, 0) + V))), 14.) * .10; }
    if (mat == M_FOLIAGE) { float t = pow(sat(dot(rd, uSun.xyz)), 3.) * .9 + .10; c += alb * vec3(1.12, 1.10, .72) * uSunCol.rgb * t * vis * .40; }
    float fr = pow(1. - sat(dot(N, V)), 4.); if (mat != M_GLOW && !metal) c += (uAmb.rgb * .30 * sky + uSunCol.rgb * vis * sat(ndl + .35) * .16) * smoothstep(.25, .55, fr) * (body ? 1.5 : mat == M_FOLIAGE ? .25 : .55) * ao * (alb * .7 + .3);
    /* shine: rough things only get a wide soft light, smooth ones a sharp one and a picture of what is around them */
    if (lab) {
        float s = g2.a, rough = clamp(1. - s, .05, 1.), a = max(rough * rough, .006), nv = sat(dot(N, V)); vec3 F0 = labF0(fq, alb), E = shineAll(F0, rough, nv), env = amb; float m = smoothstep(.42, .78, s) * smoothstep(260., 200., dist);
        if (m * max(E.r, max(E.g, E.b)) > .012) { vec3 r = reflect(rd, N); if (dot(r, octD(g1.xy)) < .0) r = reflect(r, N); env = mix(env, mirrored(rel, N, r, dist, g2.x, noise), m); }
        c += env * E * mix(ao, 1., m * .5) + min(ggx(N, V, uSun.xyz, F0, a), vec3(24)) * sun / max(d, .05) * step(.01, d);
        if (uHeld.w > 0. && hd < uHeld.w) { float k = 1. - hd / uHeld.w; c += uHeld.rgb * k * k * min(ggx(N, V, hv / max(hd, .01), F0, max(a, .02)), vec3(8)) * ao; }
        if (s > .25) for (int i = 0; i < int(uHeldP.w); i++) { vec4 q = uGlowL[i * 2]; vec3 v = q.xyz - rel; float l2 = dot(v, v); if (l2 < q.w * q.w) { float l = sqrt(l2), k = 1. - l / q.w; c += uGlowL[i * 2 + 1].rgb * k * k * min(ggx(N, V, v / max(l, .01), F0, max(a, .02)), vec3(8)) * ao; } }
    } else if (g2.a > .02 && dist < 220.) { float g = g2.a, m = smoothstep(.26, .42, g); vec3 H = normalize(uSun.xyz + V); float q = sat(dot(N, H)), sp = pow(q, mix(30., 260., g)); if (mat != M_GLOSS && mat != M_BLOCK && mat != M_GROUND) sp = smoothstep(.25, .45, sp) * .8 + sp * .2; if (m > 0.) { vec3 r = reflect(rd, N); float F = mix(.05, .75, g * g) + (1. - g * .6) * fr * .5; c = mix(c, reflectScene(rel, N, r, g2.x, noise) * mix(vec3(1), alb * 1.6, g), sat(F) * (.35 + .45 * g) * m); }
        c += uSunCol.rgb * vis * mix(pow(q, mix(6., 34., sat(g * 2.5))) * g * .85 * (alb * .5 + .5), vec3(sp * (.35 + g)), m) + uAmb.rgb * sky * ao * fr * g * (1. - m) * .9; }
    c += alb * glow * (mat == M_CRYSTAL ? 3.4 : mat == M_FOLIAGE ? 2.2 : 4.6) * (1. + .12 * sin(uCam.w * 1.6 + wp.x + wp.z));
    // gentle caustics on the lake bed
    if (uFog.z > .5 && wp.y < uWater.x && g2.x > .1 && uRings.z > .5) c += alb * uSunCol.rgb * caustics(wp.xz, uWater.x - wp.y, uCam.w) * vis * sat(N.y + .3) * 1.1;
    else if (uFog.z > .5 && wp.y < uWater.x && g2.x > .1) { float a = textureLod(uPaint, wp.xz * .09 + uCam.w * .018, 0.).g, b = textureLod(uPaint, wp.xz * .11 - uCam.w * .015 + .4, 0.).g; float k = smoothstep(.10, .0, min(a, b) + .02) * exp(-(uWater.x - wp.y) * .16); c += alb * uSunCol.rgb * k * vis * .8; }
    // thin ink line around characters and nearby silhouettes
    if (uPost.w > 0. && dist < 70.) { vec2 e = uRes.zw; float zz = 0.; float k = body ? 1. : .32; vec3 nn = vec3(0); for (int i = 0; i < 4; i++) { vec2 q = vec2(i < 2 ? (i * 2 - 1) : 0, i > 1 ? ((i - 2) * 2 - 1) : 0) * e; float a = textureLod(uDepth, uv + q, 0.).r; zz = max(zz, (z - a) / z); } float l = smoothstep(.05, .14, zz) * k * uPost.w * smoothstep(70., 20., dist); if (mat != M_FOLIAGE) c *= mix(vec3(1), vec3(.30, .26, .34), l); }
    c = air(c, rel, wp.y, g2.x, uv); if (uCam.y > uWater.z && wp.y < uWater.z) c = c * cl.a + cl.rgb; if (any(isnan(c))) c = vec3(0); o = vec4(min(c, vec3(40.)), 1.);
}
