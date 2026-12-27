// Shared by every fragment shader of the custom progress bars.

in vec2 v_p;        // this pixel in points: x from the rail's left end, y up from the rail
out vec4 frag;

uniform sampler2D u_rows;    // lines of numbers, 256 per row
uniform sampler2D u_field;   // smooth grid (liquid, smoke)
uniform sampler2D u_pixels;  // pixel art
uniform vec4 u[12];

#define BAR_W   u[0].x
#define UP      u[0].y
#define DOWN    u[0].z
#define SIDE    u[0].w
#define HEAD    u[1].x
#define TIME    u[1].y
#define SEED    u[1].z
#define PX      u[1].w   // size of a screen pixel in points
#define RMS     u[2].x
#define BASS    u[2].y
#define MID     u[2].z
#define HIGH    u[2].w
#define LOUD    u[3].x
#define HEAT    u[3].y
#define FLASH   u[3].z
#define PULSE   u[3].w
#define HOVER_X u[4].x
#define HOVER   u[4].y
#define DRAG    u[4].z
#define FADE    u[4].w
#define ACCENT  u[5].rgb
#define KNOB_A  u[6]
#define KNOB_B  u[7]
#define FIELD_RECT  u[8] // x, y, width, height in points
#define PIXELS_RECT u[9]

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

float sat(float x) { return clamp(x, 0.0, 1.0); }
vec3 sat3(vec3 x) { return clamp(x, 0.0, 1.0); }

float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

float hash21(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
               mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), f.x), f.y);
}

float fbm(vec2 p) {
    float v = 0.0, a = 0.5;
    for (int i = 0; i < 4; i++) {
        v += a * noise(p);
        p = mat2(1.62, -1.22, 1.22, 1.62) * p + vec2(11.3, 27.9);
        a *= 0.5;
    }
    return v;
}

// Value of a row at t in [0, 1], interpolated.
vec4 row(int line, float t) {
    float f = sat(t) * 255.0;
    int i = int(f);
    return mix(texelFetch(u_rows, ivec2(i, line), 0), texelFetch(u_rows, ivec2(min(i + 1, 255), line), 0), fract(f));
}

vec4 row_at(int line, int i) { return texelFetch(u_rows, ivec2(i, line), 0); }

// Field value at a point, smoother than plain linear filtering.
vec4 field(vec2 p) {
    vec2 size = vec2(textureSize(u_field, 0));
    vec2 t = (p - FIELD_RECT.xy) / FIELD_RECT.zw * size - 0.5;
    vec2 i = floor(t);
    vec2 f = t - i;
    vec2 w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0;
    vec2 w1 = 2.0 / 3.0 - f * f * (1.0 - 0.5 * f);
    vec2 w3 = f * f * f / 6.0;
    vec2 w2 = 1.0 - w0 - w1 - w3;
    vec2 a = (i + w1 / (w0 + w1) - 0.5) / size;
    vec2 b = (i + w3 / (w2 + w3) + 1.5) / size;
    vec2 ga = w0 + w1, gb = w2 + w3;
    return (texture(u_field, a) * ga.x + texture(u_field, vec2(b.x, a.y)) * gb.x) * ga.y
         + (texture(u_field, vec2(a.x, b.y)) * ga.x + texture(u_field, b) * gb.x) * gb.y;
}

// Distance to a rounded box around the origin.
float box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

float segment(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a, ba = b - a;
    return length(pa - ba * sat(dot(pa, ba) / max(dot(ba, ba), 1e-6)));
}

// 1 inside of a shape, 0 outside, with a clean edge at any screen resolution.
float cover(float distance) { return sat(0.5 - distance / PX); }

vec3 hue(float h) {
    return sat3(abs(fract(h + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0);
}

// Glow of hot things: dark red, orange, yellow, white.
vec3 blackbody(float t) {
    t = clamp(t, 0.0, 1.4);
    if (t < 0.25) return mix(vec3(0.14, 0.03, 0.02), vec3(0.75, 0.12, 0.03), t / 0.25);
    if (t < 0.55) return mix(vec3(0.75, 0.12, 0.03), vec3(1.0, 0.42, 0.06), (t - 0.25) / 0.30);
    if (t < 0.88) return mix(vec3(1.0, 0.42, 0.06), vec3(1.0, 0.78, 0.24), (t - 0.55) / 0.33);
    return mix(vec3(1.0, 0.78, 0.24), vec3(1.0, 0.97, 0.82), sat((t - 0.88) / 0.32));
}

// Fades out towards the border of the drawing area, so nothing ever ends in a straight cut.
float border_fade() {
    float x = min(v_p.x + SIDE, BAR_W + SIDE - v_p.x);
    float top = UP - v_p.y, bottom = v_p.y + DOWN;
    return smoothstep(0.0, 8.0, x) * smoothstep(0.0, 11.0, top) * smoothstep(0.0, 5.0, bottom) * FADE;
}

// Keeps bright light rich instead of clipping it to white.
vec3 shoulder(vec3 c) { return c / (1.0 + c * 0.30); }

// `solid` covers what is behind it by `a`; `light` is added on top.
void finish(vec3 solid, float a, vec3 light) {
    float k = border_fade();
    a = sat(a) * k;
    frag = vec4(sat3(solid) * a + shoulder(max(light, 0.0)) * k, a);
}
