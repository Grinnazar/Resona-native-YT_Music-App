// Molten rock. The field holds (amount, temperature, grain, speed) of the simulated lava.
// Row 0: surface height, -, temperature of the rock below.

float ridge(vec2 p) { return 1.0 - abs(noise(p) * 2.0 - 1.0); }

void main() {
    vec2 p = v_p;
    float ground = -KNOB_A.x;
    vec4 line = row(0, p.x / BAR_W);
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;

    // Bed of basalt over the whole length of the song.
    float ends = min(p.x + 5.0, BAR_W + 5.0 - p.x);
    float shape = fbm(vec2(p.x * 0.13, SEED * 90.0));
    float fine = noise(vec2(p.x * 0.7, SEED * 31.0));
    float bed_top = ground + 1.6 + (shape - 0.5) * 4.5 + fine * 1.4;
    float bed_low = ground - 6.0 - (noise(vec2(p.x * 0.10, SEED * 17.0)) - 0.4) * 5.0 - fine * 1.2;
    float taper = smoothstep(0.0, 9.0, ends);
    float rock = cover(p.y - mix(ground - 2.0, bed_top, taper)) * cover(mix(ground - 2.0, bed_low, taper) - p.y) * step(0.0, ends);
    if (rock > 0.0) {
        vec2 q = p * vec2(0.20, 0.26) + SEED * 40.0;
        float n = fbm(q), up = fbm(q + vec2(0.05, 0.16));
        vec3 stone = vec3(0.145, 0.125, 0.135) * (0.55 + 0.9 * n) * (1.0 + 3.2 * (n - up));
        // Cracks glow with the heat of the lava above, or as loud as the song where it is still cold.
        float crack = smoothstep(0.87, 0.99, ridge(p * vec2(0.085, 0.15) + SEED * 70.0 + 0.7 * n));
        crack = max(crack, 0.45 * smoothstep(0.92, 1.0, ridge(p * vec2(0.20, 0.30) + 9.0 + 0.5 * n)));
        float heat = max(line.z * (0.45 + 0.55 * LOUD), LOUD * LOUD * (0.55 + 0.35 * noise(vec2(p.x * 0.06 - TIME * 0.7, 4.0))));
        solid = stone + blackbody(line.z * 0.42) * line.z * 0.22;
        light += blackbody(0.25 + 0.65 * heat) * crack * heat * rock * 1.15;
        a = rock;
    }

    vec4 f = field(p);
    float edge = max(fwidth(f.r), 0.02);
    float body = smoothstep(0.5 - edge, 0.5 + edge, f.r) * smoothstep(ground - 1.5, ground + 0.5, p.y);
    // Glow in the air: heat of the lava in the neighbourhood.
    float near = 0.0;
    for (int i = 0; i < 8; i++) {
        float ang = float(i) * 0.785 + 0.3;
        vec2 o = vec2(cos(ang), sin(ang)) * (i % 2 == 0 ? 5.0 : 9.5);
        vec4 s = texture(u_field, (p + o - FIELD_RECT.xy) / FIELD_RECT.zw);
        near += min(s.r, 1.0) * s.g * s.g * 1.5;
    }
    near *= 0.125;
    light += vec3(1.0, 0.30, 0.055) * near * (0.55 + 0.55 * PULSE + 0.5 * FLASH) * (1.0 - body);

    if (body > 0.001) {
        vec2 e = vec2(1.5, 0.0);
        vec4 fx1 = field(p + e.xy), fx0 = field(p - e.xy), fy1 = field(p + e.yx), fy0 = field(p - e.yx);
        vec2 grad = vec2(fx1.r - fx0.r, fy1.r - fy0.r) / 3.0;
        float below = line.x - p.y;

        // Slag swims in the melt: its pattern moves with the lava because it is carried by the beads.
        float slag = f.b + (noise(p * 0.50 + f.b * 9.0) - 0.5) * 0.22;
        float thin = 1.0 - smoothstep(0.5, 0.95, f.r);
        float t = f.g * (0.80 + 0.42 * slag) + 0.06 * PULSE - thin * 0.10;

        vec2 bump = vec2(fx1.b - fx0.b, fy1.b - fy0.b) * 2.2 - grad * 6.5;
        vec3 n = normalize(vec3(bump, 1.0));
        float lit = sat(dot(n, normalize(vec3(-0.45, 0.75, 0.55))));

        vec3 hot = blackbody(0.02 + 0.98 * t);
        hot *= 0.80 + 0.45 * lit;
        float crust = smoothstep(0.44, 0.30, t);
        vec3 skin = vec3(0.150, 0.080, 0.072) * (0.35 + 1.15 * lit) + vec3(0.42, 0.30, 0.27) * pow(lit, 10.0) * 0.50;
        vec3 c = mix(hot, skin, crust);
        // Seams glow where the crust tears open.
        float seam = smoothstep(0.075, 0.0, abs(t - 0.40));
        c = mix(c, vec3(1.0, 0.36, 0.06), seam * 0.62);
        c += vec3(1.0, 0.78, 0.44) * pow(lit, 22.0) * (1.0 - crust) * 0.40;

        solid = mix(solid, c, body / max(body + a * (1.0 - body), 1e-3));
        a = body + a * (1.0 - body);
        light *= 1.0 - body;
        light += body * (1.0 - crust) * vec3(0.30, 0.085, 0.012) * (0.10 + 0.35 * PULSE + 0.5 * FLASH);
    }
    finish(solid, a, light);
}
