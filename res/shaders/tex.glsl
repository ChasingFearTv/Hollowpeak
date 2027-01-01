layout(binding = 0) uniform sampler2DArray uTex;
layout(binding = 1) uniform sampler2D uPaint;     // tileable noise: r clouds, g cell edges, b brush strokes, a grain
layout(binding = 2) uniform sampler2DArrayShadow uShadow;
layout(binding = 3) uniform sampler2D uDepth;
layout(binding = 4) uniform sampler2D uG0;        // albedo, material
layout(binding = 5) uniform sampler2D uG1;        // normal (octahedral), glow, occlusion
layout(binding = 6) uniform sampler2D uG2;        // sky, warm, cool light, gloss
layout(binding = 41) uniform sampler2D uG3;       // reflectance or metal, porosity or light inside, wetness, whether these count
layout(binding = 7) uniform sampler2D uAO;
layout(binding = 8) uniform sampler2D uGI;
layout(binding = 9) uniform sampler2D uCloud;
layout(binding = 11) uniform sampler2D uScene;
layout(binding = 12) uniform sampler2D uDepthC;
layout(binding = 13) uniform usampler3D uVox;  // voxel ids, 256 x 512 x 256 window around the camera, axes y, x, z
layout(binding = 14) uniform sampler3D uDen;   // smooth ground density
layout(binding = 15) uniform usampler3D uBrick;
layout(binding = 16) uniform sampler2D uHist;
layout(binding = 17) uniform usampler2D uMask;    // which near chunks (1), 256 m tiles (2) and 1024 m tiles (4) are loaded
// Distant land gives way wherever a finer ring is finished
bool covered(vec3 rel, int lod) { if (lod == 0) return false; float d = length(rel.xz); ivec2 c = (uCamI.xz + ivec2(floor(rel.xz + uCamF.xz))) >> 5; if (d < 900. && (texelFetch(uMask, c & 63, 0).r & 1u) != 0u) return true; if (lod > 1 && d < 6000. && (texelFetch(uMask, c >> 3 & 63, 0).r & 2u) != 0u) return true; return lod > 2 && (texelFetch(uMask, c >> 5 & 63, 0).r & 4u) != 0u; }

layout(binding = 19) uniform sampler2D uCloudSh;
layout(binding = 20) uniform sampler3D uNoise3;
layout(binding = 21) uniform sampler2D uHiZ;
layout(binding = 22) uniform sampler2D uRTS;      // ray-traced sun visibility
layout(binding = 23) uniform sampler3D uLit;      // flood-filled light: sky, warm, cool, open. Axes are y, x, z
const int M_GROUND = 1, M_FOLIAGE = 2, M_BLOCK = 3, M_CRYSTAL = 4, M_GLOSS = 5, M_BODY = 6, M_GLOW = 7, M_SKIN = 8;
