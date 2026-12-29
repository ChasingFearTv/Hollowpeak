#include "common.glsl"
layout(binding = 0) uniform sampler2DArray uTex;
in V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } i;
void main() { if (i.flag == 6 && texture(uTex, vec3(i.uv, i.layer)).a < .4) discard; }
