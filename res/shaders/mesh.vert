// Chunks, building blocks, plants and water. MODE 0 solid, 1 cut-out, 2 water. SHADOW: depth only.
#include "common.glsl"
layout(std430, binding = 1) readonly buffer Objs { Obj objs[]; };
layout(std430, binding = 2) readonly buffer Verts { uint vb[]; };
layout(binding = 1) uniform sampler2D uPaint;
uniform int uCascade;
out V { vec3 rel; vec3 lp; vec3 nor; vec4 col; vec4 mat; vec4 lt; vec2 uv; flat int layer; flat int flag; flat int lod; } o;
out float gl_CullDistance[1];
void main() {
    Obj b = objs[gl_BaseInstance]; uint i = uint(gl_VertexID) * 7u, w1 = vb[i + 1u], w2 = vb[i + 2u];
    vec3 lp = vec3(vb[i] & 0xffffu, vb[i] >> 16, w1 & 0xffffu) * b.scale.xyz - vec3(4, 0, 4), rel = relOf(b.org.xyz) + lp;
    o.flag = int(w1 >> 16 & 127u); o.layer = int(w1 >> 24); o.lod = b.org.w; o.col = unpackUnorm4x8(w2); o.mat = unpackUnorm4x8(vb[i + 3u]); o.lt = unpackUnorm4x8(vb[i + 4u]); o.nor = octD(octU(vb[i + 5u])); o.uv = vec2(vb[i + 6u] & 0xffffu, vb[i + 6u] >> 16) / 16384.;
    vec3 wp = rel + uCam.xyz;
    // Use world-space phases so shared edges stay together across chunk boundaries.
    if(o.flag==7 && o.nor.y>.5) {
        vec2 a=vec2(.86,.47), b=vec2(-.56,1.31);
        float p=dot(wp.xz,a)-uCam.w*1.77, q=dot(wp.xz,b)-uCam.w*2.26;
        float fade=1.-smoothstep(48.,115.,length(rel));
        rel.y+=fade*(.047*sin(p)+.024*sin(q));
        o.nor.xz-=fade*(.047*a*cos(p)+.024*b*cos(q));
    } else if(o.flag==5) {
        rel.y+=.019*sin(dot(wp.xz,vec2(1.12,.82))-uCam.w*1.05)
              +.012*sin(dot(wp.xz,vec2(-.93,1.54))-uCam.w*.78);
    }
    if (o.flag == 6 && o.mat.x > 0.) { float g = textureLod(uPaint, wp.xz * .012 - uWind.xy * uCam.w * .035, 0.).r; rel.xz += uWind.xy * o.mat.x * (g - .3) * .5 * uWind.z + o.mat.x * .04 * vec2(sin(uCam.w * 2.1 + wp.x), cos(uCam.w * 1.8 + wp.z)); vec2 q = rel.xz - uPl.xz; float e = length(vec3(q, rel.y - uPl.y)); if (e < 1.1) rel.xz += normalize(q + 1e-4) * (1.1 - e) * .5 * o.mat.x; }
    float weed = 1.;
    if (o.flag == 10) { // plants of the waters: rooted, slow and never in step; those beside falls shiver in the draught
        o.layer += 256; float t = uCam.w, far = length(rel), ph = dot(wp.xz, vec2(.73, .58)); weed = 74. - far;
        if (o.mat.y > .5) rel.xz += o.mat.x * (.05 * vec2(sin(t * 3.1 + ph * 2.), cos(t * 2.7 + ph * 1.7)) + uWind.xy * .05 * uWind.z);
        else rel.xz += o.mat.x * vec2(.13 * sin(t * .83 + ph) + .05 * sin(t * 1.61 + ph * 2.3 + lp.y * .9), .11 * cos(t * .71 + ph * 1.3) + .04 * sin(t * 1.9 + lp.y * 1.1));
    }
    if (b.bmin.w > 0.) rel.y -= b.bmin.w; // new chunks settle into place
    gl_CullDistance[0] = (w1 >> 23 & 1u) != 0u ? length(rel) - 48. : weed; /* stands in for a model that is drawn up to here, see Furniture.NEAR */
#ifdef GLASS
    if (o.flag != 9) gl_CullDistance[0] = -1.; // water shares the list, see water.frag
#endif
    o.rel = rel; o.lp = lp;
#ifdef SHADOW
    gl_Position = uSh[uCascade] * vec4(rel, 1.); gl_Position.xy = gl_Position.xy * 2. - 1.;
#else
    gl_Position = uVP * vec4(rel, 1.);
#endif
}
