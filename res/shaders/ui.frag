layout(binding = 0) uniform sampler2D uFont; layout(binding = 1) uniform sampler2D uIcons; layout(binding = 2) uniform sampler2D uUser; layout(binding = 3) uniform sampler2D uUser2; layout(binding = 4) uniform sampler2D uFigure; layout(binding = 5) uniform sampler2D uUser3; layout(binding = 6) uniform sampler2DArray uSkin; uniform vec2 uSize;
in U { vec2 p; vec2 uv; flat vec2 half_; flat vec4 c0; flat vec4 c1; flat float rad; flat float brd; flat int kind; flat int layer; flat vec4 clip; } i; out vec4 o;
float sat1(float v) { return clamp(v, 0., 1.); }
float box(vec2 p, vec2 h, float r) { vec2 q = abs(p) - h + r; return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r; }
/** A soft heart in a square from -1 to 1, y up. */
float heart(vec2 p) { p.x = sqrt(p.x * p.x + .006); vec2 q = p * .80 + vec2(-.02, .52); float d = q.x + q.y > 1. ? length(q - vec2(.25, .75)) - .35355 : sqrt(min(dot(q - vec2(0., 1.), q - vec2(0., 1.)), dot(q - .5 * max(q.x + q.y, 0.), q - .5 * max(q.x + q.y, 0.)))) * sign(q.x - q.y); return d / .80 - .15; }
#include "cards.glsl"
void main() { // 0 panel (c0 fill, c1 border), 1 glyph, 2 icon, 3 shadow, 4 picture, 5 ring segment, 6 vertical gradient, 7 heart
    vec2 fc = vec2(gl_FragCoord.x, uSize.y - gl_FragCoord.y); if (fc.x < i.clip.x || fc.y < i.clip.y || fc.x > i.clip.z || fc.y > i.clip.w) discard; float d = box(i.p, i.half_, min(i.rad, min(i.half_.x, i.half_.y)));
    if(i.kind==17) {
        float side=abs(i.uv.y*2.-1.)*(1.+i.rad);
        float weight=1.-smoothstep(0.,1.,side-i.rad*i.uv.x);
        o=vec4(i.c0.rgb,i.c0.a*weight*smoothstep(0.,.6,i.uv.x)*(1.-smoothstep(.84,1.,i.uv.x)));
        return;
    }
    if (i.kind == 0) { float a = clamp(.5 - d, 0., 1.), b = i.brd > 0. ? clamp(d + i.brd + .5, 0., 1.) : 0.; vec4 c = mix(i.c0, i.c1, b * i.c1.a); c.a = mix(i.c0.a, max(i.c0.a, i.c1.a), b); o = vec4(c.rgb, c.a * a); }
    else if (i.kind == 1) o = vec4(i.c0.rgb, i.c0.a * texture(uFont, i.uv).r); else if (i.kind == 2) { o = texture(uIcons, i.uv) * i.c0; } else if (i.kind == 3) o = vec4(i.c0.rgb, i.c0.a * pow(clamp(1. - (d + i.brd * .35) / (i.brd * 1.35), 0., 1.), 2.));
    else if (i.kind == 4) { float a = clamp(.5 - d, 0., 1.); o = vec4(texture(uUser, i.uv).rgb, a) * i.c0; } else if (i.kind == 5) { float r = length(i.p), a = clamp(.5 - abs(r - i.half_.x + i.brd * .5) + i.brd * .5, 0., 1.), f = fract(atan(i.p.x, -i.p.y) / 6.2831853 + 1.); o = f <= i.rad ? i.c0 : i.c1; o.a *= a; }
    else if (i.kind == 8) { float a = clamp(.5 - d, 0., 1.); o = vec4(texture(uUser2, i.uv).rgb, a) * i.c0; }
    else if (i.kind == 12) { float a = clamp(.5 - d, 0., 1.); o = vec4(any(notEqual(i.uv, clamp(i.uv, 0., 1.))) ? vec3(.075, .1, .125) : texture(uUser3, i.uv).rgb, a) * i.c0; }
    else if (i.kind == 9) { vec4 t = texture(uFigure, i.uv); o = vec4(t.rgb / max(t.a, .01), t.a) * i.c0; }
    else if (i.kind == 10) { vec2 q = i.p / i.half_.x; float r = length(q), a = atan(q.y, q.x), w = i.rad, t = i.brd, best = smoothstep(.62, 1., w), co = exp(-r * r * mix(4.2, 1.7, w)) * (.86 + .14 * sin(t * 2.6)), ra = (pow(abs(sin(a * 3. + t * .45)), 7.) + .7 * pow(abs(sin(a * 2.5 - t * .3)), 10.)) * smoothstep(1.05, .2, r) * best * .5, mo = 0.; for (int k = 0; k < 5; k++) { float f = fract(t * .34 + float(k) * .2), b = float(k) * 2.4 + floor(t * .34 + float(k) * .2) * 1.7; vec2 m = vec2(sin(b) * .62, .75 - f * 1.5) - q; mo += smoothstep(.09, .0, length(m) + abs(m.x * m.y) * 30.) * sin(f * 3.14159) * best; } float ed = smoothstep(1., .82, max(abs(q.x), abs(q.y))); o = vec4(mix(i.c0.rgb, vec3(1.), .28 * co * w + mo * .6), sat1(co * w * .85 + ra + mo) * ed * i.c0.a); }
    else if (i.kind == 16) {
        vec2 b=i.half_-abs(i.p);
        float m=max(i.brd,.5), cut=(b.x+b.y-i.rad)*.7071;
        float edge=min(min(b.x,b.y),cut);
        float noise=fract(52.982*fract(dot(floor(i.p),vec2(.06711,.005837))))-.5;
        float gleam=.56+.38*pow(abs(cos(i.uv.x*6.28+.3)),6.)+.14*cos(i.uv.y*12.);
        vec3 metal=i.c1.rgb*(.79+.33*gleam+.11*noise);
        vec3 cloth=i.c0.rgb*(1.16-i.uv.y*.34)+.017*noise;
        cloth+=.023*exp(-abs(edge-2.*m)/m)+.022*pow(1.-i.uv.y,5.);
        float line=1.-smoothstep(.85*m,1.8*m,edge);
        if (i.rad>6.*m) {
            float accent=1.-smoothstep(3.*i.rad,4.*i.rad,b.x+b.y);
            float inset=1.-smoothstep(.2*m,1.3*m,abs(edge-5.*m));
            line=max(line,inset*(.21+.68*accent));
            float pin=abs(b.x-i.rad)+abs(b.y-i.rad);
            line=max(line,1.-smoothstep(2.*m,3.*m,pin));
        }
        o=vec4(mix(cloth,metal,line*i.c1.a),max(i.c0.a,line*i.c1.a)*sat1(edge+.5));
    }
    else if (i.kind == 14) o = cardFace();
    else if (i.kind == 15) { o = texture(uCards,vec3(i.uv,i.brd))*i.c0; o.a *= sat1(.5-d); }
    else if (i.kind == 13) o = texture(uSkin, vec3(i.uv, float(i.layer))) * i.c0; // a painted part of the interface
    else if (i.kind == 11) { float a = texture(uIcons, i.uv).a, d = (i.p.x + i.p.y * .6) / i.half_.x, c = fract(i.brd * .30) * 5. - 1.8; o = vec4(mix(i.c0.rgb, vec3(1.), .7), a * i.rad * smoothstep(.34, .0, abs(d - c)) * .75 * i.c0.a); }
    else if (i.kind == 6) { float a = clamp(.5 - d, 0., 1.); o = mix(i.c0, i.c1, i.p.y / i.half_.y * .5 + .5); o.a *= a; }
    else { // 7 heart: rad = share filled, brd = outline width + 1 for metal, uv.y = place of the passing shine
        float fill = i.rad, metal = floor(i.brd), w = i.brd - metal, px = i.half_.x; vec2 p = vec2(i.p.x, -i.p.y) / i.half_; float e = heart(p), a = sat1(.5 - e * px), line = sat1(.5 + (e + w) * px), up = .5 + .5 * p.y;
        vec3 c = mix(i.c0.rgb * .74, min(i.c0.rgb * 1.16 + .05, vec3(1.)), smoothstep(.05, .95, up)) * mix(.84, 1., smoothstep(0., .40, -e - w)), l = i.c1.rgb; c += .16 * smoothstep(.55, 0., length(p - vec2(.18, -.30))) * i.c0.rgb;
        if (metal > .5) { float b = .5 + .5 * sin(p.y * 6.5 + p.x * 2.1 + 1.2 * sin(p.x * 3.)); c = mix(i.c0.rgb * .56, mix(i.c0.rgb, vec3(1.), .55), b * b * (3. - 2. * b)); l = mix(l, vec3(1.), .30 * up); }
        c = mix(c, vec3(1.), (metal > .5 ? .75 : .62) * smoothstep(.36, .02, length((p - vec2(-.34, .36)) * vec2(1., 1.45)))); if (metal > .5) c = mix(c, vec3(1.), .8 * smoothstep(.24, 0., abs(p.x + p.y * .5 - i.uv.y)));
        float on = sat1(.5 + (mix(-.97, .97, fill) - p.x) * px); vec4 body = mix(vec4(.07, .08, .11, .58), vec4(c, 1.), on); o = mix(body, vec4(l, mix(.86, 1., on)), line); o.a *= a * i.c0.a; } }
