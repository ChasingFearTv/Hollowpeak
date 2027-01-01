#include "common.glsl"
layout(binding = 0) uniform sampler2DArray uTex;
#include "labpbr.glsl"
in F { vec3 rel; vec3 nor; vec3 col; vec4 lt; vec2 uv; flat int layer; } i;
#ifndef SHADOW
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1; layout(location = 2) out vec4 o2; layout(location = 3) out vec4 o3;
#endif
void main() {
    vec3 c = i.col; if (i.layer >= 0) { vec4 t = labColour(labRow(i.layer), i.uv, dFdx(i.uv), dFdy(i.uv)); if (t.a < .42) discard; c *= t.rgb * 1.75; }
#ifndef SHADOW
    o0 = vec4(sqrt(sqrt(sat(c))), 2. / 255.); o1 = vec4(octE(normalize(i.nor)), 0., i.lt.w); float wet = filmOn(uCam.xyz + i.rel, vec3(0, 1, 0), smoothstep(.75, .95, i.lt.x)).x; o0.rgb *= mix(1., .94, wet); o2 = vec4(i.lt.xyz, mix(.12, .62, wet * wxOrigin.z)); o3 = vec4(9. / 255., 160. / 255., wet, 1);
#endif
}
