// The paper itself: its fibres, darker corners, and a calm place for the title.
void main() {
    vec2 c = vec2((v_p.x / WIDE) * 2.0 - 1.0, v_p.y / 500.0 - 1.0);
    float edge = dot(c * vec2(0.62, 0.70), c * vec2(0.62, 0.70));
    float dark = 0.46 * smoothstep(0.35, 1.05, edge);
    float fibre = hash(floor(v_p / max(PX, 0.8)) + floor(TIME * 9.0) * 0.0) - 0.5;
    float weave = cloud(v_p * vec2(2.3, 1.1)) - 0.5;
    float grain = fibre * 0.050 + weave * 0.075;
    vec4 t = g[12];
    if (t.z > 0.0) {
        vec2 q = (v_p - t.xy) / t.zw;
        float k = (1.0 - q.x * q.x * q.x * q.x) * (1.0 - q.y * q.y * q.y * q.y);
        if (abs(q.x) < 1.0 && abs(q.y) < 1.0) dark = 1.0 - (1.0 - dark) * (1.0 - 0.68 * smoothstep(0.0, 0.75, k));
    }
    float a = sat(dark + max(grain, 0.0));
    vec3 light = vec3(max(-grain, 0.0)) + FLASH * vec3(0.10, 0.09, 0.07);
    o_color = vec4(vec3(0.016, 0.016, 0.035) * dark + light * (1.0 - a), a);
}
