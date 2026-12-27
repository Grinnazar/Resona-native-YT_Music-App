// High voltage: three arcs along the rail and the block of glass their roots grow into.
// Rows 0 to 2: height and brightness of one arc each.

// Light of one arc: distance to its line, corrected for how steep it is.
vec3 arc(int line, vec2 p, vec3 tone, float core) {
    float t = p.x / BAR_W;
    vec2 here = row(line, t).xy;
    float slope = (row(line, t + 1.0 / 255.0).x - row(line, t - 1.0 / 255.0).x) * 127.5 / BAR_W;
    float d = abs(p.y - here.x) / sqrt(1.0 + slope * slope);
    float live = smoothstep(HEAD + 1.0, HEAD - 1.0, p.x) * smoothstep(-1.5, 0.5, p.x);
    float hot = smoothstep(core + PX, core * 0.4, d);
    return live * here.y * (tone * (exp(-d * 0.62) * 0.62 + exp(-d * 0.17) * 0.15) + mix(tone, vec3(1.0), 0.85) * hot);
}

vec3 arcs(vec2 p) {
    return arc(0, p, vec3(0.30, 0.66, 1.0), 0.72) + arc(1, p, vec3(0.58, 0.36, 1.0), 0.48) + arc(2, p, vec3(0.16, 0.80, 1.0), 0.38);
}

void main() {
    vec2 p = v_p;
    // A drop tears the picture into slices for a moment.
    float slice = floor(p.y / 3.5) + floor(TIME * 24.0) * 7.0;
    float torn = FLASH * FLASH * step(0.55, hash11(slice)) * (hash11(slice + 3.7) - 0.5) * 26.0;
    vec2 q = vec2(p.x + torn, p.y);

    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float played = smoothstep(HEAD + 6.0, HEAD - 6.0, p.x);

    // The block of glass: dark inside, thin bright edges, a reflection that runs along the front.
    float top = KNOB_A.x, bottom = -DOWN + 1.5;
    vec2 mid = vec2(BAR_W * 0.5, (top + bottom) * 0.5), half_size = vec2(BAR_W * 0.5 + 5.0, (top - bottom) * 0.5);
    float d = box(q - mid, half_size, 1.6);
    float inside = cover(d);
    float depth = sat((top - p.y) / (top - bottom));
    solid = mix(vec3(0.030, 0.075, 0.120), vec3(0.012, 0.022, 0.045), depth);
    solid += played * vec3(0.02, 0.09, 0.16) * exp(-depth * 3.2) * (0.35 + 0.9 * PULSE + 0.6 * LOUD);
    a = inside * 0.80;
    float rim = cover(abs(d + 0.45) - 0.42);
    light += rim * vec3(0.30, 0.60, 0.80) * mix(0.30, 0.75, played) * (0.55 + 0.45 * smoothstep(bottom, top, p.y));
    float sheen = smoothstep(0.5, 0.0, abs(fract((p.x + p.y * 0.8) / 190.0 + SEED) - 0.5) * 12.0 - 1.0);
    light += inside * sheen * vec3(0.05, 0.08, 0.11);

    // Orange readouts flicker in the glass, denser the more there is going on up high.
    vec2 cell = vec2(2.6, 1.9);
    vec2 id = floor(q / cell);
    float page = noise(vec2(id.x * 0.045 + SEED * 50.0, id.y * 0.21 + floor(TIME * 1.3) * 0.37));
    float bit = step(0.60, hash21(id + floor(TIME * (2.0 + 5.0 * hash21(id * 0.7))) * 3.1));
    vec2 f = abs(fract(q / cell) - 0.5);
    float glyph = step(f.x, 0.36) * step(f.y, 0.26);
    light += inside * glyph * bit * smoothstep(0.66 - 0.10 * HIGH, 0.80, page) * vec3(1.0, 0.42, 0.10) * (0.10 + 0.34 * HIGH) * mix(0.35, 1.0, played);

    // The arcs. A drop splits their colours.
    vec3 glow = arcs(q);
    float split = (FLASH - 0.12) * 3.0;
    if (split > 0.0) glow = vec3(arcs(q + vec2(split, 0.0)).r * 1.3, glow.g, arcs(q - vec2(split, 0.0)).b);
    light += glow * mix(1.0, 0.55, inside);
    // Everything around lights up for a blink when a bolt comes down.
    light += vec3(0.10, 0.16, 0.30) * FLASH * FLASH * exp(-abs(p.y - 8.0) * 0.045) * played;

    // Cold wire ahead of the playhead.
    float wire = cover(abs(p.y + 0.2) - 0.45) * step(HEAD, p.x) * step(p.x, BAR_W);
    solid = mix(solid, vec3(0.20, 0.27, 0.35), wire * 0.8);
    a = max(a, wire * 0.75);
    finish(solid, a, light);
}
