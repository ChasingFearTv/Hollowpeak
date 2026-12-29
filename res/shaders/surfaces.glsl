// PropMaterial packs the material into the normal body draw. Rigged models
// and hand-painted gear keep the original shader. R/G/B/A = oak/steel/rock/yarn.
layout(binding = 32) uniform sampler2D uSurfaces;

// At distance a mip or an anisotropic footprint may exceed the atlas gutter.
// Move the sample inward, and cap the footprint for very small swatches.
vec4 propPaint(sampler2DArray sheet, int tile, vec2 dx, vec2 dy) {
    float side = float(textureSize(sheet,0).x);
    float width = float(tile) / 4096.;
    vec2 center = (floor(i.uv / width) + .5) * width;
    float radius = max(length(dx),length(dy));
    float limit = min(32./side, width*.24);
    float scale = min(1.,limit/max(radius,1e-8));
    float safe = max(0., width*.5 - max(1./side, radius*scale*2.));
    vec2 uv = clamp(i.uv,center-safe,center+safe);
    return textureGrad(sheet,vec3(uv,i.layer),dx*scale,dy*scale);
}

void finishProp(inout vec3 color, inout vec3 normal, inout float gloss, float metal, float emission) {
    int family = i.mat & 7;
    // Block metres in the fitted rest pose. The axes turn with a door, weapon
    // or rotated block, and intersect smoothly instead of stretching over edges.
    vec3 p = i.rest * 1.45;
    vec3 weight = i.rn*i.rn;
    weight *= weight;
    weight /= max(dot(weight,vec3(1.)),.00001);
    vec4 fields = texture(uSurfaces,p.yz)*weight.x
                + texture(uSurfaces,(i.mat & 16) != 0 ? p.zx : p.xz)*weight.y
                + texture(uSurfaces,p.yx)*weight.z;
    float detail = fields.r;
    float amp = .36;
    float polish = .17;
    if (family == 0) { detail = fields.a; polish = .07; }
    if (family == 1) {
        // Keep the warm timber frame distinct from dyed fabric.
        float frame = smoothstep(.02,.14,color.r-color.b)*smoothstep(.0,.1,color.g-color.b);
        detail = mix(fields.a,fields.r,frame);
        polish = mix(.08,.18,frame);
    }
    if (family == 2) { detail = fields.b; amp = .43; polish = .09; }
    if (family == 3) { detail = fields.g; amp = .25; polish = .49; }
    if (family == 4) { polish = .22; amp = .28; }
    if (family == 5) { detail = mix(fields.b,fields.a,.25); polish = .19; }
    if (family == 6) { detail = fields.b; amp = .14; polish = .24; }
    if ((i.mat & 8) != 0) {
        detail = mix(detail,fields.g,metal);
        polish = mix(polish,.62,metal);
        amp = mix(amp,.24,metal);
    }
    float strength = (1.-smoothstep(.004,.024,max(length(PX),length(PY))))*(1.-emission);
    color *= 1. + (detail-.5)*amp*strength;
    gloss = clamp(mix(gloss,polish,.26*strength) + (detail-.5)*.13*strength,0.,1.);
    vec3 raised = bump(normal,detail,.0014*amp);
    normal = normalize(mix(normal,raised,strength));
}
