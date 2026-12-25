in vec2 v_q;
flat in vec4 v_e;
flat in vec4 v_col;
flat in float v_kind;
out vec4 frag;

void main() {
    float r2 = dot(v_q, v_q);
    if (v_kind < 0.5) {
        // Spark: hot head, cooling tail.
        float body = exp(-v_q.x * v_q.x * 5.0) * smoothstep(1.0, 0.35, abs(v_q.y));
        float head = 0.45 + 0.55 * smoothstep(-1.0, 0.9, v_q.y);
        frag = vec4(v_col.rgb * body * head * v_col.a, 0.0);
    } else if (v_kind < 1.5) {
        // Flame tongue: noise scrolls upward and eats the sprite away with age.
        vec2 p = v_q * vec2(0.30, 0.24) + vec2(v_e.y * 7.0, v_e.y * 3.0 - U_TIME * 0.9 - v_e.x * 0.3);
        float n = texture(u_noise2, p).r * 0.65 + texture(u_noise2, p * 2.3 + 0.3).r * 0.35;
        float taper = mix(1.0, 0.25, sat(v_q.y * 0.5 + 0.5));
        float shape = 1.0 - smoothstep(0.0, 1.0, length(vec2(v_q.x / taper, v_q.y * 0.95)));
        float f = smoothstep(0.32 + 0.45 * v_e.x, 0.95, shape + n * 0.75 - 0.18);
        float core = smoothstep(0.35, 1.0, f);
        vec3 c = mix(heat(0.46), heat(1.02), core) * v_col.rgb;
        frag = vec4(c * f * v_col.a, f * 0.18 * v_col.a);
    } else if (v_kind < 2.5) {
        // Smoke puff with cheap self-lighting from below.
        float ca = cos(v_e.z), sa = sin(v_e.z);
        vec2 q = mat2(ca, -sa, sa, ca) * v_q;
        float n = texture(u_noise2, q * 0.17 + v_e.y * 5.0).r * 0.6 + texture(u_noise2, q * 0.42 - v_e.y * 3.0 + U_TIME * 0.01).r * 0.4;
        float a = smoothstep(1.0, 0.15, sqrt(r2) + (0.5 - n) * 1.1) * smoothstep(0.25, 0.65, n + 0.15);
        float under = sat(0.55 - 0.5 * v_q.y + (n - 0.5));
        a *= v_col.a;
        frag = vec4(v_col.rgb * (0.35 + 1.1 * under) * a, a);
    } else if (v_kind < 3.5) {
        float n = texture(u_noise2, v_q * 0.2 + v_e.y * 9.0).r;
        float a = smoothstep(1.0, 0.55, sqrt(r2) + (0.5 - n) * 1.4) * v_col.a;
        frag = vec4(v_col.rgb * a, a);
    } else {
        float g = exp(-r2 * 3.5) * (1.0 - r2 * 0.5);
        frag = vec4(v_col.rgb * max(g, 0.0) * step(r2, 1.0) * v_col.a, 0.0);
    }
}
