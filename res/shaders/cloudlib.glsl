// Shape of the clouds. The weather map repeats every 8192 m, so the shadow map can wrap and the hourly clock reset is invisible.
const float CM = 8192.; vec2 drift() { return stormDrift(); }
float mapAt(vec2 q, float metres) { return textureLod(uPaint, q, max(0., log2(metres * float(textureSize(uPaint, 0).x) / 8192.))).r; } // blurred to that many metres, so nothing small gets stretched upwards
float cloudCover(vec2 p) { vec2 q = p / CM; float f = mapAt(q * 3., 60. * 3.) * .50 + mapAt(q * 8. + .37, 45. * 8.) * .34 + mapAt(q * 19. + .11, 30. * 19.) * .16;
    vec2 world = p - drift();
    world -= CM * round((world-uCam.xz)/CM);
    vec4 wx = frontAt(world);
    float t=.684 - wx.x*.40;
    float cover=smoothstep(t,t+.19,f);
    return mix(cover, .82+.18*cover, smoothstep(.68,1.,wx.x)*.92);
 }
// p: x and z on the map (drift included), y height above the sea; fine adds the small billows
float cloudDen(vec3 p, bool fine) {
    float h = (p.y - uWater.z) / (uWater.w - uWater.z); if (h <= 0. || h >= 1.) return 0.; vec2 big = textureLod(uNoise3, p.xzy / vec3(819.2, 819.2, 640.), 0.).rg; float c = cloudCover(p.xz + (big - .5) * vec2(260., -220.) * h); if (c <= .01) return 0.;
    float top = mix(.15, 1., c * sqrt(c)), foot = .015 + .11 * big.g * c, prof = smoothstep(foot, foot + .07, h) * smoothstep(top, top * .30, h);
    float n = big.r * .56 + textureLod(uNoise3, p.xzy / vec3(273.067, 273.067, 240.), 0.).r * .44, d = sat(c * .55 + .50) * prof - (1. - n) * .92; if (d <= -.12) return 0.;
    if (fine) { float e = textureLod(uNoise3, p.xzy / vec3(85.3333, 85.3333, 78.) + vec3(0, 0, -uCam.w * .02), 0.).g, m = textureLod(uNoise3, p.xzy / vec3(31.0303, 31.0303, 30.), 0.).g; e = mix(e, m, .30); e = mix(1. - e, e, sat(h * 6.)); d -= (1. - e) * .26; } return sat(d * 2.8);
}
