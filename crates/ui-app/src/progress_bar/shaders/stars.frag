// A night printed with few inks: sky laid on with a dry roller, rings around the moon, hills drawn
// with nothing but lines, and the five lines the horse runs on. It comes through where the song has
// been. Row 0: swing of the lines, spectrum along the bar.

// Sky above and below, light, paper and ink of the hills, for each of the four worlds.
const vec3 INKS[20] = vec3[20](
    vec3(0.043, 0.082, 0.200), vec3(0.435, 0.561, 0.706), vec3(1.000, 0.957, 0.847), vec3(0.740, 0.810, 0.880), vec3(0.200, 0.330, 0.540),
    vec3(0.020, 0.027, 0.078), vec3(0.200, 0.165, 0.420), vec3(1.000, 0.886, 0.627), vec3(0.082, 0.094, 0.227), vec3(0.910, 0.706, 0.353),
    vec3(0.047, 0.063, 0.204), vec3(0.690, 0.290, 0.471), vec3(1.000, 0.835, 0.541), vec3(0.173, 0.137, 0.345), vec3(0.961, 0.651, 0.706),
    vec3(0.047, 0.039, 0.071), vec3(0.420, 0.110, 0.110), vec3(1.000, 0.702, 0.416), vec3(0.165, 0.055, 0.070), vec3(0.880, 0.250, 0.150));

// Lines at every whole number of `f`, `w` wide.
float lines(float f, float w) {
    float d = abs(fract(f) - 0.5), e = max(fwidth(f), 1e-4);
    return sat((d - 0.5 + w * 0.5) / e + 0.5) * smoothstep(1.2, 0.5, e);
}

float crest(float x, float key) {
    return 3.6 * sin(x * 0.021 + key) + 2.2 * sin(x * 0.047 + key * 2.7) + 1.2 * sin(x * 0.093 + key * 5.1);
}

void main() {
    vec2 p = v_p, moon = KNOB_B.xy;
    float line = KNOB_A.x, walked = KNOB_A.y, ring = KNOB_A.z, gap = KNOB_A.w;
    float bleed = fbm(p * vec2(0.09, 0.13) + SEED * 60.0) - 0.47;
    // One print goes over into the next like wet ink.
    float where = clamp((p.x + bleed * 60.0) / BAR_W * 4.0, 0.0, 3.99);
    int n = 5 * int(where);
    vec3 above = INKS[n], below = INKS[n + 1], light = INKS[n + 2], paper = INKS[n + 3], ink = INKS[n + 4];
    vec4 r0 = row(0, p.x / BAR_W);

    vec2 d = p - moon;
    float r = length(d);
    float came = smoothstep(HEAD + 12.0, HEAD - 4.0, p.x + bleed * 34.0);

    // Sky.
    float t = sat((40.0 - p.y) / 44.0);
    vec3 col = mix(above, below, t * t * (3.0 - 2.0 * t));
    float roll = noise(vec2(p.x * 0.05 + 7.0, p.y * 1.9)) - 0.5;
    col += col * roll * 0.35;
    col += light * exp(-r / 34.0) * 0.30;
    float f = (r - 17.0) / 4.4;
    float hair = noise(vec2(atan(d.y, d.x) * 14.0, floor(f) * 31.0));
    float loud = row(0, sat(f / 40.0)).y;
    float width = (0.10 + 0.42 * loud + 0.3 * ring) * smoothstep(0.10, 0.42, hair + 0.4 * loud) * step(0.0, f);
    float circle = lines(f, width);
    col = mix(col, light, circle * exp(-f / 13.0) * 0.85);
    // A few small stars.
    vec2 cell = floor(p / 5.0);
    float h = hash21(cell + SEED * 31.0);
    vec2 at = (cell + 0.3 + 0.4 * vec2(fract(h * 91.0), fract(h * 57.0))) * 5.0;
    col += light * step(0.80, h) * smoothstep(0.75, 0.2, length(p - at)) * (0.45 + 0.55 * sin(TIME * (1.0 + 2.0 * h) + h * 60.0)) * (1.0 - t);

    // Two hills, the lines on them follow their shape.
    for (int i = 0; i < 2; i++) {
        float k = float(i), x = p.x + walked * (0.30 + 0.45 * k) + SEED * 700.0;
        float top = line + 7.5 - 8.0 * k + crest(x, 3.0 + 9.0 * k);
        float depth = top - p.y;
        float inside = cover(-depth);
        if (inside <= 0.0) continue;
        float warp = (noise(vec2(x * 0.022, k * 9.0)) - 0.5) * 5.0 + (noise(vec2(x * 0.05, depth * 0.07)) - 0.5) * 2.0;
        float ear = row(0, fract(x * 0.0021)).y;
        float strokes = lines(pow(max(depth, 0.0) + 0.6, 0.86) * 0.62 + warp, 0.24 + 0.40 * ear);
        vec3 hill = mix(mix(paper, below, 0.35 - 0.35 * k), ink, strokes * (0.60 + 0.40 * k));
        hill = mix(hill, light, smoothstep(1.1, 0.3, depth) * 0.75);
        col = mix(col, hill, inside);
    }

    // The upper edge shows the strokes of the roller, the lower one soaks into the paper.
    float edge = smoothstep(47.0, 34.0, p.y + (noise(vec2(p.x * 0.028, p.y * 0.55)) - 0.5) * 20.0) * smoothstep(-25.0, -19.0, p.y - bleed * 7.0);
    float a = came * edge;

    // The moon stands behind the rider, also over the part that is still empty.
    float size = 16.0 + 1.6 * PULSE * LOUD + 5.0 * ring;
    int here = 5 * clamp(int(HEAD / BAR_W * 4.0), 0, 3);
    vec3 shine = INKS[here + 2];
    float disc = cover(r - size) * step(line - 3.0, p.y);
    float seas = noise(d * 0.17 + 4.0) * 0.6 + noise(d * 0.6) * 0.25;
    vec3 face = shine * (0.96 - 0.16 * smoothstep(0.42, 0.62, seas));
    face = mix(face, INKS[here + 1], lines((r - size) / 2.1, 0.20) * smoothstep(size - 7.0, size, r) * 0.55);
    float free = (1.0 - a) * circle * exp(-f / 5.0) * step(size, r) * 0.55 * step(line, p.y);
    col = mix(col * a, face, disc) / max(a + disc * (1.0 - a), 1e-3);
    a += disc * (1.0 - a);
    col = mix(col * a, shine, free) / max(a + free * (1.0 - a), 1e-3);
    a += free * (1.0 - a);

    // Five lines, each trembles with its own part of the music.
    float mid = line - 2.0 * gap + r0.x;
    float dark = smoothstep(2.9 * gap, 1.9 * gap, abs(p.y - mid)) * smoothstep(-4.0, 4.0, p.x);
    float played = step(p.x, HEAD);
    col *= 1.0 - 0.62 * dark * came;
    float on = 0.0, soft = 0.0;
    for (int i = -2; i <= 2; i++) {
        float ear = row(0, 0.1 + 0.2 * float(i + 2)).y;
        float y = abs(p.y - mid - float(i) * gap - 0.35 * ear * sin(p.x * (0.16 + 0.03 * float(i)) - TIME * 9.0));
        float w = mix(0.24, 0.26 + 0.34 * r0.y, played);
        on += cover(y - w);
        soft += exp(-y * 1.5) * r0.y;
    }
    float ends = smoothstep(-4.0, 3.0, p.x) * smoothstep(BAR_W + 4.0, BAR_W - 3.0, p.x);
    vec3 wire = mix(vec3(0.62, 0.64, 0.86) * 0.85, light * (0.80 + 0.20 * r0.y), played);
    float k = sat(on) * mix(0.50, 1.0, played) * ends;
    col = mix(col * a, wire, k) / max(a + k * (1.0 - a), 1e-3);
    a += k * (1.0 - a);

    // Fibres of the paper.
    col *= 0.94 + 0.12 * noise(p * 1.9);
    vec3 glow = light * soft * 0.10 * played * ends + light * 0.10 * HOVER * exp(-pow((p.x - HOVER_X) / 34.0, 2.0)) * a;
    finish(col, a, glow);
}
