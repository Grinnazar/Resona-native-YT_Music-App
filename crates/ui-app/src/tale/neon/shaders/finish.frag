// From light to a picture: glow, broken lines, film colours and grain.
uniform sampler2D u_mirror, u_other, u_noise;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;

vec3 film(vec3 c) {
    // Bright light turns white slowly and keeps its colour for long, as in photos of neon signs.
    float m = max(c.r, max(c.g, c.b));
    vec3 h = c / max(m, 1e-4);
    float t = 1.0 - exp(-m * 1.18);
    vec3 a = h * t, b = 1.0 - exp(-c * 0.95);
    c = mix(a, b, 0.45 + 0.35 * smoothstep(1.0, 6.0, m));
    return c * c * (3.0 - 2.0 * c) * 0.28 + c * 0.72;
}

void main() {
    vec2 uv = v_uv;
    vec4 look = g[99], more = g[100];
    float glitch = look.z;
    if (glitch > 0.0) {
        float t = floor(TIME * 18.0), row = floor(uv.y * mix(14.0, 60.0, hash(t)));
        uv.x += step(hash(row + t * 1.3), glitch * 0.35) * (hash(row * 1.9 + t) - 0.5) * 0.14 * glitch;
        vec2 box = floor(uv * vec2(9.0 * ASPECT, 12.0));
        if (hash(box + t) < glitch * 0.06) uv += (hash2(box + t * 3.0) - 0.5) * 0.12;
    }
    if (more.y > 0.0) {
        vec2 n = vec2(ASPECT, 1.0) * mix(300.0, 90.0, more.y);
        uv = mix(uv, (floor(uv * n) + 0.5) / n, step(0.02, more.y));
    }
    vec2 d = uv - 0.5;
    vec2 part = d * dot(d, d) * 0.010 * more.x + vec2(0.006 * glitch, 0.0);
    vec3 c = vec3(texture(u_mirror, uv + part).r, texture(u_mirror, uv).g, texture(u_mirror, uv - part).b);
    if (look.w > 0.0) {
        // Bright columns melt downwards. Every dot starts a little elsewhere, so there are no steps.
        float x = (floor(uv.x * SIZE.x / 2.0) + 0.5) * 2.0 / SIZE.x, long_ = look.w * 0.30 * (0.15 + 0.85 * hash(floor(uv.x * 70.0) + floor(TIME * 3.0)));
        float start = hash(gl_FragCoord.xy + fract(TIME) * 61.0);
        vec3 best = vec3(0.0);
        for (int i = 0; i < 14; i++) {
            float s = (float(i) + start) / 14.0;
            vec3 e = texture(u_mirror, vec2(x, uv.y + s * long_)).rgb;
            best = max(best, e * (1.0 - s) * (1.0 - s * 0.4) * smoothstep(0.55, 1.1, luma(e)));
        }
        c = max(c, best * 0.8);
    }
    vec3 bloom = texture(u_other, uv).rgb;
    c = c + bloom * 0.115 * look.y;
    c *= look.x * (1.0 - 0.55 * smoothstep(0.25, 0.95, dot(d, d) * 2.0));
    // Shadows are never quite black in a city.
    float dark = max(c.r, max(c.g, c.b));
    c *= dark / (dark + 0.016);
    c = film(c + vec3(0.0012, 0.0010, 0.0034));
    if (more.y > 0.0) {
        vec2 n = vec2(ASPECT, 1.0) * mix(300.0, 90.0, more.y), f = fract(v_uv * n) - 0.5;
        c *= mix(1.0, smoothstep(0.55, 0.30, length(f)) * 1.8, smoothstep(0.0, 0.3, more.y));
    }
    vec4 t = g[102];
    if (t.z > 0.0) {
        // A calm place for the title.
        vec2 q = abs(v_uv - t.xy) / max(t.zw, 1e-3);
        c *= 1.0 - 0.72 * (1.0 - smoothstep(0.55, 1.35, length(pow(q, vec2(1.6)))));
    }
    c = pow(max(c, 0.0), vec3(1.0 / 2.2));
    float grain = texture(u_noise, v_uv * own.xy / 256.0 + fract(TIME * vec2(7.13, 3.71))).b - 0.5;
    c += grain * 0.030 * (1.0 - 0.6 * luma(c));
    o_color = vec4(c, 1.0);
}
