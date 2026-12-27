// Chassis of the hydraulics: black chrome housing with a light strip, toxic green light underneath.
// Row 0: hop of the rail, light of the shock waves.

void main() {
    vec2 p = v_p;
    vec4 line = row(0, p.x / BAR_W);
    p.y -= line.x;
    float sleeve = KNOB_A.x, hooks = KNOB_A.y, under = KNOB_A.z, gap = KNOB_A.w;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float played = smoothstep(HEAD + 1.5, HEAD - 1.5, p.x);
    vec3 green = vec3(0.30, 1.0, 0.22), red = vec3(1.0, 0.10, 0.17);

    // Light under the car: a pool on the ground that pumps with the bass.
    float ends = smoothstep(-16.0, 14.0, p.x) * smoothstep(BAR_W + 16.0, BAR_W - 14.0, p.x);
    float drop = hooks - p.y;
    float reach = smoothstep(HEAD + 14.0, HEAD - 20.0, p.x);
    float pool = exp(-abs(drop - 3.0) * 0.13) * smoothstep(-6.0, 3.0, drop);
    float grime = 0.72 + 0.55 * noise(vec2(p.x * 0.10, p.y * 0.35 + SEED * 40.0)) * noise(vec2(p.x * 0.031, SEED * 9.0));
    light += green * pool * grime * ends * reach * (0.08 + 0.66 * under + 0.30 * line.y);

    // Housing.
    vec2 mid = vec2(BAR_W * 0.5, (sleeve + hooks) * 0.5);
    float high = (sleeve - hooks) * 0.5;
    float d = box(p - mid, vec2(BAR_W * 0.5 + 5.0, high), 3.0);
    float body = cover(d);
    if (body > 0.0) {
        float v = (p.y - mid.y) / high;
        // Black chrome mirrors a horizon: bright sky, sharp dark line, faint ground.
        vec3 chrome = mix(vec3(0.030, 0.033, 0.040), vec3(0.17, 0.18, 0.21), smoothstep(0.15, 0.95, v));
        chrome += vec3(0.42, 0.45, 0.52) * exp(-pow((v - 0.62) * 8.0, 2.0)) * (0.55 + 0.45 * noise(vec2(p.x * 0.025, SEED * 20.0)));
        chrome += green * 0.32 * under * reach * smoothstep(-0.3, -1.0, v);
        chrome *= mix(0.55, 1.0, played);
        // Panel joints between the sleeves.
        float joint = abs(fract(p.x / gap) - 0.5) * gap;
        chrome *= 1.0 - 0.35 * smoothstep(0.9, 0.2, gap * 0.5 - joint) * step(0.05, v);
        solid = chrome;
        a = body;

        // Light strip: runs up to the playhead, a hit travels along it.
        float strip = box(p - vec2(BAR_W * 0.5, mid.y - 1.0), vec2(BAR_W * 0.5 - 1.0, 1.15), 1.1);
        float tube = cover(strip);
        solid = mix(solid, vec3(0.055, 0.020, 0.026), tube);
        float on = played * tube;
        light += on * (red * (0.75 + 0.55 * PULSE) + vec3(1.0, 0.72, 0.62) * smoothstep(-0.2, -1.1, strip) * (0.35 + 0.5 * line.y));
        light += red * played * exp(-max(strip, 0.0) * 0.62) * (1.0 - tube) * body * (0.22 + 0.30 * PULSE + 0.4 * line.y);
    }
    float edge = cover(abs(d + 0.35) - 0.35);
    light += edge * vec3(0.30, 0.32, 0.37) * (0.35 + 0.65 * smoothstep(-high, high, p.y - mid.y)) * mix(0.4, 1.0, played);
    finish(solid, a, light);
}
