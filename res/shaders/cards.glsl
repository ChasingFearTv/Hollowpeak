// The frame is drawn in logical pixels, independent of both UI scale and painting resolution.
layout(binding = 7) uniform sampler2DArray uCards;
float band(float x, float w, float aa) { return 1. - smoothstep(w - aa, w + aa, abs(x)); }
vec4 cardFace() {
    float unit = abs(i.rad), aa = .65 / unit;
    vec2 h = i.half_ / unit, p = i.p / unit, edge = h - abs(p);
    bool full = i.rad > 0.;
    float layer = round(i.uv.x), state = round(i.uv.y);
    bool chosen = state > 2.5;
    float y = p.y + h.y, split = i.brd, foot = 2. * h.y - y;
    float depth = min(min(edge.x, edge.y), (edge.x + edge.y - (full ? 13. : 7.)) * .7071);
    vec3 metal = i.c1.rgb;
    vec3 rim = chosen ? vec3(.35,1.,.88) : metal;
    float glint = .5 + .5 * cos(5. * p.x / h.x + 8. * p.y / h.y);
    vec3 foil = mix(rim * .58, mix(rim, vec3(1.,.97,.85), .38), glint);
    vec3 ink = vec3(.049,.074,.098);
    float grain = fract(52.982 * fract(dot(floor((p+h)*unit),vec2(.06711,.005838)))) - .5;
    vec3 paper = ink + vec3(.036,.041,.039) * (1. - abs(p.x)/h.x) + metal * .045 + grain * .024;
    float windowH = split + (full ? 23. : 9.);
    vec2 uv = vec2(p.x, y-windowH*.5) / max(h.x*2., windowH) + .5;
    vec3 art = texture(uCards,vec3(uv,max(0.,layer))).rgb;
    if (layer < 0.) art = paper + metal*.14;
    art *= (state > 1.5 ? 1.13 : 1.) - .27 * pow(abs(p.x/h.x), 3.);
    vec3 c = mix(art, paper, smoothstep(split - (full ? 43. : 13.), split + 2., y));
    float inset = full ? 7. : 3.6;
    float rule = full ? 303. : split;
    if (full) {
        c = mix(c, ink * .72, .78 * smoothstep(foot - 2.,foot+2.,63.));
        c = mix(c, metal, .48 * band(foot-63.,.64,aa) * (1.-smoothstep(h.x-45.,h.x-12.,abs(p.x))));
    }
    float line = band(y-rule, full ? .83 : .52, aa);
    float jewel = abs(p.x) + abs(y-rule);
    float span = full ? 6.8 : 3.8;
    if (edge.x > inset) {
        c = mix(c,foil,line * .86);
        c = mix(c,ink,1.-smoothstep(span+1.,span+2.,jewel));
        c = mix(c,metal,1.-smoothstep(span-aa,span+aa,jewel));
        c = mix(c,mix(metal,vec3(1.),.6),1.-smoothstep(span*.4-aa,span*.4+aa,jewel));
    }
    // Dark keyline, chased inner rail, gilt clipped corners and corner lozenges.
    float rail = state > 1.5 ? 3.4 : 1.9;
    if (!full) rail *= .74;
    c = mix(c, ink*.5, 1.-smoothstep(rail,rail+2.,depth));
    c = mix(c, state > 1.5 ? mix(rim,vec3(1.),.18) : foil, 1.-smoothstep(rail-aa,rail+aa,depth));
    c = mix(c, foil, band(depth-inset,.58,aa) * (full ? .95 : .64));
    vec2 corner = edge - inset;
    float l = corner.x + corner.y;
    if (min(corner.x,corner.y) >= -aa) {
        float z = full ? 19. : 9.;
        c = mix(c,foil,band(l-z,1.,aa));
        c = mix(c,foil,band(l-z*.64,.74,aa));
        float gem = abs(corner.x-z*.5)+abs(corner.y-z*.5);
        c = mix(c,metal,1.-smoothstep(z*.26-aa,z*.26+aa,gem));
    }
    if (state < .5) c = mix(vec3(dot(c,vec3(.25,.6,.15))),c,.20)*.57;
    return vec4(c,(smoothstep(-aa,aa,depth))*i.c0.a);
}
