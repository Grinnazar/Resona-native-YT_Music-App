// Pond: glass trough, simulated water with sunken light, warm light from the lanterns.
// Row 0: surface height, light on the ground. Row 1: lanterns (x, y, brightness).

void main() {
    vec2 p = v_p;
    float ground = -KNOB_A.x;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;

    // Glass trough over the whole length of the song.
    vec2 mid = vec2(BAR_W * 0.5, ground + 13.5);
    float glass = box(p - mid, vec2(BAR_W * 0.5 + 3.0, 16.0), 6.0);
    float open_top = smoothstep(7.5, -1.0, p.y);
    float wall = cover(abs(glass + 0.7) - 0.6) * open_top;
    float inner = cover(glass + 1.0) * open_top;
    solid = vec3(0.02, 0.06, 0.08);
    a = inner * 0.42;

    // Wet ground where the pond has not arrived yet.
    float dry = inner * smoothstep(ground + 6.0, ground, p.y);
    float shine = noise(vec2(p.x * 0.11, 3.0)) * noise(vec2(p.x * 0.5, TIME * 0.3));
    light += dry * vec3(0.05, 0.11, 0.12) * (0.4 + 1.6 * shine);

    vec4 f = field(p);
    float amount = f.r;
    float edge = max(fwidth(amount), 0.02);
    float water = smoothstep(0.5 - edge, 0.5 + edge, amount) * step(ground - 0.8, p.y) * cover(glass + 1.2 - 60.0 * step(ground + 4.0, p.y));
    if (water > 0.001) {
        vec2 e = vec2(1.6, 0.0);
        vec2 grad = vec2(field(p + e.xy).r - field(p - e.xy).r, field(p + e.yx).r - field(p - e.yx).r) / 3.2;
        float top = row(0, p.x / BAR_W).x;
        float depth = max(top - p.y, 0.0);
        float thin = 1.0 - smoothstep(0.5, 0.98, amount);        // edge of the body, thin drops
        float drop = smoothstep(1.0, 5.0, p.y - top);            // in the air

        vec3 shallow = vec3(0.16, 0.66, 0.66), deep = vec3(0.010, 0.13, 0.20);
        vec3 c = mix(shallow, deep, 1.0 - exp(-depth * 0.20));
        c += vec3(0.10, 0.34, 0.32) * exp(-pow((depth - 1.6) * 0.55, 2.0)); // light held right below the surface
        c = mix(c, vec3(0.36, 0.86, 0.86), drop * 0.75);
        c += (f.b - 0.5) * 0.06;

        // Light that the waves focus on their way down, broken up by the moving water itself.
        float lean = (noise(vec2(p.x * 0.09, p.y * 0.13 + TIME * 0.35)) - 0.5) * depth * 0.5;
        float ray = row(0, (p.x - depth * 0.22 + lean) / BAR_W).y;
        float web = noise(p * 0.42 + vec2(f.b * 5.0, TIME * 0.6));
        c += vec3(0.24, 0.54, 0.46) * max(ray - 0.90, 0.0) * smoothstep(0.0, 6.0, depth) * (0.55 + 0.9 * web);

        // Lantern light sinks into the water and breaks on the waves.
        for (int i = 0; i < int(KNOB_A.y); i++) {
            vec4 l = row_at(1, i);
            vec2 d = p - l.xy;
            d.x += grad.x * 26.0 + (noise(vec2(p.x * 0.4, p.y * 0.35 - TIME * 1.3)) - 0.5) * (2.0 + depth * 0.5);
            c += vec3(1.0, 0.52, 0.17) * l.z * (0.62 * exp(-d.x * d.x * 0.035) * exp(-depth * 0.085) + 0.18 * exp(-abs(d.x) * 0.05));
        }

        vec3 n = normalize(vec3(-grad * 7.0, 1.0));
        float rim = thin * smoothstep(0.0, 0.10, length(grad));
        c += vec3(0.50, 0.86, 0.88) * rim * (0.16 + 0.80 * sat(n.y));
        c += pow(sat(dot(n, normalize(vec3(-0.35, 0.80, 0.52)))), 40.0) * 0.9;

        // Foam: bubbles in fast water.
        float froth = f.g * (0.45 + 0.9 * noise(p * 0.75 + f.b * 4.0));
        c = mix(c, vec3(0.90, 1.0, 0.99), sat(froth * 0.85 - 0.12));

        float body = mix(0.66, 0.92, sat(depth / 13.0) * 0.6 + thin + froth);
        solid = mix(solid, c, body / max(body + a * (1.0 - body), 1e-3));
        a = mix(a, body + a * (1.0 - body), water);
        light += vec3(0.02, 0.10, 0.10) * water * (0.5 + BASS);
    }

    // Glass on top of everything: thin bright outline and a soft reflection.
    light += wall * vec3(0.26, 0.42, 0.46) * (0.45 + 0.55 * smoothstep(-12.0, 6.0, p.y));
    float streak = inner * smoothstep(1.2, 0.0, abs(p.y - ground - 2.2)) * (0.35 + 0.65 * noise(vec2(p.x * 0.03, 1.0)));
    light += streak * vec3(0.10, 0.16, 0.17);
    finish(solid, a, light);
}
