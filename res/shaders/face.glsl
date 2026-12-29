// What a face shows: sixteen numbers from engine.anim.Face, packed into four words. visage.glsl moves and paints the head with them.
struct Face { vec2 gaze; float lidL, lidR, low, browL, browR, tilt, smile, open, wide, teeth, cheek, blush, wet, pupil; };
Face faceOf(uvec4 e) { vec4 a = unpackSnorm4x8(e.x), b = unpackSnorm4x8(e.y), c = unpackSnorm4x8(e.z), d = unpackSnorm4x8(e.w); return Face(a.xy, a.z, a.w, b.x, b.y, b.z, b.w, c.x, max(c.y, 0.), c.z, c.w, d.x, d.y, d.z, d.w); }
float gs(vec2 d, vec2 r) { d /= r; return exp(-dot(d, d)); }
