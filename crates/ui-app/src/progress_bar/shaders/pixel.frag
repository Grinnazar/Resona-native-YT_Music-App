// Pixel sea: computed on a coarse grid, with few colours and ordered dithering between them.
// A day passes along the bar: a pink morning, a red evening, the night. Row 0: height of the near and the
// far waves, foam of both. The canvas on top holds ship, rocks, coins, rain.

float bayer(ivec2 i) {
    const int m[16] = int[16](0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
    return (float(m[(i.y & 3) * 4 + (i.x & 3)]) + 0.5) / 16.0;
}

vec3 water(int i) {
    const vec3 c[7] = vec3[7](vec3(0.043, 0.075, 0.180), vec3(0.063, 0.145, 0.310), vec3(0.090, 0.255, 0.470),
                              vec3(0.140, 0.390, 0.610), vec3(0.290, 0.580, 0.750), vec3(0.560, 0.800, 0.880), vec3(0.930, 0.975, 0.985));
    return c[clamp(i, 0, 6)];
}

// The same water in the evening.
vec3 wine(int i) {
    const vec3 c[7] = vec3[7](vec3(0.110, 0.050, 0.165), vec3(0.185, 0.085, 0.250), vec3(0.290, 0.130, 0.330),
                              vec3(0.470, 0.200, 0.350), vec3(0.760, 0.350, 0.340), vec3(0.980, 0.610, 0.400), vec3(1.000, 0.930, 0.800));
    return c[clamp(i, 0, 6)];
}

// Sky from the horizon up: four colours for each of four hours.
const vec3 SKY[16] = vec3[16](
    vec3(1.000, 0.850, 0.600), vec3(0.965, 0.660, 0.620), vec3(0.640, 0.500, 0.700), vec3(0.350, 0.410, 0.690),
    vec3(1.000, 0.640, 0.290), vec3(0.900, 0.350, 0.230), vec3(0.560, 0.180, 0.240), vec3(0.260, 0.100, 0.200),
    vec3(0.780, 0.330, 0.330), vec3(0.470, 0.190, 0.340), vec3(0.230, 0.110, 0.290), vec3(0.090, 0.065, 0.180),
    vec3(0.200, 0.210, 0.430), vec3(0.120, 0.140, 0.320), vec3(0.070, 0.085, 0.220), vec3(0.035, 0.045, 0.130));

vec3 sky(float hour, float high, float d) {
    // Few colours, and dots between them.
    float when = min(floor(hour * 3.0 + d) / 3.0, 2.99);
    int h = int(when) * 4;
    float up = floor(sat(high) * 9.0 + d) / 3.0;
    int i = min(int(up), 2);
    return mix(mix(SKY[h + i], SKY[h + i + 1], up - float(i)), mix(SKY[h + i + 4], SKY[h + i + 5], up - float(i)), fract(when));
}

void main() {
    float cell = KNOB_A.x, storm = KNOB_A.y, march = KNOB_A.z, struck = KNOB_A.w;
    ivec2 id = ivec2(floor(vec2(v_p.x + SIDE, UP - v_p.y) / cell));
    vec2 p = vec2((float(id.x) + 0.5) * cell - SIDE, UP - (float(id.y) + 0.5) * cell);
    float d = bayer(id);
    vec3 solid = vec3(0.0);
    float a = 0.0;
    float played = p.x < HEAD ? 1.0 : 0.0;

    // Where the ship has been there is a sky, and the sun sinks into the sea behind it.
    float hour = clamp((p.x / BAR_W) * 3.0 - 0.15, 0.0, 3.0);
    float high = sat((p.y + 2.0) / 46.0);
    float open = smoothstep(HEAD + 14.0, HEAD - 22.0, p.x);
    vec3 day = sky(hour, high, d);
    vec2 sun = KNOB_B.xy;
    float r = length(p - sun), wide = KNOB_B.z;
    bool moon = KNOB_B.w > 0.5;
    vec3 shine = moon ? vec3(0.90, 0.94, 1.00) : mix(vec3(1.00, 0.95, 0.76), vec3(1.00, 0.80, 0.44), sat(hour - 0.4));
    if (r < wide) day = moon && length(p - sun - vec2(4.0, 3.0)) < 2.6 ? shine * 0.80 : shine;
    else if (exp(-(r - wide) * 0.13) * 0.85 > d) day = mix(day, shine, 0.36);

    // Clouds with a lit upper side; in a storm they close in.
    float off = p.y - (UP - 18.0);
    vec2 q = vec2(p.x * 0.020 - march * 0.10, p.y * 0.066 + 3.0);
    float bank = fbm(q) - (off > 0.0 ? off * 0.020 : off * -0.016) + storm * 0.16 - 0.46;
    float level = bank * 5.0 + (d - 0.5) * 0.7;
    float under = fbm(q + vec2(0.0, 0.20)) - fbm(q);
    if (level > 0.35) {
        vec3 light = mix(sky(hour, 0.10, 0.5), vec3(1.0, 0.94, 0.90), 0.35 * sat(1.6 - hour)), dark = sky(hour, 0.62, 0.5) * 0.92;
        day = under < -0.03 + 0.10 * (d - 0.5) ? light : mix(light, dark, 0.62);
    }
    // Ahead it is still night: only clouds and stars.
    float cloud = bank + storm * 0.20 + 0.02;
    float level2 = cloud * 5.0 + (d - 0.5) * 0.9;
    if (level2 > 0.35) {
        solid = level2 > 1.6 ? vec3(0.215, 0.250, 0.360) : level2 > 0.95 ? vec3(0.150, 0.180, 0.275) : vec3(0.100, 0.122, 0.200);
        a = 0.92;
    } else {
        float s = hash21(vec2(id) + 0.5 + floor(SEED * 97.0));
        float blink = 0.5 + 0.5 * sin(TIME * (1.0 + 3.0 * fract(s * 91.0)) + s * 400.0);
        if (s > 0.9955 && p.y > 8.0) { solid = mix(vec3(0.36, 0.42, 0.62), vec3(0.88, 0.92, 1.0), step(0.5, blink)); a = 1.0 - storm; }
        if (s > 0.990 && hour > 2.0 && p.y > 8.0 && r > wide) day = mix(day, vec3(0.95, 0.96, 1.0), step(0.4, blink));
    }
    if (open > d) {
        solid = day;
        a = 1.0;
    }
    solid += a * struck * vec3(0.35, 0.40, 0.55);

    // Two rows of waves, the far one first.
    for (int k = 0; k < 2; k++) {
        vec4 s = row(0, p.x / BAR_W), l = row(0, (p.x - 4.0) / BAR_W), r = row(0, (p.x + 4.0) / BAR_W);
        bool near = k == 1;
        float h = near ? s.x : s.y;
        float slope = (near ? r.x - l.x : r.y - l.y) / 8.0;
        float foam = near ? s.z : s.w;
        float deep = (h - p.y) / cell; // in picture pixels
        if (deep < 0.0) continue;
        // Strokes of light and dark run along with the waves.
        vec2 run = vec2(p.x * 0.050 - march * (near ? 0.55 : 0.32), deep * 0.30 + p.x * 0.010 * slope);
        float stroke = noise(run + vec2(0.0, march * 0.12)) * 0.62 + noise(run * vec2(2.9, 1.9) + 7.0) * 0.38;
        float shade = 3.5 - deep * 0.34 + (stroke - 0.5) * 4.0 - slope * 2.6 + storm * 0.35;
        if (deep < 1.0) shade += 1.3;
        // Foam lies on the crest and hangs down its back in shreds.
        float lace = noise(vec2(p.x * 0.23 - march * 0.4, deep * 0.55));
        if (deep < 0.9 + foam * 1.6 && foam > 0.16) shade = 6.4;
        else if (foam * 1.5 - deep * 0.21 > lace) shade += 2.4;
        int tone = int(floor(shade + d * 0.95));
        int shadeOf = near ? tone : min(tone, 4) - 1;
        // In the evening the sea turns to wine, at night it is blue again.
        float evening = smoothstep(0.35, 1.1, hour) * smoothstep(2.9, 2.1, hour);
        vec3 c = evening > d ? wine(shadeOf) : water(shadeOf);
        if (!near) c = mix(c, played > 0.5 ? sky(hour, 0.16, 0.5) : vec3(0.130, 0.165, 0.270), 0.30);
        // A path of light leads to the sun.
        if (played > 0.5 && abs(p.x - sun.x) < 4.0 + deep * 0.9 && noise(vec2(p.x * 0.16, deep * 0.9 - TIME * 1.4)) > 0.62 - 0.12 * d) c = shine;
        // The part of the voyage that lies ahead is still night.
        if (played < 0.5) {
            float grey = dot(c, vec3(0.30, 0.52, 0.18));
            c = mix(vec3(0.030, 0.040, 0.085), vec3(0.300, 0.370, 0.500), grey * 0.72);
        }
        // Lamp light on the water around the ship.
        vec2 to = p - vec2(HEAD + 12.0, h);
        float lamp = exp(-abs(to.x) * 0.055) * exp(-deep * 0.15) * (0.55 + 0.5 * stroke);
        if (lamp > d * 0.75 + 0.12) c = mix(c, tone > 3 ? vec3(1.0, 0.82, 0.46) : vec3(0.86, 0.44, 0.18), 0.78);
        c += struck * vec3(0.18, 0.22, 0.30);
        solid = c;
        a = 1.0;
    }

    vec2 size = vec2(textureSize(u_pixels, 0));
    ivec2 i = ivec2(id);
    if (i.x >= 0 && i.y >= 0 && float(i.x) < size.x && float(i.y) < size.y) {
        vec4 c = texelFetch(u_pixels, i, 0);
        solid = solid * a * (1.0 - c.a) + c.rgb;
        a = c.a + a * (1.0 - c.a);
        solid /= max(a, 1e-3);
    }

    // The picture ends in loose pixels instead of a straight cut.
    float side = min(p.x + SIDE, BAR_W + SIDE - p.x) / 16.0;
    float edge = min(side, min((UP - p.y) / 10.0, (p.y + DOWN) / 9.0));
    a *= step(d, edge * 1.05);
    frag = vec4(sat3(solid) * a, a) * FADE;
}
