// Numbers that every shader knows, filled in by `numbers` in gpu.rs.
uniform vec4 g[50];
#define SIZE g[0].xy
#define TIME g[0].z
#define SEED g[0].w
#define BASS g[1].y
#define PULSE g[2].y
#define EYE g[11].xyz
#define HAZE g[12].rgb
#define DENSE g[12].w
#define CLEAR g[13].x
#define WIND g[13].y
#define LAMP_WIDE g[13].z
#define LAMP g[18].xyz
#define LAMP_COLOR g[23].rgb
#define BELOW g[24].rgb
#define ABOVE g[25].rgb
#define RIGHT g[26]
#define UP g[27]
#define AHEAD g[28].xyz
#define ASPECT g[28].w

float band(float x) { x = clamp(x, 0.0, 0.999) * 31.0; int i = int(x); int j = min(i + 1, 31); return mix(g[3 + (i >> 2)][i & 3], g[3 + (j >> 2)][j & 3], fract(x)); }
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec3 lin(vec3 c) { return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878); }
float luma(vec3 c) { return dot(c, vec3(0.25, 0.62, 0.13)); }
vec4 view(vec3 p) { return mat4(g[14], g[15], g[16], g[17]) * vec4(p, 1.0); }
mat2 spin(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
