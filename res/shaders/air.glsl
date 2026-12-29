// Clear air, haze and ozone of an earth-like planet. Lengths in km.
const float RG = 6360., RT = 6460.;
const vec3 RAY = vec3(5.802, 13.558, 33.1) * 1e-3, OZO = vec3(.650, 1.881, .085) * 1e-3; const float MIE = 3.996e-3, MIEA = 4.4e-3;
void medium(float h, out vec3 r, out float m, out vec3 ext) { float a = exp(-h / 8.), b = exp(-h / 1.2), o = max(0., 1. - abs(h - 25.) / 15.); r = RAY * a; m = MIE * b; ext = r + (MIE + MIEA) * b + OZO * o; }
float toTop(float r, float mu) { return -r * mu + sqrt(max(0., r * r * (mu * mu - 1.) + RT * RT)); }
float toGround(float r, float mu) { float d = r * r * (mu * mu - 1.) + RG * RG; return d < 0. || mu >= 0. ? -1. : -r * mu - sqrt(d); }
vec2 uvT(float r, float mu) { return vec2(.5 + .5 * sign(mu) * sqrt(abs(mu)), sqrt(clamp((r - RG) / (RT - RG), 0., 1.))); }
