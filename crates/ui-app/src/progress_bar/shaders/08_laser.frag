// Neon drive: sun at the playhead, mountains made of the song, endless grid, waveform laser.
// Row 0: height of both beams. Row 1: near and far ridge.

vec3 beam(vec2 p, float y, float slope, vec3 tone, float core) {
    float d = abs(p.y - y) / sqrt(1.0 + slope * slope);
    return tone * (exp(-d * 0.75) * 0.75 + exp(-d * 0.20) * 0.20) + mix(tone, vec3(1.0), 0.86) * smoothstep(core + PX, core * 0.3, d);
}

void main() {
    vec2 p = v_p;
    float ground = KNOB_A.x, drive = KNOB_A.y, bump = KNOB_A.z;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    float t = p.x / BAR_W;
    float played = smoothstep(HEAD + 1.0, HEAD - 1.0, p.x);
    vec3 pink = vec3(1.0, 0.22, 0.62), cyan = vec3(0.16, 0.86, 1.0), violet = vec3(0.46, 0.20, 0.95);
    float ends = smoothstep(-SIDE + 2.0, 6.0, p.x) * smoothstep(BAR_W + SIDE - 2.0, BAR_W - 6.0, p.x);

    if (p.y > ground) {
        float y = p.y - ground;
        // Evening haze over the horizon.
        light += mix(pink, violet, sat(y / 24.0)) * exp(-y * 0.085) * (0.12 + 0.12 * LOUD) * ends * mix(0.45, 1.0, played);

        // Sun behind the mountains, cut into slices that sink slowly.
        vec2 s = p - vec2(HEAD, ground + 10.0);
        float r = 19.0 + 3.2 * bump;
        float d = length(s) - r;
        float slice_y = s.y / r;
        float gap = smoothstep(0.80, -0.35, slice_y) * 0.66;
        float cut = smoothstep(gap - 0.06, gap + 0.06, abs(fract(slice_y * 4.2 + drive * 0.10) - 0.5) * 2.0);
        float sun = cover(d) * mix(1.0, cut, step(0.02, gap));
        solid = mix(vec3(1.0, 0.16, 0.52), vec3(1.0, 0.82, 0.30), sat(slice_y * 0.6 + 0.45));
        a = sun;
        light += mix(pink, vec3(1.0, 0.55, 0.40), 0.4) * exp(-max(d, 0.0) * 0.11) * (1.0 - sun) * (0.26 + 0.30 * bump);

        // Two ranges of mountains; every face is flat like in an old wireframe.
        vec4 ridges = row(1, t);
        for (int k = 1; k >= 0; k--) {
            float top = k == 1 ? ridges.y : ridges.x;
            vec4 l = row(1, t - 2.0 / 255.0), rr = row(1, t + 2.0 / 255.0);
            float slope = (k == 1 ? rr.y - l.y : rr.x - l.x) / (4.0 / 255.0 * BAR_W);
            top *= ends;
            float inside = cover(y - top);
            if (inside > 0.0) {
                float depth = (top - y) / max(top, 1.0);
                float face = sat(0.5 + slope * 0.75);
                vec3 rock = mix(vec3(0.050, 0.022, 0.110), vec3(0.200, 0.055, 0.260), face) * (k == 1 ? 0.95 : 0.72);
                rock += (k == 1 ? violet : pink) * 0.20 * exp(-y * 0.12);
                rock *= mix(0.55, 1.0, played);
                // Contour lines glow with the part of the song they were made of.
                float lines = smoothstep(0.86, 1.0, abs(fract((y + top * 0.22) / 4.6) - 0.5) * 2.0);
                rock += (k == 1 ? violet : pink) * lines * 0.22 * mix(0.25, 1.0, played) * (1.0 - depth * 0.5);
                solid = mix(solid, rock, inside);
                a = max(a, inside);
                light *= 1.0 - inside * 0.75;
            }
            float e = abs(y - top) / sqrt(1.0 + slope * slope);
            vec3 tone = k == 1 ? mix(violet, pink, 0.35) : mix(pink, cyan, 0.15);
            light += tone * (smoothstep(0.35 + PX, 0.1, e) * 0.85 + exp(-e * 0.8) * 0.22) * mix(0.22, 0.60 + 0.55 * PULSE, played) * step(0.6, top) * ends * (k == 1 ? 0.45 : 1.0);
        }
    } else {
        // Floor: a grid that rushes towards the viewer.
        float y = ground - p.y;
        float z = 26.0 / (y + 1.3);
        // Lines meet below the sun. Far to the side they lean only so much, as if one looked around.
        float x = p.x - HEAD, bend = 95.0 * tanh(x / 95.0);
        float wx = bend * z * 0.022 + (x - bend) * 0.036;
        float wz = z * 2.5 + drive * 2.4;
        // Lines keep a width of one pixel; where they would get closer than that, they fade instead of flickering.
        float px_x = 0.022 * z * PX * (1.0 + abs(bend) / (y + 1.3)), px_z = 26.0 * 2.5 / ((y + 1.3) * (y + 1.3)) * PX;
        float wide_x = max(0.018, px_x), wide_z = max(0.030, px_z);
        float gx = smoothstep(wide_x, wide_x * 0.25, abs(fract(wx + 0.5) - 0.5)) * smoothstep(0.42, 0.10, px_x);
        float gz = smoothstep(wide_z, wide_z * 0.25, abs(fract(wz + 0.5) - 0.5)) * smoothstep(0.46, 0.16, px_z);
        float fade = smoothstep(26.0, 6.0, y) * ends;
        // Beats run down the road as brighter rows.
        float wave = exp(-pow(fract(wz * 0.25) - 0.5, 2.0) * 26.0);
        vec3 tone = mix(cyan, pink, sat(0.25 + y / 20.0));
        solid = mix(vec3(0.045, 0.016, 0.100), vec3(0.020, 0.010, 0.050), sat(y / 20.0));
        a = 0.80 * fade;
        light += tone * max(gx, gz) * fade * mix(0.16, 0.42 + 0.50 * wave * BASS + 0.45 * PULSE, played);
        light += pink * exp(-y * 0.55) * 0.42 * ends * mix(0.4, 1.0, played);
        // The sun in the wet asphalt.
        float mirror = exp(-abs(x) * 0.055) * exp(-y * 0.09) * (0.55 + 0.45 * noise(vec2(p.x * 0.12, y * 1.3 - drive * 3.0)));
        light += vec3(1.0, 0.42, 0.45) * mirror * (0.24 + 0.35 * bump);
    }

    // Laser: the waveform twice, in two colours that swing against each other.
    vec4 w = row(0, t), l = row(0, t - 1.0 / 255.0), r = row(0, t + 1.0 / 255.0);
    vec2 slope = (r.xy - l.xy) * 127.5 / BAR_W;
    float live = smoothstep(HEAD + 0.5, HEAD - 1.5, p.x) * smoothstep(-2.0, 1.0, p.x);
    float power = 0.62 + 0.42 * LOUD + 0.35 * PULSE;
    vec3 rays = beam(p, w.y, slope.y, pink, 0.30) * 0.72 + beam(p, w.x, slope.x, cyan, 0.62);
    light += rays * live * power;
    solid *= 1.0 - 0.35 * live * exp(-abs(p.y) * 0.35);
    // Ahead the beam is only a thin guide.
    float guide = smoothstep(0.35 + PX, 0.1, abs(p.y)) * step(HEAD, p.x) * step(p.x, BAR_W);
    light += guide * vec3(0.32, 0.36, 0.52);
    finish(solid, a, light);
}
