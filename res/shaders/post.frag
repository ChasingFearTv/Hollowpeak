#include "common.glsl"
layout(binding = 0) uniform sampler2D uSrc; layout(binding = 1) uniform sampler2D uBloom; in vec2 uv; out vec4 o; uniform vec4 uFx; // hurt, fade, underwater, desaturate
void main() {
    vec2 u = uv, t = 1. / vec2(textureSize(uSrc, 0)); if (uFx.z > .5) u += vec2(sin(uv.y * 22. + uCam.w * 1.8), cos(uv.x * 18. + uCam.w * 1.5)) * .0017; vec3 c = textureLod(uSrc, u, 0.).rgb;
    if (uPost.z > 0.) { vec3 n = textureLod(uSrc, u - vec2(0, t.y), 0.).rgb, s = textureLod(uSrc, u + vec2(0, t.y), 0.).rgb, e = textureLod(uSrc, u + vec2(t.x, 0), 0.).rgb, w = textureLod(uSrc, u - vec2(t.x, 0), 0.).rgb; vec3 a = min(c, min(min(n, s), min(e, w))), b = max(c, max(max(n, s), max(e, w))); vec3 k = sqrt(sat(min(a, 2. - min(b, vec3(2.))) / max(b, 1e-3))) * -.19 * uPost.z; c = max((c + (n + s + e + w) * k) / (1. + 4. * k), 0.); }
    c += textureLod(uBloom, u, 0.).rgb * uPost.x; c *= uMisc.z; float l = luma(c); c = max(mix(vec3(l), c, uPost.y), 0.); // filmic curve per channel, eased toward luminance so bright colours stay clean
    vec3 x = c * .60; vec3 f = (x * (2.35 * x + .05)) / (x * (2.25 * x + .62) + .14); float m = luma(x), g = (m * (2.35 * m + .05)) / (m * (2.25 * m + .62) + .14); vec3 h = x * g / max(m, 1e-4); c = mix(f, min(h, vec3(1.)), .35); c = mix(c, vec3(luma(c)), uFx.w);
    vec2 q = uv - .5; float v = dot(q, q); c *= 1. - v * .34; c = mix(c, vec3(.55, .04, .03), sat(uFx.x * smoothstep(.08, .5, v))); c = pow(sat(c), vec3(1. / 2.2)); c += (hash12(gl_FragCoord.xy + fract(uCam.w) * 61.) - .5) / 255.; o = vec4((uFx.y < 0. ? mix(c, vec3(.90, .96, 1.), sat(-uFx.y)) : c * (1. - uFx.y)), 1.);
}
