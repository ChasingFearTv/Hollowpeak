// The shape of a head: sixty numbers from -1 to 1 (see hp.Person.HEAD) bend everything that belongs to it, so hair, beards, helmets and piercings follow by themselves.
// Measured in face units (see visage.glsl).
vec4 four(uint a, uint b, uint c, uint d, ivec4 k) { ivec4 v = ivec4(a >> k.x * 6, b >> k.y * 6, c >> k.z * 6, d >> k.w * 6) & 63; return vec4(((v + 32) & 63) - 32) / 31.; }
vec3 headShape(uvec4 h, uvec4 h2, uvec4 h3, vec3 q) {
    vec4 A = four(h.x, h.x, h.x, h.x, ivec4(0, 1, 2, 3)), B = four(h.x, h.y, h.y, h.y, ivec4(4, 0, 1, 2)), C = four(h.y, h.y, h.z, h.z, ivec4(3, 4, 0, 1)), D = four(h.z, h.z, h.z, h.w, ivec4(2, 3, 4, 0)), E = four(h.w, h.w, h.w, h.w, ivec4(1, 2, 3, 4)), G = four(h2.x, h2.x, h2.x, h2.x, ivec4(0, 1, 2, 3)), H = four(h2.x, h2.y, h2.y, h2.y, ivec4(4, 0, 1, 2)), I = four(h2.y, h2.y, h2.z, h2.z, ivec4(3, 4, 0, 1)), J = four(h2.z, h2.z, h2.z, h2.w, ivec4(2, 3, 4, 0)), K = four(h2.w, h2.w, h2.w, h2.w, ivec4(1, 2, 3, 4)); float ax = abs(q.x), s = q.x < 0. ? -1. : 1., in_ = min(ax, 1.05), fr = smoothstep(-.10, .60, q.z), side = smoothstep(-.95, .15, q.z), u = smoothstep(-1.80, -1.18, q.y); vec3 d = vec3(0);
    float wide = A.x, tall = A.y, fore = A.z, cheek = A.w, bones = B.x, jaw = B.y, angle = B.z, chin = B.w, point = C.x, nose = C.y, nlen = C.z, bridge = C.w, space = D.x, eyes = D.y, ears = D.z, size = D.w, g, line = E.x, noseY = E.y, mouthY = E.z, mouthW_ = E.w, lips = G.x, cheekY = G.y, chinY = G.z, chinZ = G.w;
    d.x += s * in_ * (.105 * wide - .045 * tall) * u; d.y -= (tall > 0. ? .205 : .110) * tall * smoothstep(-.02, -1.12, q.y) * u; d.y += .045 * tall * smoothstep(.2, 1., q.y);
    g = smoothstep(.22, .95, q.y); d.y += .125 * fore * g; d.z += .045 * fore * g * side;
    if (line != 0.) { /* the hairline slides along the skull, skin and hair together, between the brows and the crown */
        vec2 r = vec2(q.z, q.y - .36); float t = atan(r.y, r.x), m = .175 * line * smoothstep(.17, .56, t) * smoothstep(1.52, .80, t) * smoothstep(1.08, .55, ax), c = cos(m), e = sin(m); d.z += r.x * c - r.y * e - r.x; d.y += r.x * e + r.y * c - r.y; }
    d.y += .070 * cheekY * gs(vec2(ax - .60, q.y + .26), vec2(.28, .24)) * fr; float cy = .10 * cheekY;
    g = gs(vec2(ax - .60, q.y + .38 - cy), vec2(.30, .30)) * fr; d.x += s * (cheek > 0. ? .105 : .125) * cheek * g; d.z += (cheek > 0. ? .070 : .085) * cheek * g; d.y -= .03 * max(cheek, 0.) * g;
    g = gs(vec2(ax - .74, q.y + .17 - cy), vec2(.27, .16)) * fr; d.x += s * .075 * bones * g; d.z += .050 * bones * g; d.y += .025 * bones * g;
    g = exp(-pow((q.y + .84) / .36, 2.)) * side * u; d.x += s * in_ * .185 * jaw * g;
    g = gs(vec2(ax - .60, q.y + .95), vec2(.25, .23)) * smoothstep(-.7, .0, q.z); d.x += s * .090 * angle * g; d.y -= .055 * angle * g;
    g = gs(vec2(ax, q.y + 1.05), vec2(.38, .25)) * fr; d.y -= .075 * chin * g; d.z += .076 * chin * g;
    g = clamp((-.22 - q.y) / .92, 0., 1.); g = g * g * (1.6 - .6 * g) * fr * u; d.x -= s * in_ * (point > 0. ? .36 : .22) * point * g; d.y -= .060 * max(point, 0.) * gs(vec2(ax, q.y + 1.08), vec2(.20, .20)) * fr;
    float tip = smoothstep(1.02, 1.14, q.z); g = gs(vec2(ax, q.y + .17), vec2(.17, .16)); d.x += q.x * .32 * nose * g; d.z += max(q.z - 1.12, 0.) * .60 * nose * g; g = gs(vec2(ax, q.y + .20), vec2(.15, .14)); d.y -= .085 * nlen * g; d.z += .015 * nlen * g; d.z += .070 * bridge * gs(vec2(ax, q.y - .03), vec2(.085, .19)) + .025 * bridge * gs(vec2(ax, q.y - .30), vec2(.12, .12));
    g = gs(vec2(ax - .53, q.y - .30), vec2(.42, .38)) * fr; d.x += s * .055 * space * g * smoothstep(.0, .30, ax); d.y += .090 * eyes * g;
    d.y += .072 * noseY * gs(vec2(ax, q.y + .13), vec2(.21, .22)) * fr;
    vec2 mp = vec2(ax, q.y + .545); d.y += .078 * mouthY * gs(mp, vec2(.36, .18)) * fr; d.x += q.x * .28 * mouthW_ * gs(mp, vec2(.42, .18)) * fr; g = gs(mp, vec2(.34, .13)) * fr; d.y += (q.y + .545) * .50 * lips * g; d.z += .030 * lips * g;
    g = gs(vec2(ax, q.y + 1.03), vec2(.40, .27)) * fr; d.y += .078 * chinY * g; d.z += .097 * chinZ * g;
    g = smoothstep(.96, 1.10, ax) * smoothstep(-1.1, -.6, q.y); d += (q - vec3(s * .97, .0, -.05)) * (.34 * ears - .15) * g; d.x += s * .16 * K.z * g * smoothstep(.2, -.5, q.z); d.z += .10 * K.z * g * smoothstep(.2, -.5, q.z);
    // brows, eyes, nose and lips in detail
    float mid = smoothstep(0., .14, ax); vec2 ep = vec2(ax - .53, q.y - .27); g = gs(vec2(ax - .42, q.y - .58), vec2(.46, .15)) * fr; d.z += .085 * H.x * g; d.y -= .022 * max(H.x, 0.) * g; d.y += .075 * H.y * gs(vec2(ax - .48, q.y - .60), vec2(.44, .17)) * fr;
    float e4 = dot(ep / vec2(.42, .30), ep / vec2(.42, .30)); g = exp(-e4 * e4) * fr * mid; d.z += .080 * H.z * g; d.x += s * ep.x * .20 * H.w * g; d.y += ep.y * .24 * I.x * g;
    g = gs(vec2(ax - .55, q.y - .455), vec2(.30, .070)) * fr * mid; d.y += .045 * I.y * g; d.z -= .040 * I.y * g;
    g = gs(vec2(ax - .15, q.y + .22), vec2(.13, .12)) * smoothstep(.55, .85, q.z); d.x += s * .075 * I.z * g; g = gs(vec2(ax, q.y + .17), vec2(.15, .15)) * smoothstep(.95, 1.25, q.z); d.y += .085 * I.w * g; d.z += .012 * I.w * g;
    d.z += .055 * J.x * gs(vec2(ax, q.y - .10), vec2(.10, .15)) * fr; d.x += s * .050 * J.y * gs(vec2(ax - .10, q.y - .10), vec2(.10, .28)) * smoothstep(.5, .85, q.z);
    float lw = exp(-pow(ax / .36, 4.)) * fr, ly = q.y + .545; g = exp(-pow((ly - .055) / .055, 2.)) * lw; d.y += .038 * J.z * g; d.z += .032 * J.z * g; g = exp(-pow((ly + .070) / .070, 2.)) * lw; d.y -= .040 * J.w * g; d.z += .038 * J.w * g;
    d.y += .060 * K.x * gs(vec2(ax - .335, ly), vec2(.13, .13)) * fr; d.z += .080 * K.y * gs(mp, vec2(.38, .24)) * fr; d.x += s * .085 * K.w * gs(vec2(ax - .95, q.y - .70), vec2(.45, .42)) * smoothstep(-.6, .2, q.z);
    // the third part: corners of the eyes, folds, tip of the nose, bow of the lips, jaw, skull, ears and neck
    if (h3 != uvec4(0)) {
        vec4 L = four(h3.x, h3.x, h3.x, h3.x, ivec4(0, 1, 2, 3)), M = four(h3.x, h3.y, h3.y, h3.y, ivec4(4, 0, 1, 2)), N = four(h3.y, h3.y, h3.z, h3.z, ivec4(3, 4, 0, 1)), O = four(h3.z, h3.z, h3.z, h3.w, ivec4(2, 3, 4, 0)), P = four(h3.w, h3.w, h3.w, h3.w, ivec4(1, 2, 3, 4)); float mu = smoothstep(0., .10, ax);
        d.y += .060 * L.x * (gs(vec2(ax - .74, q.y - .60), vec2(.24, .15)) - gs(vec2(ax - .24, q.y - .55), vec2(.18, .13))) * fr; d.x += s * .050 * L.y * gs(vec2(ax - .24, q.y - .56), vec2(.20, .13)) * mu * fr;
        d.y += .050 * L.z * gs(vec2(ax - .31, q.y - .25), vec2(.11, .11)) * mu * fr; d.y += .055 * L.w * gs(vec2(ax - .76, q.y - .28), vec2(.13, .12)) * fr;
        d.z += .040 * M.x * gs(vec2(ax - .52, q.y - .09), vec2(.22, .065)) * fr; g = gs(vec2(ax - .66, q.y + .47), vec2(.17, .22)) * fr; d.x -= s * .070 * M.y * g; d.z -= .060 * M.y * g;
        g = gs(vec2(ax - .31 - .16 * smoothstep(-.12, -.56, q.y), q.y + .34), vec2(.055, .19)) * fr; d.z -= .034 * M.z * g; g = gs(vec2(ax, q.y + .455), vec2(.075, .05)) * fr; d.y -= .024 * M.w * g; d.y += .020 * M.w * gs(vec2(ax - .10, q.y + .465), vec2(.06, .05)) * fr;
        d.x += q.x * .55 * N.x * gs(vec2(ax, q.y + .17), vec2(.12, .10)) * smoothstep(1.0, 1.16, q.z); d.z += .075 * N.y * gs(vec2(ax, q.y + .17), vec2(.14, .13)) * smoothstep(.95, 1.2, q.z); d.y += .050 * N.z * gs(vec2(ax - .17, q.y + .24), vec2(.09, .09)) * smoothstep(.6, .85, q.z);
        g = gs(vec2(ax, q.y - .90), vec2(.75, .28)) * smoothstep(.2, .8, q.z); d.z += .110 * N.w * g; g = smoothstep(.15, -.75, q.z) * smoothstep(-.75, .1, q.y); d.z -= .130 * O.x * g; d.y += .150 * O.y * smoothstep(.45, 1.15, q.y) * smoothstep(.9, .1, q.z);
        g = gs(vec2(ax - .74, q.y + .72), vec2(.26, .24)) * smoothstep(-.6, .2, q.z); d.y += .100 * O.z * g; g = gs(vec2(ax, q.y + 1.12), vec2(.055, .13)) * fr; d.z -= .040 * max(O.w, 0.) * g; d.y += .018 * max(O.w, 0.) * g; d.x += s * .055 * min(O.w, 0.) * -gs(vec2(ax - .16, q.y + 1.08), vec2(.12, .14)) * fr;
        g = gs(vec2(ax * .8, q.y + 1.22), vec2(.40, .17)) * smoothstep(-.3, .35, q.z); d.y -= .095 * P.x * g; d.z += .040 * P.x * g; g = smoothstep(.96, 1.10, ax) * smoothstep(-1.1, -.6, q.y); d.y += .110 * P.y * g; g *= smoothstep(1.06, 1.45, ax); d.x += s * .20 * P.z * g; d.y += .10 * P.z * g;
        g = smoothstep(-1.10, -1.38, q.y) * smoothstep(-1.95, -1.70, q.y); d.xz += (q.xz - vec2(0, -.12)) * .17 * P.w * g;
    }
    d.xy = vec2(.30, .34) * tanh(d.xy / vec2(.30, .34)); // however many are pushed the same way, it stays a face
    d *= 1. - smoothstep(-1.15, -1.45, q.y) * smoothstep(.80, 1.15, length(q.xz + vec2(0, .12))); // the neck changes, shoulders and what lies on them stay
    d += (q - vec3(0, -1.35, -.12)) * .105 * size * smoothstep(-1.72, -.95, q.y); return q + d;
}
