#include "common.glsl"
layout(binding = 0) uniform sampler2DArray uTex;
in F { vec3 rel; vec3 nor; vec3 col; vec4 lt; vec2 uv; flat int layer; } i;
#ifndef SHADOW
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1; layout(location = 2) out vec4 o2;
#endif
void main() {
    vec3 c = i.col; if (i.layer >= 0) { vec4 t = texture(uTex, vec3(i.uv, i.layer)); if (t.a < .42) discard; c *= t.rgb * 1.75; }
#ifndef SHADOW
    o0 = vec4(sqrt(sqrt(sat(c))), 2. / 255.); o1 = vec4(octE(normalize(i.nor)), 0., i.lt.w); o2 = vec4(i.lt.xyz, 0.);
#endif
}
