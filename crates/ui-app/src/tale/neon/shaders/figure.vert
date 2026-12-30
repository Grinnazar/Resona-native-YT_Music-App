// Somebody with bones. Fur is drawn as a stack of thin shells, one instance each.
uniform sampler2D u_data;
uniform int u_base;
// Rows from one of a crowd to the next; 0 when there is only one.
uniform int u_step;
uniform vec4 own[3];
in vec4 a_0, a_1, a_3, a_4, a_5, a_6;
in vec2 a_2;
out vec3 v_at;
out vec3 v_n;
out vec3 v_comb;
out vec2 v_uv;
out vec4 v_tint;
out vec4 v_mat;
flat out int v_kind;
flat out float v_shell;
flat out int v_base;

vec4 row(int i) { i += u_base + gl_InstanceID * u_step; return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }

vec3 unfold(vec2 e) {
    e = mix(e, e - 256.0, step(127.5, e)) / 127.0;
    vec3 n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
    return normalize(n);
}

void main() {
    vec4 p = vec4(own[0].xyz + a_0.xyz * own[1].xyz, 1.0);
    int w = int(a_0.w * 65535.0 + 0.5);
    v_kind = w & 255;
    // How flat the hair lies, and how long it is.
    float flat_ = float(w >> 8) / 255.0, long_ = a_4.w * 0.0165;
    mat3x4 m = mat3x4(0.0);
    for (int i = 0; i < 4; i++) {
        float k = a_6[i];
        if (k <= 0.0) continue;
        int b = 8 + int(a_5[i] + 0.5) * 3;
        m += mat3x4(row(b), row(b + 1), row(b + 2)) * k;
    }
    vec3 n = normalize(vec4(unfold(a_1.xy), 0.0) * m), comb = normalize(vec4(unfold(a_1.zw), 0.0) * m);
    v_at = p * m;
    v_base = u_base + gl_InstanceID * u_step;
    v_shell = u_step > 0 ? 0.0 : float(gl_InstanceID) / max(own[0].w, 1.0);
    if (v_kind == 1) {
        // Longer hair bends further towards the way it was combed.
        vec3 way = normalize(mix(n, comb, flat_ * (0.45 + 0.5 * v_shell)));
        v_at += way * long_ * v_shell;
    }
    v_n = n;
    v_comb = comb;
    v_uv = mix(own[2].xy, own[2].zw, a_2);
    v_tint = a_3;
    v_mat = a_4;
    gl_Position = place(v_at);
}
