// The pages of the pop-up book: mountains of cut paper that rise where the song has been, a strip of
// ground and the red ribbon that shows the way. Row 0: how far the page is open. Row 1: spectrum.

// Sun, far, middle and near mountains, ground and its depth, for each of the four lands.
const vec3 INKS[24] = vec3[24](
    vec3(0.965, 0.910, 0.796), vec3(0.945, 0.659, 0.353), vec3(0.871, 0.439, 0.267), vec3(0.576, 0.188, 0.227), vec3(0.604, 0.290, 0.173), vec3(0.235, 0.165, 0.188),
    vec3(1.000, 0.953, 0.824), vec3(0.643, 0.784, 0.808), vec3(0.361, 0.541, 0.573), vec3(0.153, 0.353, 0.322), vec3(0.361, 0.478, 0.204), vec3(0.122, 0.200, 0.160),
    vec3(1.000, 0.640, 0.330), vec3(0.706, 0.800, 0.886), vec3(0.431, 0.592, 0.769), vec3(0.247, 0.400, 0.600), vec3(0.900, 0.935, 0.975), vec3(0.345, 0.498, 0.675),
    vec3(1.000, 0.690, 0.227), vec3(0.949, 0.353, 0.063), vec3(0.702, 0.110, 0.141), vec3(0.322, 0.067, 0.086), vec3(0.470, 0.100, 0.110), vec3(0.150, 0.040, 0.055));
const vec3 CREAM = vec3(1.0, 0.93, 0.82);

// A line cut with a knife: straight from corner to corner.
float zigzag(float x, float cell, float key) {
    float i = floor(x / cell);
    return mix(hash11(i + key), hash11(i + 1.0 + key), fract(x / cell));
}

// Mountains side by side; each listens to its own part of the music.
float peaks(float x, float cell, float key, float steep) {
    float c = floor(x / cell), top = 0.0;
    for (int i = -1; i <= 1; i++) {
        float n = c + float(i), a = hash11(n * 1.7 + key), b = hash11(n * 2.3 + key + 9.1);
        float d = x / cell - (n + 0.25 + 0.5 * b);
        top = max(top, (0.45 + 0.55 * a) * (0.78 + 0.42 * row(1, b).x) - abs(d) * steep * (d > 0.0 ? 1.2 : 0.85));
    }
    return top;
}

// Lays a sheet of paper on top: everything below `top`, with a pale edge and a shadow behind it.
void lay(inout vec4 c, float top, vec3 ink, float grain) {
    float slope = clamp(dFdx(top) / PX, -3.0, 3.0);
    float d = (v_p.y - top) / sqrt(1.0 + slope * slope);
    c.rgb *= 1.0 - 0.5 * exp(-max(d, 0.0) * 0.42) * step(-0.5, d);
    vec3 paper = ink * (0.90 + 0.20 * grain) * (1.0 - 0.16 * smoothstep(0.0, 26.0, -d));
    paper = mix(paper, CREAM * (0.45 + 0.55 * dot(ink, vec3(0.4, 0.4, 0.2)) + 0.25), smoothstep(-1.15, -0.45, d) * 0.80);
    c = mix(c, vec4(paper, 1.0), cover(d));
}

void main() {
    vec2 p = v_p;
    float ground = KNOB_A.x, walked = KNOB_A.y, proud = KNOB_A.z;
    float open = row(0, p.x / BAR_W).x;
    float played = smoothstep(HEAD + 2.0, HEAD - 2.0, p.x);
    float border = p.x + (zigzag(p.y + SEED * 90.0, 4.0, 3.0) - 0.5) * 9.0;
    int land = 6 * clamp(int(border / BAR_W * 4.0), 0, 3);
    // Mountains are sharper in the snow and the burning land.
    float sharp = land >= 12 ? 1.0 : 0.0;
    float far_x = p.x + walked * 0.22 + SEED * 900.0, mid_x = p.x + walked * 0.45 + SEED * 500.0, near_x = p.x + walked;
    float grain = noise(vec2(near_x, p.y) * 1.7) * 0.6 + noise(vec2(near_x * 0.35, p.y * 0.5)) * 0.4;
    vec4 c = vec4(0.0);

    // The sun rises behind the warrior, with rays cut out of paper.
    vec2 s = p - vec2(HEAD, 7.0);
    float r = length(s), a = atan(s.y, s.x);
    float disc = 17.5 + 2.2 * PULSE * LOUD + 6.0 * proud;
    float ray = abs(fract(a / TAU * 18.0 + TIME * 0.04) - 0.5) * 2.0;
    float reach = disc + 3.0 + (4.0 + 9.0 * BASS + 10.0 * FLASH) * (1.0 - ray);
    int here = 6 * clamp(int(HEAD / BAR_W * 4.0), 0, 3);
    if (p.y > ground) {
        c = mix(c, vec4(INKS[here + 1] * 0.92, 1.0), cover(r - reach) * step(disc + 1.2, r));
        c.rgb *= 1.0 - 0.45 * exp(-max(r - disc, 0.0) * 0.5) * step(disc, r);
        vec3 face = mix(INKS[here], INKS[here + 1], smoothstep(disc - 5.6, disc - 5.0, r) * 0.55) * (0.93 + 0.12 * grain);
        c = mix(c, vec4(face, 1.0), cover(r - disc));
    }

    if (open > 0.005) {
        float tooth = zigzag(near_x, 3.4, 5.0);
        lay(c, ground - 1.0 + open * (8.0 + 33.0 * peaks(far_x, 74.0, 3.0, mix(1.0, 1.7, sharp)) + 1.6 * zigzag(far_x, 5.0, 8.0)), INKS[land + 1], grain);
        lay(c, ground - 1.0 + open * (5.0 + 22.0 * peaks(mid_x, 52.0, 41.0, mix(0.9, 1.5, sharp)) + 1.8 * zigzag(mid_x, 4.2, 28.0)), INKS[land + 2], grain);
        lay(c, ground - 1.0 + open * (3.0 + 8.0 * zigzag(near_x * 0.75, 31.0, 77.0) + 2.4 * tooth), INKS[land + 3], grain);
    }

    // The ground goes all the way, but ahead it lies in the shade.
    vec3 soil = INKS[land + 4], deep = INKS[land + 5];
    float shade = mix(0.36, 1.0, played);
    vec4 strip = vec4(0.0);
    lay(strip, ground + 1.2 * zigzag(near_x, 7.0, 13.0), mix(soil, vec3(dot(soil, vec3(0.33))), 0.5 - 0.5 * played), grain);
    lay(strip, ground - 5.0 - 2.4 * zigzag(near_x, 11.0, 23.0), mix(deep, vec3(dot(deep, vec3(0.33))), 0.4 - 0.4 * played), grain);
    strip.rgb *= shade;

    // The way: dashes on the map ahead, a red ribbon behind.
    float wave = -14.2 + 1.3 * sin(p.x * 0.045 - TIME * 1.6) * (0.4 + 0.8 * BASS) + 0.9 * PULSE * sin(p.x * 0.11);
    float off = p.y - wave;
    vec3 red = mix(vec3(0.62, 0.05, 0.09), vec3(0.92, 0.15, 0.17), smoothstep(-1.9, 1.6, off)) * (0.92 + 0.16 * grain);
    red = mix(red, vec3(1.0, 0.80, 0.70), smoothstep(1.1, 1.7, off) * 0.7);
    strip.rgb *= 1.0 - 0.45 * played * smoothstep(3.4, 1.0, abs(off + 0.9));
    strip.rgb = mix(strip.rgb, red, cover(abs(off) - 1.9) * step(p.x, HEAD) * step(0.0, p.x));
    float dash = cover(max(abs(off) - 0.65, abs(fract((p.x + walked) / 9.0) - 0.5) * 9.0 - 2.4));
    strip.rgb = mix(strip.rgb, CREAM * 0.62, dash * 0.75 * step(HEAD + 4.0, p.x) * step(p.x, BAR_W));

    // Torn off at the bottom.
    float hem = -20.5 - 2.6 * zigzag(near_x, 4.6, 61.0);
    strip *= cover(hem - p.y);
    c = strip + c * (1.0 - strip.a);

    vec3 light = CREAM * 0.12 * HOVER * exp(-pow((p.x - HOVER_X) / 34.0, 2.0)) * c.a;
    finish(c.rgb / max(c.a, 1e-3), c.a, light);
}
