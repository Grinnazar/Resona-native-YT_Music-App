in vec2 v_p, v_long;
flat in vec4 v_color;
flat in float v_kind;
out vec4 o_color;
void main() {
    int kind = int(v_kind + 0.5);
    float r = length(v_p), k = 0.0;
    if (kind == 0) {
        k = max(1.0 - r, 0.0);
        k = k * k * (0.35 + 0.65 * k);
    } else if (kind == 1 || kind == 2) {
        float e = max(abs(v_long.x) - v_long.y, 0.0), w = max(v_long.y > 0.0 ? abs(v_p.y) : r, 0.0);
        k = exp(-w * w * (kind == 1 ? 9.0 : 5.0)) * (1.0 - smoothstep(0.0, 1.0, e));
        if (kind == 2) k *= 0.25 + 0.75 * smoothstep(-1.0, 1.0, v_p.x);
        k *= 1.0 - smoothstep(0.8, 1.0, abs(v_p.y));
    } else if (kind == 3) {
        k = smoothstep(0.80, 0.93, r) * (1.0 - smoothstep(0.94, 1.0, r)) + 0.10 * smoothstep(0.3, 0.95, r) * (1.0 - smoothstep(0.95, 1.0, r));
    } else {
        float edge = 1.0 - abs(v_p.y);
        k = smoothstep(0.0, 0.7, edge) * (0.5 - 0.5 * v_p.x) * smoothstep(-1.0, -0.85, v_p.x);
    }
    o_color = vec4(v_color.rgb * k, 0.0);
}
