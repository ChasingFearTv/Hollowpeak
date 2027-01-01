// Materials in the LabPBR form, see labpbr.rs: uTex has colour and opacity, the others follow here. Every material lies here once at 256 pixels; the ones close to the eye have a place among
// the large ones as well, which fades in when it is ready. Needs common.glsl and uTex.
layout(binding = 29) uniform sampler2DArray uSlope; // slope across and up
layout(binding = 35) uniform sampler2DArray uDeep;  // occlusion, height
layout(binding = 36) uniform sampler2DArray uSpec;  // smoothness, reflectance or metal, porosity or light inside, glow
layout(binding = 37) uniform sampler2DArray uTexH;
layout(binding = 38) uniform sampler2DArray uSlopeH;
layout(binding = 39) uniform sampler2DArray uDeepH;
layout(binding = 40) uniform sampler2DArray uSpecH;
// 0 how each block texture behaves, 256 colours of natural ground (Renderer.looks); 512 where each material lies, 1024 its mean colour
layout(std430, binding = 13) readonly buffer Looks { uint look[1536]; };
uint labRow(int m) { return look[512 + (m & 511)]; }
float labFade(uint r) { return (r & 255u) == 0u ? 0. : float(r >> 8 & 255u) / 255.; }
vec4 labColour(uint r, vec2 uv, vec2 gx, vec2 gy) {
    float k = labFade(r); vec4 c = k < 1. ? textureGrad(uTex, vec3(uv, float(r >> 16)), gx, gy) : vec4(0);
    return k > 0. ? mix(c, textureGrad(uTexH, vec3(uv, float(r & 255u) - 1.), gx, gy), k) : c;
}
// Slope across and down the picture, occlusion, height
vec4 labRelief(uint r, vec2 uv, vec2 gx, vec2 gy) {
    float k = labFade(r), b = float(r >> 16), h = float(r & 255u) - 1.; vec4 c = k < 1. ? vec4(textureGrad(uSlope, vec3(uv, b), gx, gy).rg, textureGrad(uDeep, vec3(uv, b), gx, gy).rg) : vec4(0);
    if (k > 0.) c = mix(c, vec4(textureGrad(uSlopeH, vec3(uv, h), gx, gy).rg, textureGrad(uDeepH, vec3(uv, h), gx, gy).rg), k);
    return vec4(c.x * 2. - 1., 1. - c.y * 2., c.zw);
}
float labHeight(uint r, vec2 uv, float lod) { // lod counts from the small copy
    return labFade(r) < .5 ? textureLod(uDeep, vec3(uv, float(r >> 16)), lod).g : textureLod(uDeepH, vec3(uv, float(r & 255u) - 1.), lod + log2(float(textureSize(uDeepH, 0).x) / 256.)).g;
}
// Smoothness and glow run smoothly from texel to texel; the other two are partly numbers of metals and kinds and must stay what they are.
vec4 labPick(sampler2DArray s, vec3 p, vec2 gx, vec2 gy) {
    vec4 c = textureGrad(s, p, gx, gy); int n = textureSize(s, 0).x, l = clamp(int(log2(max(max(length(gx), length(gy)) * float(n), 1.)) + .5), 0, textureQueryLevels(s) - 1), w = max(n >> l, 1);
    c.gb = texelFetch(s, ivec3(min(ivec2(fract(p.xy) * float(w)), w - 1), int(p.z)), l).gb; return c;
}
vec4 labSpec(uint r, vec2 uv, vec2 gx, vec2 gy) {
    float k = labFade(r); vec4 c = k < 1. ? labPick(uSpec, vec3(uv, float(r >> 16)), gx, gy) : vec4(0); if (k <= 0.) return c;
    vec4 h = labPick(uSpecH, vec3(uv, float(r & 255u) - 1.), gx, gy); return vec4(mix(c.r, h.r, k), k < .5 ? c.gb : h.gb, mix(c.a, h.a, k));
}
/* The beds of rivers, lakes and the sea are natural ground with numbers from 16 on. Their colour is given like that of the painted ground: as a factor of the mean around one half, with the height next to it. */
bool isBed(float l) { return l > 15.5; }
int bedOf(float l) { return int(look[1535]) + int(l + .5) - 16; }
float bedHigh(float h) { return clamp((h - .40) * 1.65, 0., 1.); }
vec4 bedColour(float l, vec2 uv, vec2 gx, vec2 gy) {
    int m = bedOf(l); uint r = labRow(m), c = look[1024 + m]; vec3 mean = max(vec3(c >> 16 & 255u, c >> 8 & 255u, c & 255u) / 255., .03);
    return vec4(labColour(r, uv, gx, gy).rgb / mean * .5, bedHigh(labRelief(r, uv, gx, gy).w));
}
// Painted ground that behaves most like it: sand, gravel or stone
float bedLike(float l) { if (!isBed(l)) return l; int k = int(l + .5) - 16; return (0x989463 >> k & 1) != 0 ? 2. : (0x62211C >> k & 1) != 0 ? 4. : 11.; }
float labPorous(float inside) { int q = int(inside * 255. + .5); return q < 65 ? float(q) / 64. : 0.; }
