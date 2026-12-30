// Numbers that every shader knows, filled in by `numbers` in gpu.rs.
uniform vec4 g[107];
#define SIZE g[0].xy
#define TIME g[0].z
#define SEED g[0].w
#define RMS g[1].x
#define BASS g[1].y
#define MID g[1].z
#define HIGH g[1].w
#define LEVEL g[2].x
#define PULSE g[2].y
#define FLASH g[2].z
#define HEAT g[2].w
#define EYE g[11].xyz
#define FLIP (g[11].w > 0.5)
#define FOG g[12]
#define WET g[13].x
#define RAIN g[13].y
#define FLOOR g[13].z
#define SKY int(g[13].w + 0.5)
#define KNOB(i) g[14 + (i)]
#define LAMP(i) g[22 + (i)]
#define RIGHT g[96]
#define UP g[97]
#define AHEAD g[98]
#define ASPECT g[98].w
#define HAZE g[103]
#define BELOW g[104].rgb
#define ABOVE g[105].rgb
#define SUN g[106]

float aux(int i) { return g[18 + (i >> 2)][i & 3]; }
float band(float x) { x = clamp(x, 0.0, 0.999) * 31.0; int i = int(x); int j = min(i + 1, 31); return mix(g[3 + (i >> 2)][i & 3], g[3 + (j >> 2)][j & 3], fract(x)); }
float wave(float x) { x = clamp(x, 0.0, 0.999) * 63.0; int i = int(x); int j = min(i + 1, 63); return mix(g[76 + (i >> 2)][i & 3], g[76 + (j >> 2)][j & 3], fract(x)); }
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec2 hash2(vec2 p) { vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973)); q += dot(q, q.yzx + 33.33); return fract((q.xx + q.yz) * q.zy); }
vec3 lin(vec3 c) { return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878); }
float luma(vec3 c) { return dot(c, vec3(0.25, 0.6, 0.15)); }
vec3 hue(float h) { return clamp(abs(fract(h + vec3(0.0, 0.667, 0.333)) * 6.0 - 3.0) - 1.0, 0.0, 1.0); }
mat2 spin(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
vec3 turn(vec4 q, vec3 v) { return v + 2.0 * cross(q.yzw, cross(q.yzw, v) + q.x * v); }
vec4 place(vec3 p) { return mat4(g[92], g[93], g[94], g[95]) * vec4(p, 1.0); }
// Noise that is stretched a lot: only its large shapes, without corners.
vec4 soft(sampler2D t, vec2 p, int lod) { vec2 s = vec2(textureSize(t, lod)); p = p * s + 0.5; vec2 i = floor(p), f = p - i; f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); return textureLod(t, (i + f - 0.5) / s, float(lod)); }
