#include "common.glsl"
#include "tex.glsl"
#include "sky.glsl"
#include "lighting.glsl"
in X { vec3 rel; vec4 col; vec2 uv; vec3 lt; flat int kind; flat float glow; } i; layout(location = 0) out vec4 o; layout(binding = 33) uniform sampler2DArray uFxs; layout(binding = 42) uniform sampler2DArray uWaters;
void main() { // kind: 8 smoke, 0 soft puff, 1 spark, 2 leaf, 3 chunk, 4 ribbon, 5 ring, 6 solid ghost, 7 star
    vec2 q = i.uv * 2. - 1.; float r = length(q), a = 1.; vec3 own = vec3(1); if (i.kind >= 16) { /* a painted effect */ vec4 t = texture(uFxs, vec3(i.uv, i.kind - 16)); a = t.a; own = t.rgb; } else if (i.kind == 10 || i.kind == 11) { /* mist and drops of a fall */ vec4 t = texture(uWaters, vec3(i.uv, i.kind == 10 ? 6 : 7)); a = t.a * (i.kind == 10 ? .45 : 1.); } else if(i.kind==9) {
        // A hanging bead tapering into its trail, with a bright curved rim.
        float h=clamp((q.y+.86)/1.76,0.,1.);
        float width=.39*sqrt(max(0.,4.*h*(1.-h)))*(1.23-1.06*h);
        float edge=abs(q.x)-width;
        float aa=clamp(fwidth(edge),.012,.16);
        a=(1.-smoothstep(-aa,aa,edge))*(1.-smoothstep(.85,.91,abs(q.y)));
        own=vec3(.55+.45*smoothstep(-.22,.0,edge));
    } else if (i.kind == 0) { float n = texture(uPaint, i.uv * .35 + i.col.rg).r; a = smoothstep(1., .25, r + (n - .5) * .7); a = smoothstep(.2, .5, a); } else if (i.kind == 8) { /* smoke: torn and soft at the rim, so that no single puff can be made out */ vec2 s = i.uv * .16 + i.col.rg * 7. + i.rel.y * .004; float n = texture(uPaint, s).r * .65 + texture(uPaint, s * 2.7 + .3).r * .35; a = smoothstep(1., .0, r + (n - .5) * .9); a *= a * smoothstep(1., .8, r); } else if (i.kind == 1) a = smoothstep(1., .0, r) * .6 + smoothstep(.45, .25, r); else if (i.kind == 2) a = step(abs(q.x) * 1.9, 1. - q.y * q.y); else if (i.kind == 3) a = step(max(abs(q.x), abs(q.y)), .8); else if (i.kind == 4) { /* the streak of a blade: a bright edge, thinner and torn into lines towards the inside and the end */ float u = i.uv.x, v = i.uv.y, n = texture(uPaint, vec2(u * .55, v * .06 + .3)).r; a = pow(u, 2.2) * smoothstep(1., .94, u) * pow(v, 1.4) * mix(1., smoothstep(.30, .62, n + u * .25), .65) * 1.15; } else if (i.kind == 5) a = smoothstep(.62, .8, r) * smoothstep(1., .9, r); else if (i.kind == 6) { vec2 e = min(i.uv, 1. - i.uv); a = .30 + .7 * smoothstep(.06, .03, min(e.x, e.y)); } else if (i.kind == 7) a = smoothstep(.12, .0, abs(q.x * q.y)) * smoothstep(1., .2, r);
    a *= i.col.a; if (i.kind != 4 && i.kind != 6) a *= sat((length(i.rel) - .55) * (i.kind == 7 || i.kind == 1 ? .8 : 1.6)); /* nothing blinds the camera */ if (a < .01) discard; float z = textureLod(uDepthC, gl_FragCoord.xy * uRes.zw, 0.).r; if ((i.kind == 0 || i.kind == 8 || i.kind >= 10) && z > 0.) a *= sat((length(relAt(gl_FragCoord.xy * uRes.zw, z)) - length(i.rel)) * (i.kind >= 16 ? 8. : 2.));
    vec3 c = lin(i.col.rgb * own); if(i.kind==9) c+=vec3(.95,.85,.64)*(1.-smoothstep(.04,.125,length((q-vec2(-.14,-.39))*vec2(1.,.62))));
    if (i.glow > 0.) c *= i.glow; else c *= uSunCol.rgb * .45 * shadowAt(i.rel, vec3(0, 1, 0), 1., .5) + uAmb.rgb * i.lt.x * i.lt.x + WARM * i.lt.y * i.lt.y + COOL * i.lt.z * i.lt.z + .01; o = vec4(haze(c, i.rel, i.rel.y + uCam.y, i.lt.x), a); }
