// A sheet of paper at its place. CHAIN: it follows a row of points. HALF: only one side of a cut.
// DEPTH: only its shape, for shadows. FACE: only which way it faces.
in vec3 a_0;
in vec4 a_1, a_2, a_3;
uniform sampler2D u_data;
uniform int u_base, u_step;
#ifdef HALF
out vec2 v_model;
flat out vec4 v_cut;
#endif
#ifndef DEPTH
out vec3 v_normal;
flat out vec4 v_tint;
#ifndef FACE
out vec3 v_at, v_along, v_high;
out vec4 v_color;
out vec2 v_uv, v_edge;
flat out float v_kind;
#endif
#endif

vec4 row(int i) { return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }

void main() {
    int at = u_base + gl_InstanceID * u_step;
    vec4 own = row(at + 1);
    vec3 p = a_0, x, y, z, w;
#ifdef CHAIN
    vec4 how = row(at + 2);
    int count = int(how.x + 0.5);
    float on = clamp(p.x, 0.0, 1.0), s = on * float(count - 1);
    int i = clamp(int(s), 0, count - 2);
    float t = s - float(i);
    vec4 a = row(at + 3 + max(i - 1, 0)), b = row(at + 3 + i), c = row(at + 4 + i), d = row(at + 3 + min(i + 2, count - 1));
    vec4 k2 = 2.0 * a - 5.0 * b + 4.0 * c - d, k3 = 3.0 * b - a - 3.0 * c + d;
    vec4 q = 0.5 * (2.0 * b + (c - a) * t + k2 * t * t + k3 * t * t * t);
    vec3 v = 0.5 * ((c - a) + 2.0 * k2 * t + 3.0 * k3 * t * t).xyz;
    x = normalize(v + vec3(1e-5, 0.0, 0.0));
    z = normalize(vec3(0.0, 0.0, 1.0) - x * x.z);
    y = cross(z, x);
    w = q.xyz + x * ((p.x - on) * how.z) + y * (p.y * q.w) + z * p.z + vec3(0.0, 0.0, how.y);
    p = vec3(p.x * how.z, p.y * q.w, p.z);
#else
    vec4 r0 = row(at + 2), r1 = row(at + 3), r2 = row(at + 4);
    w = vec3(dot(r0, vec4(p, 1.0)), dot(r1, vec4(p, 1.0)), dot(r2, vec4(p, 1.0)));
    x = vec3(r0.x, r1.x, r2.x);
    y = vec3(r0.y, r1.y, r2.y);
    z = vec3(r0.z, r1.z, r2.z);
#endif
    float soft = a_3.x * a_3.x * own.x;
    if (soft > 0.0) {
        float gust = sin(TIME * 1.1 + w.x * 0.45 + w.z * 0.3) * 0.5 + sin(TIME * 2.3 + w.x * 1.3 + own.w * 9.0) * 0.25 + 0.55;
        float swing = soft * (gust * WIND + BASS * 0.16 * sin(TIME * 7.0 + own.w * 40.0));
        w += vec3(swing, -abs(swing) * 0.22, swing * 0.25);
    }
    // A margin grows outwards from the outline and stays behind everything that belongs to it.
    float rim = max(-row(at).w, 0.0);
    if (rim > 0.0) {
        w += (normalize(x) * a_1.x + normalize(y) * a_1.y) * rim;
        w += normalize(w - EYE) * 0.17;
    }
    gl_Position = view(w);
#ifdef HALF
    v_model = a_0.xy;
    v_cut = row(at + 5);
#endif
#ifndef DEPTH
    vec3 n = rim > 0.0 ? vec3(0.0, 0.0, 1.0) : a_1.xyz;
    v_normal = normalize(x) * n.x + normalize(y) * n.y + normalize(z) * n.z;
    v_tint = row(at);
#ifndef FACE
    int kind = int(a_1.w * 127.0 + 0.5);
    bool lies = abs(n.z) < 0.3 && a_3.y < 0.5;
    v_at = w;
    v_along = normalize(x);
    v_high = normalize(lies ? z : y);
    vec2 uv = (lies ? p.xz : p.xy) * length(x) * own.z / 3.2;
    float number = a_3.w * 255.0 + floor(own.w * 97.0);
    if (kind != 2 && kind != 7 && kind != 4) uv = spin(hash(number) * 6.28) * uv;
    v_uv = (kind == 7 || kind == 4 ? uv.yx : uv) + vec2(hash(number + 3.7), hash(number + 9.1));
    v_kind = float(kind);
    v_color = vec4(lin(a_2.rgb) * v_tint.rgb, a_2.a * own.y);
    v_edge = a_3.yz;
#endif
#endif
}
