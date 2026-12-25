// Shared by every stage program. World space: x right, y up, z into the scene, metres.
layout(std140) uniform Globals { vec4 G[48]; };

uniform sampler2D u_noise2;     // fbm, Worley F1, Worley edge, cell id (tiling)
uniform sampler3D u_noise3;     // cloud shape, erosion, fbm, fine Worley (tiling)

#define U_TIME      G[0].x
#define U_BEAT      G[0].y
#define U_ASPECT    G[0].z
#define U_SEED      G[0].w
#define U_AUDIO     G[1]        /* rms bass mid high */
#define U_INTENSITY G[2].x
#define U_KICK      G[2].y
#define U_SNARE     G[2].z
#define U_VEIN      G[3].x
#define U_REACH     G[3].y
#define U_ERUPT     G[3].z
#define U_PLUME     G[3].w
#define U_FLASH     G[4].x
#define U_PROGRESS  G[4].y
#define U_EXPOSURE  G[4].z
#define U_FOUNTAIN  G[4].w
#define U_CAM       G[5].xyz
#define U_TANF      G[5].w
#define U_RIGHT     G[6].xyz
#define U_NEAR      G[6].w
#define U_UP        G[7].xyz
#define U_FAR       G[7].w
#define U_FWD       G[8].xyz
#define U_MIRROR    G[8].w
#define U_CRATER    G[9].xyz
#define U_CRATER_GLOW G[9].w
#define U_MOON_DIR  G[10].xyz
#define U_MOON_SIZE G[10].w
#define U_MOON_COL  G[11].rgb
#define U_ECLIPSE   G[11].w
#define U_ZENITH    G[12].rgb
#define U_STARS     G[12].w
#define U_HORIZON   G[13].rgb
#define U_HAZE      G[13].w
#define U_FOG_COOL  G[14].rgb
#define U_FOG       G[14].w
#define U_ACCENT    G[15].rgb
#define U_LAKE_HEAT G[15].w
#define U_BOLT_COL  G[19].rgb
#define U_RES       G[26].xy
#define U_OUT       G[26].zw

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

float sat(float x) { return clamp(x, 0.0, 1.0); }

vec4 project(vec3 wp) {
    vec3 d = wp - U_CAM;
    vec3 v = vec3(dot(d, U_RIGHT) * U_MIRROR, dot(d, U_UP), dot(d, U_FWD));
    float n = U_NEAR, f = U_FAR;
    return vec4(v.x / (U_ASPECT * U_TANF), v.y / U_TANF, v.z * (f + n) / (f - n) - 2.0 * f * n / (f - n), v.z);
}

vec3 view_ray(vec2 uv) {
    vec2 ndc = uv * 2.0 - 1.0;
    return normalize(U_FWD + U_RIGHT * (ndc.x * U_ASPECT * U_TANF * U_MIRROR) + U_UP * (ndc.y * U_TANF));
}

float linear_depth(float d) {
    float n = U_NEAR, f = U_FAR;
    return 2.0 * n * f / (f + n - (d * 2.0 - 1.0) * (f - n));
}

float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}
vec2 hash22(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}
vec4 hash41(float p) {
    vec4 q = fract(vec4(p) * vec4(0.1031, 0.1030, 0.0973, 0.1099));
    q += dot(q, q.wzxy + 33.33);
    return fract((q.xxyz + q.yzzw) * q.zywx);
}

// Incandescence: dull crimson -> orange -> yellow-white. HDR, t in [0, ~1.5].
vec3 heat(float t) {
    t = max(t, 0.0);
    float t2 = t * t;
    return vec3(1.85 * t * sqrt(t), 0.58 * t2 * t, 0.17 * t2 * t2 * t);
}
