// Evening forest of folded paper, meadow ground and three real strings.
// Rows 0 to 2: one string each (height, speed, energy).

// Low triangles in rows: returns how far below the outline of the nearest fir the point is.
float firs(vec2 p, float cell, float low, float high, float salt, out float face) {
    float best = -1e3;
    face = 0.0;
    float i = floor(p.x / cell);
    for (float k = i - 1.0; k <= i + 1.0; k += 1.0) {
        float r = hash11(k * 1.7 + salt), r2 = hash11(k * 3.1 + salt + 5.0);
        float x = p.x - (k + 0.2 + 0.6 * r) * cell;
        float tall = mix(low, high, r2) * (0.35 + 0.65 * noise(vec2(k * 0.23, salt)));
        // Three stacked skirts.
        float t = p.y / tall;
        float skirt = 1.0 - fract(clamp(t, 0.0, 0.999) * 3.0) * 0.45;
        float half_w = cell * (0.42 + 0.35 * r) * (1.04 - t) * skirt;
        float d = min(half_w - abs(x), (tall - p.y) * 0.6);
        if (d > best) { best = d; face = x < 0.0 ? 1.0 : 0.0; }
    }
    return best;
}

void main() {
    vec2 p = v_p;
    float ground = KNOB_A.x, fire = KNOB_A.y;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float played = smoothstep(HEAD + 12.0, HEAD - 22.0, p.x);
    float ends = smoothstep(-SIDE, 16.0, p.x) * smoothstep(BAR_W + SIDE, BAR_W - 16.0, p.x);
    vec3 lilac = vec3(0.56, 0.46, 0.86), peach = vec3(1.0, 0.62, 0.44);
    float hearth = fire * exp(-(pow(p.x - HEAD, 2.0) + pow(p.y - 4.0, 2.0)) / 2600.0);

    // Afterglow in the sky.
    float y = p.y - ground;
    light += mix(peach, lilac, sat(y / 34.0)) * exp(-max(y, 0.0) * 0.050) * step(0.0, y) * (0.13 + 0.10 * LOUD) * ends * mix(0.35, 1.0, played);

    // Two rows of firs, the far one drowned in haze.
    float face;
    float far_d = firs(vec2(p.x + SEED * 500.0, y), 11.5, 20.0, 46.0, 11.0, face);
    float far_row = cover(-far_d) * ends * step(0.0, y);
    vec3 far_c = mix(vec3(0.100, 0.110, 0.200), mix(vec3(0.270, 0.235, 0.450), vec3(0.430, 0.360, 0.600), face), played);
    solid = mix(solid, far_c + hearth * vec3(0.12, 0.05, 0.02), far_row);
    a = max(a, far_row * 0.80);
    float near_d = firs(vec2(p.x + SEED * 900.0, y), 17.0, 14.0, 38.0, 29.0, face);
    float near_row = cover(-near_d) * ends * step(0.0, y);
    vec3 near_c = mix(vec3(0.050, 0.085, 0.130), mix(vec3(0.070, 0.210, 0.240), vec3(0.170, 0.420, 0.380), face), played);
    solid = mix(solid, near_c + hearth * mix(vec3(0.16, 0.06, 0.01), vec3(0.42, 0.18, 0.04), p.x > HEAD ? face : 1.0 - face), near_row);
    a = max(a, near_row * 0.95);
    light *= 1.0 - max(near_row, far_row * 0.7) * 0.8;
    // Mist between the trees.
    float mist = smoothstep(13.0, 0.0, y) * smoothstep(-5.0, 2.0, y) * (0.35 + 0.65 * noise(vec2(p.x * 0.025 - TIME * 0.10, y * 0.10)));
    light += mix(lilac, peach, 0.35) * mist * 0.17 * ends * mix(0.4, 1.0, played);

    // Ground: facets of dark grass.
    float hill = ground + (noise(vec2(p.x * 0.035, SEED * 60.0)) - 0.5) * 4.0;
    float base = ground - 11.0 - noise(vec2(p.x * 0.24, 3.0)) * 3.0;
    float soil = cover(p.y - hill) * smoothstep(base - 3.0, base + 5.0, p.y) * ends;
    vec2 tri = vec2(p.x * 0.10 + p.y * 0.07, p.y * 0.16);
    float facet = hash21(floor(tri) + step(1.0, fract(tri.x) + fract(tri.y)) * 0.5);
    vec3 grass = mix(vec3(0.028, 0.060, 0.080), mix(vec3(0.050, 0.150, 0.130), vec3(0.110, 0.240, 0.150), facet), played);
    grass += hearth * vec3(0.44, 0.19, 0.04) * (0.6 + 0.6 * facet);
    solid = mix(solid, grass, soil);
    a = max(a, soil * 0.96);

    // Strings: bronze wound ones below, plain steel on top. Fast parts blur into a ribbon.
    for (int k = 0; k < 3; k++) {
        float t = p.x / BAR_W;
        vec4 s = row(k, t), l = row(k, t - 1.0 / 255.0), r = row(k, t + 1.0 / 255.0);
        float slope = (r.x - l.x) * 127.5 / BAR_W;
        float d = abs(p.y - s.x) / sqrt(1.0 + slope * slope);
        float thick = 0.82 - 0.20 * float(k);
        float on = step(0.0, p.x) * step(p.x, BAR_W);
        float line = smoothstep(thick + PX * 0.5, thick - PX * 0.5, d) * on;
        float shade = sat(0.62 + 0.55 * (p.y - s.x) / thick);
        float wound = k < 2 ? 0.78 + 0.34 * abs(fract(p.x * 0.62 + p.y * 0.3) - 0.5) * 2.0 : 1.0;
        vec3 metal = (k < 2 ? vec3(0.96, 0.66, 0.30) : vec3(0.92, 0.88, 0.80)) * shade * wound;
        vec3 string = mix(vec3(0.24, 0.24, 0.31) * shade, metal, played) + hearth * vec3(0.5, 0.26, 0.08);
        solid = mix(solid, string, line);
        a = max(a, line);
        light *= 1.0 - line * 0.5;
        float ring = exp(-d / (0.7 + s.y * 1.5)) * (0.06 + 0.40 * s.y + 0.16 * s.z);
        light += on * played * vec3(1.0, 0.70, 0.32) * ring * 0.62;
    }
    finish(solid, a, light);
}
