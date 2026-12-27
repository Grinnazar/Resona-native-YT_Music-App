// Glossy jelly in a clear tube. The stripes are part of the jelly, so they bend when it wobbles.
// Row 0: upper side, lower side, sideways shift, speed. Row 1: shadows.

vec3 sweet(float t) {
    t = fract(t) * 6.0;
    vec3 c[6] = vec3[6](vec3(1.0, 0.26, 0.54), vec3(1.0, 0.56, 0.28), vec3(1.0, 0.82, 0.34), vec3(0.34, 0.88, 0.62), vec3(0.30, 0.70, 1.0), vec3(0.70, 0.44, 1.0));
    int i = int(t);
    return mix(c[i % 6], c[(i + 1) % 6], smoothstep(0.0, 1.0, fract(t)));
}

void main() {
    vec2 p = v_p;
    float half_h = KNOB_A.x;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;

    // Clear tube over the whole song with sprinkles that wait in it.
    float tube = box(p - vec2(BAR_W * 0.5, 0.0), vec2(BAR_W * 0.5 + 3.0, half_h), half_h);
    float ahead = smoothstep(HEAD - 2.0, HEAD + 2.0, p.x);
    float in_tube = cover(tube) * ahead;
    a = in_tube * 0.42;
    solid = vec3(0.115, 0.085, 0.150);
    vec2 cell = vec2(9.0, 7.0), id = floor(p / cell);
    vec2 r = vec2(hash21(id + SEED * 91.0), hash21(id + 7.7 + SEED * 13.0));
    vec2 q = p - (id + 0.25 + 0.5 * r) * cell;
    float ang = r.x * 18.0 + r.y * 5.0;
    vec2 dir = vec2(cos(ang), sin(ang)) * 1.5;
    float sprinkle = cover(segment(q, -dir, dir) - 0.62) * in_tube * step(0.30, r.y) * cover(tube + 2.0);
    solid = mix(solid, sweet(r.x + r.y) * 0.62, sprinkle);
    a = mix(a, 0.9, sprinkle);
    light += cover(abs(tube + 0.4) - 0.42) * ahead * vec3(0.42, 0.34, 0.50) * (0.5 + 0.5 * smoothstep(-half_h, half_h, p.y));
    light += in_tube * exp(-pow((p.y - half_h * 0.62) * 0.75, 2.0)) * vec3(0.20, 0.17, 0.24);

    // Jelly.
    vec4 s = row(0, p.x / BAR_W);
    float x0 = 0.0, x1 = HEAD;
    // Rounded ends.
    float end = min(p.x - x0 + 3.0, x1 - p.x + 1.0);
    float round_off = half_h * 0.95 * (1.0 - sqrt(max(1.0 - pow(sat(1.0 - end / (half_h * 0.95)), 2.0), 0.0)));
    float top = s.x - round_off, low = s.y + round_off;
    float d = max(max(p.y - top, low - p.y) * 0.92, -end);
    float body = cover(d);
    if (body > 0.0) {
        vec4 l = row(0, p.x / BAR_W - 1.5 / 255.0), rr = row(0, p.x / BAR_W + 1.5 / 255.0);
        float slope = (rr.x - l.x) / (3.0 / 255.0 * BAR_W), slope_low = (rr.y - l.y) / (3.0 / 255.0 * BAR_W);
        float v = sat((p.y - low) / max(top - low, 1.0)); // 0 bottom, 1 top
        // Position in the undeformed jelly.
        float bend = sin(v * PI) * 0.75 + v * 0.5;
        float home = p.x - s.z * bend;
        float stripe = home * 0.0120 + (v - 0.5) * 0.10 + SEED * 7.0;
        vec3 c = sweet(stripe);
        // Milky swirls inside.
        float swirl = noise(vec2(home * 0.085 + SEED * 50.0, v * 2.2 + 0.03 * s.w));
        float ribbon = smoothstep(0.30, 0.0, abs(fract(home / 21.0 + v * 0.8 + swirl * 0.7) - 0.5) - 0.13);
        c = mix(c, mix(c, vec3(1.0), 0.55), ribbon * 0.55);
        // Thick in the middle, light gathers at the lower edge.
        float round_v = 1.0 - pow(abs(v * 2.0 - 1.0), 2.6);
        c *= 0.66 + 0.40 * round_v;
        c += sweet(stripe + 0.03) * pow(1.0 - v, 3.0) * 0.50;
        c *= 1.0 - 0.45 * row(1, p.x / BAR_W).x * smoothstep(0.35, 1.0, v);
        // Tiny bubbles caught inside.
        vec2 bc = vec2(home * 0.17 + SEED * 20.0, v * 3.0), bi = floor(bc);
        float br = hash21(bi);
        vec2 bq = (fract(bc) - 0.25 - 0.5 * vec2(br, hash21(bi + 3.3))) * vec2(5.9, 5.3);
        float bub = length(bq) - 0.55 - 0.55 * br;
        c += step(0.55, br) * (cover(abs(bub) - 0.18) * 0.30 + cover(length(bq + vec2(0.3, -0.35)) - 0.28) * 0.55);

        // Wet highlights: one broad window that follows the surface, one thin line at the rim.
        float hump = s.x - half_h;
        float gloss_y = top - 3.1 - 0.10 * hump;
        float window = exp(-pow((p.y - gloss_y) * 0.95, 2.0)) * smoothstep(1.0, 0.2, abs(slope * 1.4 + 0.10)) * (0.55 + 0.45 * noise(vec2(p.x * 0.045 - s.z * 0.05, SEED * 3.0)));
        c = mix(c, vec3(1.0), window * 0.80 * smoothstep(1.0, 9.0, end));
        c += vec3(1.0, 0.95, 1.0) * exp(-pow((top - p.y - 0.9) * 1.7, 2.0)) * (0.24 + 0.35 * sat(-slope * 2.0));
        c += vec3(1.0, 0.86, 0.96) * exp(-pow((p.y - low - 1.4) * 1.4, 2.0)) * 0.20 * (1.0 + slope_low);
        solid = c;
        a = max(a, body * 0.96);
        solid = mix(vec3(0.115, 0.085, 0.150), solid, body);
        light *= 1.0 - body;
        light += body * sweet(stripe) * (0.05 + 0.15 * PULSE + 0.25 * FLASH);
    }
    // Coloured glow on the surroundings.
    float outside = max(d, 0.0);
    light += sweet(p.x * 0.0120 + SEED * 7.0) * exp(-outside * 0.22) * (1.0 - body) * smoothstep(HEAD + 6.0, HEAD - 6.0, p.x) * smoothstep(-12.0, 4.0, p.x) * (0.12 + 0.16 * PULSE);
    finish(solid, a, light);
}
