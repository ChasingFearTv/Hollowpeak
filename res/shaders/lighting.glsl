// Needs common, tex, sky.
float cloudShade(vec3 wp) { if (uSun.y < .05) return 1.; vec2 p = wp.xz + uSun.xz / max(uSun.y, .18) * (uWater.z - wp.y); return mix(1., textureLod(uCloudSh, (p + uCam.w * vec2(2., 1.) * 8192. / 3600.) / 8192., 0.).r, uFogR.y); }
float shadowAt(vec3 rel, vec3 N, float soft, float noise) {
    for (int i = 0; i < 4; i++) {
        vec3 q = (uSh[i] * vec4(rel, 1.)).xyz; if (any(lessThan(q.xy, vec2(.015))) || any(greaterThan(q.xy, vec2(.985)))) continue;
        float texel = 2. / (uSh[i][0][0] * uSh[i][0][0] + uSh[i][1][0] * uSh[i][1][0] + uSh[i][2][0] * uSh[i][2][0]); texel = sqrt(texel / 2.) / textureSize(uShadow, 0).x;
        q = (uSh[i] * vec4(rel + N * texel * (1.6 + soft), 1.)).xyz; float s = 0.; int n = i < 2 ? 10 : 5; float r = (i == 0 ? 2.6 : i == 1 ? 1.5 : 1.1) * soft / textureSize(uShadow, 0).x, a0 = noise * TAU;
        for (int k = 0; k < n; k++) { float a = a0 + float(k) * 2.3999632, m = sqrt((float(k) + .5) / float(n)); s += texture(uShadow, vec4(q.xy + vec2(cos(a), sin(a)) * m * r, float(i), q.z - .00035 * float(i + 1))); } return s / float(n);
    } return 1.;
}
// two soft-edged steps: the cel-shaded look
float toon(float ndl) { return smoothstep(-.03, .11, ndl) * .70 + smoothstep(.34, .50, ndl) * .30; }
const vec3 WARM = vec3(1.28, .94, .62), COOL = vec3(.28, .86, 1.15);
