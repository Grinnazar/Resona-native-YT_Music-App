// Garden ground: a cushion of moss with a stream of light running through it, and sunbeams.
// Row 0: wind, ripples on the stream, spectrum.

void main() {
    vec2 p = v_p;
    float ground = KNOB_A.x, shimmer = KNOB_A.y;
    vec4 line = row(0, p.x / BAR_W);
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float played = smoothstep(HEAD + 2.0, HEAD - 14.0, p.x);

    // Sunbeams: they come and go with the clouds and the music, never in the same place.
    float slant = p.x + (UP - p.y) * 0.62;
    float beams = noise(vec2(slant * 0.030, TIME * 0.050)) * 0.65 + noise(vec2(slant * 0.105, 7.0 - TIME * 0.09)) * 0.35;
    beams = smoothstep(0.46, 0.92, beams);
    float haze = smoothstep(UP + 4.0, UP * 0.2, p.y) * smoothstep(-22.0, 6.0, p.y);
    light += vec3(0.95, 0.96, 0.62) * beams * (0.35 + 0.65 * haze) * smoothstep(-16.0, 4.0, p.y) * (0.035 + 0.13 * shimmer) * mix(0.25, 1.0, played);

    // Moss: soft cushions with a fringe of tiny fronds.
    float ends = min(p.x + 9.0, BAR_W + 9.0 - p.x);
    float taper = smoothstep(0.0, 14.0, ends);
    float hill = (noise(vec2(p.x * 0.055, SEED * 60.0)) - 0.35) * 3.4;
    float sway = line.x * 1.3 * smoothstep(-4.0, 4.0, p.y - ground);
    float fringe = noise(vec2((p.x - sway) * 1.35, SEED * 11.0)) * 2.4 + noise(vec2((p.x - sway) * 0.42, 5.0)) * 1.8;
    float top = mix(-9.0, ground + hill * 0.6 + fringe, taper);
    float low = mix(-9.0, ground - 11.0 - hill - noise(vec2(p.x * 0.55, SEED * 27.0)) * 4.5, taper);
    float moss = cover((p.y - top) * 0.7) * cover((low - p.y) * 0.7) * step(0.0, ends);
    if (moss > 0.0) {
        vec2 q = p * vec2(0.52, 0.62);
        float n = fbm(q + SEED * 30.0), up = fbm(q + SEED * 30.0 + vec2(-0.16, 0.34));
        float lift = sat((p.y - low) / (top - low + 0.1));
        vec3 dark = mix(vec3(0.045, 0.075, 0.075), vec3(0.030, 0.125, 0.085), played);
        vec3 lush = mix(vec3(0.115, 0.175, 0.150), vec3(0.235, 0.470, 0.165), played);
        solid = mix(dark, lush, sat(lift * 0.85 + (n - up) * 2.6 + (n - 0.5) * 0.9));
        solid += played * vec3(0.18, 0.24, 0.05) * smoothstep(0.62, 0.86, n) * lift;
        solid *= 0.86 + 0.30 * beams;
        a = moss;
    }

    // The stream of light. Its surface is a sheet of small waves that catch the sun.
    float bank = ground - 4.6 + (noise(vec2(p.x * 0.045, SEED * 80.0)) - 0.5) * 2.4;
    float width = (2.3 + 0.8 * noise(vec2(p.x * 0.11, 2.0))) * smoothstep(-3.0, 8.0, p.x);
    float across = (p.y - bank) / width;
    float bed = smoothstep(1.35, 0.85, abs(across)) * taper * smoothstep(BAR_W + 3.0, BAR_W - 8.0, p.x);
    float full = bed * smoothstep(HEAD + 1.0, HEAD - 3.0, p.x);
    solid = mix(solid, mix(vec3(0.020, 0.045, 0.050), vec3(0.03, 0.20, 0.20), full), bed * 0.9);
    if (full > 0.0) {
        float flow = p.x - TIME * (9.0 + 5.0 * noise(vec2(TIME * 0.2, 1.0)));
        vec2 w = vec2(flow * 0.16, p.y * 0.9);
        float bend = noise(w * 1.7 + vec2(0.0, TIME * 0.45));
        float c1 = 1.0 - abs(noise(w * vec2(1.0, 1.3) + bend * 0.9) * 2.0 - 1.0);
        float c2 = 1.0 - abs(noise(w * vec2(2.3, 1.1) - bend * 1.2 + TIME * 0.22) * 2.0 - 1.0);
        float caustic = pow(sat(c1 * 0.62 + c2 * 0.46), 5.0);
        float glint = pow(noise(vec2(flow * 0.9, p.y * 2.3 + TIME * 0.7)), 9.0) * 5.0;
        vec3 gold = vec3(1.0, 0.86, 0.46), aqua = vec3(0.32, 0.95, 0.78);
        vec3 tone = mix(aqua, gold, sat(0.25 + 0.9 * beams + 0.4 * line.z));
        float k = 0.30 + 0.95 * shimmer;
        light += full * tone * (0.16 + 0.95 * caustic + 0.55 * glint * (0.3 + HIGH) + 0.9 * line.y) * k;
        light += tone * exp(-abs(across) * 0.95) * smoothstep(HEAD + 1.0, HEAD - 3.0, p.x) * 0.13 * k;
    }
    finish(solid, a, light);
}
