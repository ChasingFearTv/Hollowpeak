#include "common.glsl"
layout(std430, binding = 13) readonly buffer Fxs { uint fv[]; }; layout(binding = 23) uniform sampler3D uLit;
out X { vec3 rel; vec4 col; vec2 uv; vec3 lt; flat int kind; flat float glow; } o;
void main() { uint i = uint(gl_VertexID) * 6u; vec3 p = uintBitsToFloat(uvec3(fv[i], fv[i + 1u], fv[i + 2u])); o.rel = p; o.col = unpackUnorm4x8(fv[i + 3u]); o.uv = vec2(fv[i + 4u] & 0xffffu, fv[i + 4u] >> 16) / 4096.; o.kind = int(fv[i + 5u] & 255u); o.glow = float(fv[i + 5u] >> 8 & 255u) / 16.; vec4 l = textureLod(uLit, (p + uCamF.xyz + vec3(uCamI.xyz & WRAP)).yxz / VOL, 0.); o.lt = length(p.xz) > 120. ? vec3(1, 0, 0) : l.rgb / max(l.a, .1); gl_Position = uVP * vec4(p, 1.); }
