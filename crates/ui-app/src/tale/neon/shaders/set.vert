in vec4 a_0, a_1, a_2, a_3, a_4, a_5;
uniform vec4 own[2];
out vec3 v_at;
out vec3 v_n;
out vec4 v_uv;
out vec4 v_tint;
out vec4 v_la;
out vec4 v_lb;
flat out ivec4 v_id;
invariant gl_Position;

vec3 unfold(vec2 e) {
    e = mix(e, e - 256.0, step(127.5, e)) / 127.0;
    vec3 n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
    return normalize(n);
}

void main() {
    v_at = own[0].xyz + a_0.xyz * own[1].xyz;
    int w = int(a_0.w * 65535.0 + 0.5);
    v_n = unfold(a_1.xy);
    v_id = ivec4(w & 255, w >> 8, int(a_1.z + 0.5), int(a_1.w + 0.5));
    v_uv = a_2;
    v_tint = a_3;
    v_la = a_4;
    v_lb = a_5;
    gl_Position = place(v_at);
}
