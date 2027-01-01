// What moves on water: the pictures of calm and windy water, rings where somebody swims or something falls in, and rain. See Renderer.ripple.
layout(binding = 42) uniform sampler2DArray uWaters;  // colour and opacity, in the order of EFFECTS in hp/waterbeds.rs
layout(binding = 43) uniform sampler2DArray uWaterN;  // slope
layout(binding = 44) uniform sampler2D uTint;         // what the water holds: clear warm sea, brown of peat and leaves, flour of glaciers
layout(std430, binding = 13) readonly buffer Looks { uint look[1536]; vec4 ring[48]; }; // place and time, size
uniform vec4 uRings; // how many rings, rain, whether the pictures are there
const int W_SHEET = 0, W_THREADS = 1, W_CURTAIN = 2, W_CREST = 3, W_PLUNGE = 4, W_LACE = 5, W_RING = 8, W_NET = 9, W_CALM = 10, W_WIND = 11;
vec4 waterPic(int k, vec2 uv) { return texture(uWaters, vec3(uv, k)); }
vec2 waterSlope(int k, vec2 uv) { return texture(uWaterN, vec3(uv, k)).xy * 2. - 1.; }
// One ring of a radius around a place. The picture has its crest at .41 of its width.
vec2 ringSlope(vec2 d, float r) { vec2 q = d / (r * 2.44); return max(abs(q.x), abs(q.y)) < .5 ? textureLod(uWaterN, vec3(q + .5, W_RING), 1.).xy * 2. - 1. : vec2(0); }
vec2 rings(vec3 wp, float t) {
    vec2 s = vec2(0);
    for (int k = 0; k < int(uRings.x); k++) {
        vec4 p = ring[k * 2]; float a = t - p.w, size = ring[k * 2 + 1].x, life = 1.6 + size; vec2 d = wp.xz - p.xz;
        if (a < 0. || a > life || abs(wp.y - p.y) > 1.2 || dot(d, d) > 40.) continue;
        s += ringSlope(d, .18 + a * (.75 + .5 * size)) * size * smoothstep(0., .12, a) * pow(1. - a / life, 1.6) * 6.;
    }
    return s;
}
// Rain: in every square a drop falls again and again, never at the same spot
vec2 rainRings(vec2 p, float t, float rain) {
    vec2 s = vec2(0);
    for (int k = 0; k < 3; k++) {
        vec2 q = p * (1.3 + .5 * k) + vec2(7.3, 3.1) * k, c = floor(q); float h = hash12(c + 31. * k), u = t * (.9 + .3 * h) + h * 9., n = floor(u), a = u - n;
        if (hash12(c + n * 1.7) > rain * .9 + .1) continue;
        vec2 o = vec2(hash12(c + n * 3.1 + 5.), hash12(c - n * 2.3 + 11.)) * .4 + .3;
        s += ringSlope(q - c - o, .02 + a * .24) * (1. - a) * (1. - a) * 3.;
    }
    return s;
}
// Light gathered by the waves on what lies deep below them
float caustics(vec2 p, float deep, float t) {
    float l = log2(1. + deep * .9); vec2 w = vec2(sin(t * .7 + p.y * .9), cos(t * .6 + p.x * .8)) * .035;
    float a = textureLod(uWaters, vec3(p * .17 + w + t * vec2(.011, .007), W_NET), l).a, b = textureLod(uWaters, vec3(p.yx * .23 - w - t * vec2(.009, .013), W_NET), l).a;
    return (a * .7 + b * .55 + a * b * 1.5) * smoothstep(0., .5, deep) * exp(-deep * .19);
}
