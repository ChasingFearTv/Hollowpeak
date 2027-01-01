#include "common.glsl"
#include "tex.glsl"
#include "cloudlib.glsl"
in vec2 uv; out vec4 o; void main() { float res=wxGrid.w<.5?256.:wxGrid.w<1.5?512.:1024.; vec2 p=(floor(uv*res)+.5)*CM/res; float s = 0.; for (int i = 0; i < 5; i++) s += cloudDen(vec3(p.x, mix(uWater.z, uWater.w, (float(i) + .5) / 7.), p.y), false); o = vec4(exp(-s * .9)); }
