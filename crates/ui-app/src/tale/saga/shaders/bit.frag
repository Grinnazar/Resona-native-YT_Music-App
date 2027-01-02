in vec2 v_p;
in vec3 v_at, v_normal;
flat in vec4 v_color;
flat in vec2 v_kind;
out vec4 o_color;
void main() {
    int kind = int(v_kind.x + 0.5);
    vec2 p = v_p;
    float s = v_kind.y, d = 1.0;
    if (kind == 0) {
        // Torn: no two alike.
        float a = atan(p.y, p.x), k = floor(a / 1.2566 + s * 5.0), r = 0.45 + 0.5 * hash(k + s * 37.0), q = 0.45 + 0.5 * hash(k + 1.0 + s * 37.0);
        d = mix(r, q, fract(a / 1.2566 + s * 5.0)) - length(p);
    } else if (kind == 1) {
        d = 0.42 * (1.0 - p.x * p.x) * (1.0 - 0.35 * p.x) - abs(p.y);
    } else if (kind == 2) {
        // A snow flake cut from folded paper.
        float a = abs(mod(atan(p.y, p.x), 1.0472) - 0.5236), r = length(p);
        vec2 q = r * vec2(cos(a), sin(a));
        float arm = 0.10 - q.y, side = 0.075 - abs(fract(q.x * (2.0 + floor(s * 2.99))) - 0.5) * 0.5 + (0.20 - q.y) * 0.32;
        d = min(max(arm, min(side, 0.30 * (1.0 - r) + 0.10 - q.y)), 0.97 - r);
    } else if (kind == 3) {
        d = 0.9 - length(p);
    } else if (kind == 4) {
        d = 0.24 * sqrt(max(1.0 - p.x * p.x, 0.0)) * (1.0 + 0.4 * sin(p.x * 21.0 + abs(p.y) * 16.0)) - abs(p.y + 0.22 * p.x * p.x - 0.1);
    } else {
        d = 0.8 * (1.0 - p.x * p.x) - abs(p.y);
    }
    float edge = fwidth(d), k = clamp(d / max(edge, 1e-4) + 0.5, 0.0, 1.0);
    if (k < 0.03) discard;
    vec3 see = normalize(EYE - v_at), n = normalize(v_normal);
    if (dot(n, see) < 0.0) n = -n;
    vec3 l = normalize(LAMP - v_at);
    vec3 c = v_color.rgb * (LAMP_COLOR * (max(dot(n, l), 0.0) * 0.8 + 0.12) + mix(BELOW, ABOVE, n.y * 0.5 + 0.5)) * mix(0.82, 1.0, smoothstep(0.0, 0.12, d));
    for (int i = 0; i < 8; i++) {
        vec4 a = g[29 + i * 2];
        if (a.w <= 0.0) break;
        float q = distance(a.xyz, v_at) / a.w;
        if (q < 1.0) c += v_color.rgb * g[30 + i * 2].rgb * (1.0 - q * q) * (1.0 - q * q) / (1.0 + 14.0 * q * q) * 0.7;
    }
    c += v_color.rgb * v_color.a;
    c = mix(c, HAZE, (1.0 - exp(-max(distance(EYE, v_at) - CLEAR, 0.0) * DENSE)) * (1.0 - min(v_color.a, 1.0)));
    o_color = vec4(c, k);
}
