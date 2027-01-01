// Light on LabPBR surfaces. Needs common.glsl.
float labThin(float inside) { int q = int(inside * 255. + .5); return q < 65 ? 0. : float(q - 64) / 191.; }
// What metals throw back straight on, by their number in the second channel of _s; 255 and the reserved ones take it from the picture.
vec3 labF0(int q, vec3 alb) {
    const vec3 M[8] = vec3[8](vec3(.56, .57, .58), vec3(1., .78, .34), vec3(.91, .92, .92), vec3(.55, .56, .55), vec3(.96, .64, .54), vec3(.63, .63, .64), vec3(.67, .64, .59), vec3(.97, .96, .92));
    if (q < 230) return vec3(float(q) / 255.);
    if (q > 237) return alb;
    return M[q - 230] * mix(vec3(1), alb / max(max(alb.r, max(alb.g, alb.b)), .02), .55) * mix(.30, 1., sat(sqrt(luma(alb)) * 1.25));
}
// GGX, with everything that depends on the angles; a is roughness squared
vec3 ggx(vec3 N, vec3 V, vec3 L, vec3 F0, float a) {
    float nl = sat(dot(N, L)); if (nl <= 0.) return vec3(0); vec3 H = normalize(L + V); float nv = max(dot(N, V), .04), nh = sat(dot(N, H)), a2 = a * a, d = nh * nh * (a2 - 1.) + 1.;
    float k = a * .5, vis = .25 / ((nl * (1. - k) + k) * (nv * (1. - k) + k)); return (F0 + (1. - F0) * pow(1. - sat(dot(V, H)), 5.)) * (a2 / (d * d) * vis * nl);
}
// The same for light from everywhere (Karis)
vec3 shineAll(vec3 F0, float rough, float nv) {
    vec4 q = rough * vec4(-1., -.0275, -.572, .022) + vec4(1., .0425, 1.04, -.04); float a = min(q.x * q.x, exp2(-9.28 * nv)) * q.x + q.y; return F0 * (-1.04 * a + q.z) + 1.04 * a + q.w;
}
