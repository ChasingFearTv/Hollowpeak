#include "common.glsl"
layout(binding = 0) uniform sampler2DArray uTex;
layout(std430, binding = 13) readonly buffer Looks { uint look[1536]; }; // see labpbr.glsl
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
void main() { if ((i.flag == 6 || i.flag == 10) && texture(uTex, vec3(i.uv, float(look[512 + (i.layer & 511)] >> 16))).a < .4) discard; }
