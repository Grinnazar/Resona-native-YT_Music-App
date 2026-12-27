// Graveyard in the look of 1996: coarse picture, 15 bit colour, ordered dithering, fog that hides
// the far end. Row 0: candle light. Field: fog (amount, -, wind). Canvas: everything that stands there.

float bayer(ivec2 i) {
    const int m[16] = int[16](0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
    return (float(m[(i.y & 3) * 4 + (i.x & 3)]) + 0.5) / 16.0;
}

void main() {
    float cell = KNOB_A.x, ground = KNOB_A.y, glow = KNOB_A.z, gust = KNOB_A.w;
    ivec2 id = ivec2(floor(vec2(v_p.x + SIDE, UP - v_p.y) / cell));
    vec2 p = vec2((float(id.x) + 0.5) * cell - SIDE, UP - (float(id.y) + 0.5) * cell);
    float d = bayer(id);
    float played = smoothstep(HEAD + 22.0, HEAD - 26.0, p.x);
    vec3 teal = vec3(0.44, 0.675, 0.70), pink = vec3(1.0, 0.34, 0.60), wax = vec3(1.0, 0.54, 0.30);
    float candles = row(0, p.x / BAR_W).x;
    float y = p.y - ground;
    vec3 lamp = pink * exp(-length((p - KNOB_B.xy) * vec2(1.0, 1.25)) * 0.115) * (0.45 + 0.75 * glow);

    // Night sky: haze above the horizon and the moon behind it.
    float patchy = 0.55 + 0.75 * noise(vec2(p.x * 0.014 - TIME * 0.03, p.y * 0.03));
    float a = exp(-max(y - 6.0, 0.0) * mix(0.052, 0.034, played)) * patchy * mix(0.26, 0.92, played) * smoothstep(UP, UP - 26.0, p.y);
    vec3 solid = teal * mix(0.24, 0.74, played);
    vec2 to_moon = p - KNOB_B.zw;
    float disc = length(to_moon) - 12.5;
    float seas = smoothstep(0.50, 0.62, noise(to_moon * 0.16 + 3.0));
    vec3 face = mix(vec3(0.86, 0.94, 0.90), vec3(0.60, 0.72, 0.72), seas) * (0.80 + 0.20 * glow);
    float moon = step(disc, 0.0);
    solid = mix(solid, face, moon);
    a = max(a, moon * 0.92);
    float halo = exp(-max(disc, 0.0) * 0.075) * (1.0 - moon);
    solid = mix(solid, teal * 0.95, halo * 0.6);
    a = max(a, halo * 0.40);

    // Fog bank behind the stones: they stand out against it.
    vec4 s = field(p);
    float fog = 1.0 - exp(-s.r * 1.05);
    float deep = smoothstep(-DOWN, -DOWN + 10.0, p.y);
    float back = fog * smoothstep(36.0, 6.0, p.y) * mix(0.58, 0.86, played);
    vec3 mist = teal * mix(0.34, 0.92, played) + wax * candles * 0.10 + lamp * 0.30;
    solid = mix(solid * a, mist, back) / max(a + back * (1.0 - a), 1e-3);
    a += back * (1.0 - a);

    // Earth with tufts, lit by the candles that stand on it.
    float soil_top = ground + 1.0 + (noise(vec2(p.x * 0.05, SEED * 40.0)) - 0.5) * 3.0 + step(0.62, hash11(float(id.x) + SEED * 71.0)) * cell;
    if (p.y < soil_top) {
        float n = noise(p * vec2(0.18, 0.30) + SEED * 20.0);
        solid = mix(vec3(0.040, 0.052, 0.064), vec3(0.085, 0.108, 0.112), n) * mix(0.62, 1.0, played);
        solid += wax * candles * exp(-abs(y + 7.0) * 0.13) * (0.10 + 0.24 * n) + lamp * 0.34 * (0.6 + 0.6 * n);
        a = deep;
    }

    vec2 size = vec2(textureSize(u_pixels, 0));
    vec4 c = vec4(0.0);
    if (id.x >= 0 && id.y >= 0 && float(id.x) < size.x && float(id.y) < size.y) c = texelFetch(u_pixels, id, 0);
    solid = (solid * a * (1.0 - c.a) + c.rgb) / max(c.a + a * (1.0 - c.a), 1e-3);
    a = c.a + a * (1.0 - c.a);

    // A thin veil in front of their feet.
    float veil = fog * smoothstep(ground + 7.0, ground - 10.0, p.y) * deep * 0.50 * (1.0 - 0.5 * gust);
    veil = floor(veil * 6.0 + d) / 6.0;
    solid = mix(solid * a, mist * 0.85, veil) / max(a + veil * (1.0 - a), 1e-3);
    a += veil * (1.0 - a);

    vec3 light = wax * candles * exp(-abs(y + 1.0) * 0.12) * 0.10 * (1.0 - 0.5 * gust) + lamp * 0.40;

    // Where hardly anything is left the picture ends, instead of in lonely dots.
    a = max(a - 0.055, 0.0) * 1.058;

    // Fifteen bits per pixel.
    vec3 sum = sat3(solid) * sat(a) + max(light, 0.0);
    sum = floor(sum * 17.0 + d) / 17.0;
    a = floor(sat(a) * 17.0 + d) / 17.0;
    float side = min(p.x + SIDE, BAR_W + SIDE - p.x) / 18.0;
    float edge = min(side, min((UP - p.y) / 11.0, (p.y + DOWN) / 8.0));
    float keep = step(d, edge * 1.05);
    frag = vec4(sat3(sum), sat(a)) * keep * FADE;
}
