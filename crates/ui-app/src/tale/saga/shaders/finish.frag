// From light to a photo of paper.
uniform sampler2D u_a, u_b;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;

// Even up to three quarters, then light rolls off softly and keeps its colour.
vec3 film(vec3 c) {
    float m = max(c.r, max(c.g, c.b));
    float t = m < 0.62 ? m : 0.62 + 0.38 * (1.0 - exp(-(m - 0.62) / 0.52));
    c *= t / max(m, 1e-4);
    return mix(c, vec3(t), 0.55 * smoothstep(1.2, 5.0, m));
}

void main() {
    vec4 look = g[45];
    vec2 uv = v_uv, d = uv - 0.5;
    vec3 c = texture(u_a, uv).rgb + texture(u_b, uv).rgb * 0.16 * look.y;
    c *= look.x * (1.0 - look.z * smoothstep(0.18, 0.95, dot(d, d) * 2.0));
    c = max(mix(vec3(luma(c)), c, look.w), 0.0);
    c = film(c);
    float punch = g[46].w;
    if (punch > 0.0) {
        // Printed in two colours for the length of a blow.
        float l = luma(c), k = smoothstep(0.17, 0.21, l);
        c = mix(c, mix(g[46].rgb, g[47].rgb, k) + smoothstep(0.50, 0.56, l) * (1.0 - g[47].rgb) * 0.9, punch);
    }
    vec4 t = g[48];
    if (t.z > 0.0) {
        // A calm place for the title.
        vec2 q = abs(v_uv - t.xy) / max(t.zw, 1e-3);
        c *= 1.0 - 0.72 * (1.0 - smoothstep(0.55, 1.35, length(pow(q, vec2(1.6)))));
    }
    c = pow(c, vec3(1.0 / 2.2));
    c += (hash(gl_FragCoord.xy + fract(TIME) * 61.0) - 0.5) * 0.018;
    o_color = vec4(c, 1.0);
}
