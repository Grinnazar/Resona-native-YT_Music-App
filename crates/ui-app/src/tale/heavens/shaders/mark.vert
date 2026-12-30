uniform sampler2D u_marks;
uniform int u_base;
out vec2 v_p;
out vec2 v_q;               // along the thing and across it, in units
flat out vec4 v_a, v_b, v_c; // sizes, colour, the rest
flat out vec2 v_len;        // length, pixel size
vec4 get(int i, int k) { return texelFetch(u_marks, ivec2((i % 256) * 4 + k, i / 256), 0); }
void main() {
    int i = u_base + gl_InstanceID;
    vec4 at = get(i, 0);
    v_a = get(i, 1); v_b = get(i, 2); v_c = get(i, 3);
    vec2 a = at.xy, b = at.zw, d = b - a;
    float len = length(d), kind = v_a.z, px = PX / EYE.z;
    vec2 dir = len > 1e-4 ? d / len : vec2(1.0, 0.0), side = vec2(-dir.y, dir.x);
    vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1), q;
    float e = px * 1.5;
    if (kind < 0.5) {
        float r = max(max(v_a.x, v_a.y), px * 0.5) + e;
        q = mix(vec2(-r), vec2(len + r, r), c);
    } else if (kind > 4.5 && kind < 5.5) {
        // Printed plate: v_q is the place on the plate.
        float half_w = v_a.x;
        vec2 p = a + dir * len * c.y - side * half_w * (c.x * 2.0 - 1.0);
        // The wave of the water moves what is far from the line more.
        if (MIRROR.x > 0.0) p.x += MIRROR.y * sin(p.y * 0.19 + TIME * 2.1) * 0.5;
        v_q = v_c.xy + v_c.zw * vec2(c.x, 1.0 - c.y);
        v_len = vec2(len, px);
        v_p = seen(p);
        gl_Position = place(v_p);
        return;
    } else if (kind > 3.5 && kind < 4.5 || kind > 5.5 && kind < 6.5) {
        float r = v_a.x + e;
        q = mix(vec2(-e, -r), vec2(len + e, r), c);
    } else {
        float r = kind > 1.5 && kind < 2.5 ? v_a.y : kind > 2.5 && kind < 3.5 ? v_a.x + v_a.y : v_a.x;
        q = (c * 2.0 - 1.0) * (r + e);
        dir = vec2(1.0, 0.0); side = vec2(0.0, 1.0);
        if (kind > 2.5 && kind < 3.5) q.y *= min(v_c.x + 0.25, 1.0);
    }
    v_q = q;
    v_len = vec2(len, px);
    v_p = seen(a + dir * q.x + side * q.y);
    gl_Position = place(v_p);
}
