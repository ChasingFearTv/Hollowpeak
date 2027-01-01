// Colour of the sky and what the air does to things far away. Tables are filled by airlut.comp, near fog by fogvol.comp.
layout(binding = 25) uniform sampler2D uSkyLut; layout(binding = 28) uniform sampler3D uFogVol;
vec3 atmos(vec3 d) {
    float el = asin(clamp(d.y, 0., 1.)); vec2 a = d.xz / max(length(d.xz), 1e-4), s = uSunR.xz / max(length(uSunR.xz), 1e-4); vec2 uv = vec2(acos(clamp(dot(a, s), -1., 1.)) / PI, sqrt(el / (PI * .5))), S = vec2(textureSize(uSkyLut, 0));
    vec3 rgb=textureLod(uSkyLut,(uv*(S-1.)+.5)/S,0.).rgb*mix(1.,.6,sat(-d.y*3.));
    vec3 tint=mix(vec3(1),vec3(1.54,.75,.26),wxFall.z);
    tint=mix(tint,vec3(1.12,.66,.61),wxFall.w);
    tint=mix(tint,vec3(.74,.56,1.33),wxSky.x);
    // under a closed cover the air takes the colour of the clouds
    float cover = wxGrid.z > .5 ? smoothstep(.45, .98, uWater.y) : 0.; rgb = mix(rgb, mix(vec3(dot(rgb, vec3(.3, .5, .2))), uAmb.rgb, .7) * vec3(.97, 1., 1.03), cover * .85);
    return rgb*tint*(1.-.12*cover)+vec3(.39,.47,.68)*wxSky.y;
}
vec3 fogColor(vec3 rd) { return atmos(normalize(vec3(rd.x, clamp(rd.y, 0., 1.) * .5 + .025, rd.z))); }
// Distance haze: blue light is scattered first, haze thins with height. skyLight: how open the spot is, so caves do not fill with daylight
vec3 haze(vec3 c, vec3 rel, float wy, float skyLight) {
    float d = length(rel); vec3 rd = rel / max(d, 1e-3);
    if (uFog.z > .5) { float f = 1. - exp(-d * .055); return mix(c * exp(-d * vec3(.10, .035, .02)), vec3(.02, .16, .24) * (uSun.w * .9 + .1) + uAmb.rgb * .08, f); }
    float y0 = max(uCam.y - uWater.x, 0.), y1 = max(wy - uWater.x, 0.), m = .5 * (exp(-y0 / 320.) + exp(-y1 / 320.)); vec3 tau = d * (uAir.x * m + vec3(1.5e-5, 3.4e-5, 8.2e-5) * min(uAir.x * 4e4, 1.));
    float far = d - uFogR.x; if (far > 0. && uAir.y > 0.) { float H = uAir.z * 2.4, low = exp(-max(y1 - 6., 0.) / H); tau += uAir.y * .30 * low * min(far, H / max(abs(rd.y), .012)); }
    // The distant part of a shower is visible before the camera gets wet.
    if(d>85. && wxGrid.z>.5){
        vec2 q=uCam.xz+rd.xz*min(920.,d*.78);
        float rain=frontAt(q).y;
        float shaft=textureLod(uPaint,(q+stormDrift())*.003,0.).r;
        tau+=min(1.8,(d-85.)*.0024)*rain*smoothstep(.24,.63,shaft);
    }
    float inside = uFog.y * (1. - sat(skyLight * 1.6)); vec3 T = exp(-tau * (1. - inside)); c = c * T + fogColor(rd) * (1. - T);
    return mix(c, vec3(.010, .016, .028), (1. - exp(-pow(d * .017, 1.5))) * inside * .8);
}
// The same plus the lit fog volume in front of the camera. uv: place on the screen
vec3 air(vec3 c, vec3 rel, float wy, float skyLight, vec2 uv) { c = haze(c, rel, wy, skyLight); if (uFog.z > .5) return c; vec4 f = textureLod(uFogVol, vec3(uv, sqrt(sat(length(rel) / uFogR.x)) - .5 / float(textureSize(uFogVol, 0).z)), 0.); return c * f.a + f.rgb; }
