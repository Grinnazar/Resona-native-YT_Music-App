// Keyboard seen from the front, lit by the tones that rise behind it.
// Row 0: white keys (press, light). Row 1: black key right of each white one (press, light, x, exists).
// Row 2: light of the tones along the bar.

void main() {
    vec2 p = v_p;
    float kw = KNOB_A.x, back = KNOB_A.y;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float played = smoothstep(HEAD + 1.5, HEAD - 1.5, p.x);
    float tones = row(2, p.x / BAR_W).x;
    vec3 warm = vec3(1.0, 0.70, 0.32);
    float inside = step(-0.01, p.x) * step(p.x, BAR_W + 0.01);

    int i = int(clamp(floor(p.x / kw), 0.0, BAR_W / kw - 1.0));
    vec4 key = row_at(0, i);
    float x = p.x - (float(i) + 0.5) * kw;

    // White key: top, front edge, front face.
    float edge = -10.5 - key.x * 1.5;
    float foot = -14.5;
    vec2 mid = vec2(0.0, (back + edge) * 0.5);
    float top_d = box(vec2(x, p.y - mid.y), vec2(kw * 0.5 - 0.35, (back - edge) * 0.5), 1.1);
    float face_d = box(vec2(x, p.y - (edge + foot) * 0.5 - 0.6), vec2(kw * 0.5 - 0.35, (edge - foot) * 0.5 + 0.6), 0.7);
    float top = cover(top_d) * inside, face = cover(face_d) * inside;
    vec3 ivory = vec3(0.955, 0.925, 0.855);
    float along_key = sat((p.y - edge) / (back - edge));
    vec3 c = ivory * (0.80 + 0.22 * (1.0 - along_key));
    // A pressed key lies in the shadow of its neighbours and catches less light in front.
    float side = kw * 0.5 - abs(x);
    c *= 1.0 - 0.42 * key.x * exp(-side * 0.9) - 0.10 * key.x;
    c *= 1.0 - 0.16 * smoothstep(1.6, 0.0, p.y - edge);
    c += 0.10 * smoothstep(0.9, 0.2, abs(p.y - edge - 1.4)) * (1.0 - 0.6 * key.x);
    c *= 0.97 + 0.05 * noise(vec2(p.x * 0.35, p.y * 1.7));
    vec3 front = ivory * vec3(0.60, 0.57, 0.54) * (0.78 + 0.22 * smoothstep(foot, edge, p.y));
    solid = mix(front, c, top);
    a = max(top, face);
    // Dark slot between the keys, so the row reads as one piece.
    float slot = inside * cover(max(p.y - back, foot + 0.6 - p.y));
    solid = mix(vec3(0.030, 0.026, 0.026), solid, a / max(slot, a + 1e-3));
    a = max(a, slot * 0.95);

    // Black keys and their shadows.
    for (int k = i - 1; k <= i; k++) {
        if (k < 0) continue;
        vec4 b = row_at(1, k);
        if (b.w < 0.5) continue;
        float half_w = kw * 0.29, end = back - 11.0 - b.x * 1.1;
        vec2 q = vec2(p.x - b.z, p.y);
        float d = box(q - vec2(0.0, (back + end) * 0.5), vec2(half_w, (back - end) * 0.5), 0.8);
        float shadow = box(q - vec2(1.1 - 0.6 * b.x, (back + end) * 0.5 - 1.0 + 0.6 * b.x), vec2(half_w, (back - end) * 0.5), 1.0);
        solid *= 1.0 - 0.55 * smoothstep(1.4, -0.6, shadow) * step(0.0, d) * top;
        float in_key = cover(d) * inside;
        if (in_key > 0.0) {
            float u = q.x / half_w, v = sat((p.y - end) / (back - end));
            vec3 ebony = vec3(0.060, 0.054, 0.058) + 0.10 * smoothstep(0.30, 0.0, abs(u + 0.48)) * smoothstep(0.10, 0.3, v);
            float bevel = smoothstep(0.17, 0.12, v);
            ebony = mix(ebony, vec3(0.19, 0.18, 0.19), bevel * (0.8 - 0.4 * b.x));
            ebony += warm * b.y * 0.55 * pow(v, 1.5);
            solid = mix(solid, ebony, in_key);
            a = max(a, in_key);
        }
    }

    // The tones light the keys from behind, strongest at the back.
    float keys = a;
    float falloff = exp(-(back - p.y) * 0.20);
    solid += solid * warm * min(tones, 1.6) * falloff * 1.1;
    solid = mix(solid, solid * vec3(1.12, 0.88, 0.60) + warm * 0.22, sat(key.y * top * (0.30 + 0.70 * falloff)));
    // What has not been played yet waits in the dark.
    vec3 night = solid * vec3(0.150, 0.165, 0.210) + solid * warm * min(tones, 1.4) * 0.26 * falloff;
    solid = mix(night, solid, played);

    // Felt and a brass rail at the back.
    float felt = cover(abs(p.y - back - 0.9) - 0.9) * inside;
    solid = mix(solid, mix(vec3(0.05, 0.09, 0.07), vec3(0.22, 0.40, 0.28), played) * (0.75 + 0.5 * noise(p * 2.7)) + warm * tones * 0.18, felt);
    float rail = cover(box(p - vec2(BAR_W * 0.5, back + 2.6), vec2(BAR_W * 0.5 + 2.0, 0.85), 0.8));
    float glint = 0.55 + 0.45 * smoothstep(-0.8, 0.6, p.y - back - 2.6);
    vec3 brass = mix(vec3(0.17, 0.15, 0.13), vec3(0.80, 0.60, 0.30), 0.12 + 0.88 * played) * glint;
    solid = mix(solid, brass + vec3(1.0, 0.86, 0.60) * tones * 0.55, rail);
    a = max(a, max(felt, rail));

    // Light standing in the air right behind the rail.
    float above = p.y - back - 3.2;
    light += warm * tones * exp(-max(above, 0.0) * 0.16) * step(0.0, above) * 0.22;
    finish(solid, a, light * (1.0 - keys));
}
