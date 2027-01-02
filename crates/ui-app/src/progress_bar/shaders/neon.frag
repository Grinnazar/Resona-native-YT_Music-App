// The neon quarter at night: haze that takes the colour of the signs, houses far away, rain, and a wet
// road on which the lights of the car stay like in a long exposure. The houses in front are cut-outs.
// Row 0: spectrum along the bar. Row 1: the light of the signs.

const vec3 PINK = vec3(1.0, 0.18, 0.55), CYAN = vec3(0.16, 0.80, 1.0), VIOLET = vec3(0.60, 0.32, 1.0), WARM = vec3(1.0, 0.58, 0.24);

void main() {
    vec2 p = v_p;
    float curb = KNOB_A.x, walked = KNOB_A.y, surge = KNOB_A.z, lane = KNOB_A.w, tail = KNOB_B.x;
    float soft = fbm(p * vec2(0.035, 0.06) + vec2(walked * 0.004 + SEED * 90.0, TIME * 0.05));
    float came = smoothstep(HEAD + 16.0, HEAD - 34.0, p.x + (soft - 0.47) * 60.0);
    vec3 near = row(1, p.x / BAR_W).rgb;
    float high = max(p.y - curb, 0.0);

    // Haze.
    vec3 col = mix(vec3(0.125, 0.045, 0.215), vec3(0.018, 0.020, 0.062), smoothstep(0.0, 42.0, high));
    col += near * (0.30 + 0.12 * PULSE * LOUD + 0.2 * surge) * exp(-high / 15.0);
    col += mix(VIOLET, PINK, soft) * smoothstep(0.42, 0.75, soft) * 0.16 * (1.0 + surge);

    // Towers far away.
    for (int i = 0; i < 2; i++) {
        float k = float(i), wide = 15.0 - 4.0 * k;
        float x = p.x + walked * (0.16 + 0.24 * k) + SEED * 900.0 + 333.0 * k;
        float id = floor(x / wide), h = hash11(id + 71.0 * k);
        float top = 19.0 + 25.0 * h - 8.0 * k, side = (fract(x / wide) - 0.5) * wide;
        float inside = cover(max(abs(side) - wide * (0.36 + 0.10 * h), high - top));
        if (inside <= 0.0) continue;
        vec3 house = mix(col * 0.75, vec3(0.020, 0.018, 0.050), 0.45 + 0.35 * k);
        vec2 grid = vec2(side / 1.9, high / 2.5), cell = floor(grid);
        float luck = hash21(cell + id * 7.3);
        vec2 q = abs(fract(grid) - 0.5);
        float pane = step(q.x, 0.27) * step(q.y, 0.24) * step(0.66, luck) * step(high, top - 1.5);
        vec3 tint = luck > 0.93 ? PINK : luck > 0.82 ? CYAN : WARM;
        house += tint * pane * (0.22 + 0.45 * row(0, fract(luck * 37.0)).x) * (0.7 + 0.3 * k);
        house += vec3(1.0, 0.15, 0.1) * smoothstep(1.3, 0.3, length(vec2(side, high - top + 0.4))) * step(0.6, h) * (0.5 + 0.5 * sin(TIME * 2.0 + h * 40.0));
        col = mix(col, house, inside);
    }

    // The road: a mirror that is broken by small waves.
    float deep = max(curb - p.y, 0.0);
    float road = cover(p.y - curb);
    float wave = noise(vec2((p.x + walked) * 0.16, p.y * 1.1 + TIME * 0.8)) - 0.5;
    vec3 light = row(1, (p.x + wave * 9.0) / BAR_W).rgb;
    float wet = 0.35 + 0.65 * smoothstep(0.30, 0.62, noise(vec2((p.x + walked) * 0.05, p.y * 0.24 + 40.0)));
    float streak = 0.55 + 0.75 * noise(vec2((p.x + walked) * 0.55, p.y * 0.05));
    vec3 ground = vec3(0.034, 0.028, 0.064) + light * wet * streak * 0.42 * exp(-deep / 13.0);
    // The edge of the pavement.
    ground += (vec3(0.10, 0.09, 0.15) + light * 0.5) * smoothstep(0.7, 0.1, abs(deep - 1.0));
    col = mix(col, ground, road);

    // Rain in front of everything.
    vec2 r = vec2(p.x * 0.42 + p.y * 0.10, p.y * 0.055 + TIME * 2.6);
    float drop = hash11(floor(r.x) + 13.0 * SEED);
    float fall = fract(r.y + drop * 9.0);
    col += (vec3(0.30, 0.34, 0.50) + near * 0.4) * smoothstep(0.24, 0.0, abs(fract(r.x) - 0.5)) * smoothstep(0.75, 1.0, fall) * step(0.45, drop) * 0.34;

    float edge = smoothstep(50.0, 30.0, p.y + (soft - 0.5) * 26.0) * smoothstep(-26.0, -18.0, p.y);
    float a = came * edge;

    // What lies ahead: only the marks on the road.
    float ends = smoothstep(-1.0, 1.0, p.x) * smoothstep(BAR_W + 1.0, BAR_W - 1.0, p.x);
    float dash = abs(fract((p.x + walked) / 15.0) - 0.5) * 15.0 - 4.9;
    float mark = cover(max(dash, abs(p.y - lane) - 0.55)) * ends * step(HEAD, p.x);
    vec3 paint = vec3(0.56, 0.55, 0.68);
    col = mix(col * a, paint, mark * 0.75) / max(a + mark * 0.75 * (1.0 - a), 1e-3);
    a += mark * 0.75 * (1.0 - a);

    // The lights of the car, as they were when it passed.
    vec3 glow = vec3(0.0);
    float solid = 0.0;
    float played = smoothstep(tail + 6.0, tail - 2.0, p.x) * smoothstep(-6.0, 3.0, p.x);
    for (int i = 0; i < 5; i++) {
        float k = float(i), x = p.x + walked;
        float ear = row(0, 0.08 + 0.2 * k).x;
        float y = lane + 6.3 - 2.25 * k + 1.5 * (noise(vec2(x * 0.011, k * 0.35)) - 0.5) + 0.7 * (noise(vec2(x * 0.045, k * 5.0)) - 0.5);
        vec3 c = i == 0 ? vec3(1.0, 0.14, 0.12) : i == 1 ? WARM : i == 2 ? PINK : i == 3 ? VIOLET : CYAN;
        float d = abs(p.y - y), w = 0.26 + 0.42 * ear;
        float core = cover(d - w);
        solid = max(solid, core);
        glow += played * c * (core * 0.70 + (0.16 + 0.34 * ear + 0.15 * surge) * exp(-d / (0.8 + 0.7 * ear)));
        glow += played * core * vec3(0.26, 0.22, 0.26) * (0.3 + ear);
    }
    a = max(a, solid * played * 0.9);

    // A bit of light around the pointer.
    glow += near * 0.25 * HOVER * exp(-pow((p.x - HOVER_X) / 34.0, 2.0)) * a * step(curb, p.y);
    finish(col, a, glow);
}
