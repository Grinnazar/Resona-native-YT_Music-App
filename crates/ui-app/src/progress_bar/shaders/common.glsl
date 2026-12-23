in vec2 v_uv;
out vec4 frag_color;

uniform sampler2D u_data;
uniform vec4 u_rect;     // (bar_u0, bar_u1, rail_v, bar_w_pt)
uniform vec2 u_size;     // (viewport_w_pt, viewport_h_pt)
uniform float u_progress;
uniform float u_time;
uniform vec4 u_audio;    // (rms, bass, mid, high)
uniform vec4 u_audio2;   // (heat, drop_flash, beat_pulse, hover_t)
uniform vec4 u_interact; // (hover_x_norm, dragging_t, is_playing, particle_count)
uniform vec4 u_accent;   // (primary_r, primary_g, primary_b, cap_recoil_x)
uniform vec4 u_extra;    // (cap_melt_heat, global_warmth, track_seed, master_alpha)

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

vec4 fetch_data(int x, int row) {
    return texelFetch(u_data, ivec2(clamp(x, 0, 255), clamp(row, 0, 3)), 0);
}

// Smoothly samples a 1D array stored in `row` across `count` elements at normalized `u` in [0, 1].
vec4 sample_row_linear(float u, int count, int row) {
    float f = clamp(u, 0.0, 1.0) * float(count - 1);
    int i0 = int(floor(f));
    int i1 = min(i0 + 1, count - 1);
    float frac = f - float(i0);
    return mix(fetch_data(i0, row), fetch_data(i1, row), frac);
}

float hash11(float p) {
    p = fract(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float noise2(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + vec2(1.0, 0.0));
    float c = hash21(i + vec2(0.0, 1.0));
    float d = hash21(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm3(vec2 p) {
    float v = 0.0;
    float a = 0.52;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 3; i++) {
        v += a * noise2(p);
        p = rot * p * 2.04 + vec2(17.1, 31.7);
        a *= 0.5;
    }
    return v;
}

float fbm4(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * noise2(p);
        p = rot * p * 2.03 + vec2(11.3, 27.9);
        a *= 0.5;
    }
    return v;
}

// Signed distance to a 2D line segment (returns vec2(distance, t_along_segment))
vec2 sd_segment_t(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return vec2(length(pa - ba * h), h);
}

float sd_segment(vec2 p, vec2 a, vec2 b) {
    return sd_segment_t(p, a, b).x;
}

// Signed distance to a rounded box centered at origin with half-extents `b` and corner radius `r`.
float sd_round_box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

// Physical blackbody incandescence ramp for lava, sparks, and tungsten filaments.
vec3 blackbody_ramp(float t) {
    t = clamp(t, 0.0, 1.4);
    vec3 c0 = vec3(0.14, 0.03, 0.02); // cooled basalt crust / dark tungsten
    vec3 c1 = vec3(0.75, 0.12, 0.03); // deep cherry ember
    vec3 c2 = vec3(1.00, 0.42, 0.06); // molten magma orange
    vec3 c3 = vec3(1.00, 0.78, 0.24); // warm amber gold
    vec3 c4 = vec3(1.00, 0.97, 0.82); // white-hot incandescent core
    if (t < 0.25) return mix(c0, c1, t / 0.25);
    if (t < 0.55) return mix(c1, c2, (t - 0.25) / 0.30);
    if (t < 0.88) return mix(c2, c3, (t - 0.55) / 0.33);
    return mix(c3, c4, clamp((t - 0.88) / 0.32, 0.0, 1.0));
}

// Soft feather near the outer viewport border so NO rectangular edge can ever appear.
float viewport_edge_fade() {
    vec2 px_pos = v_uv * u_size;
    float fx = smoothstep(0.0, 6.0, px_pos.x) * smoothstep(0.0, 6.0, u_size.x - px_pos.x);
    float fy = smoothstep(0.0, 6.0, px_pos.y) * smoothstep(0.0, 6.0, u_size.y - px_pos.y);
    return fx * fy;
}

// Soft shoulder tonemapping for additive glow so bright cores stay rich and smooth.
vec3 soft_hdr(vec3 c) {
    return c / (vec3(1.0) + c * 0.32);
}

// Composes premultiplied opaque/translucent surface + pure additive emissive bloom.
vec4 compose_output(vec3 solid_rgb, float solid_a, vec3 glow_rgb) {
    float fade = viewport_edge_fade() * u_extra.w;
    solid_a = clamp(solid_a, 0.0, 1.0) * fade;
    vec3 final_glow = soft_hdr(max(glow_rgb, vec3(0.0))) * fade;
    vec3 premul = clamp(solid_rgb, 0.0, 1.0) * solid_a + final_glow;
    return vec4(premul, solid_a);
}
