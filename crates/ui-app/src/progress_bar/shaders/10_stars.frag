// Nebula around the constellation: folded clouds of gas, lit where the song has been.
// Row 0: light that runs along the lines, light of a nova.

void main() {
    vec2 p = v_p;
    float drift = KNOB_A.x;
    vec4 run = row(0, p.x / BAR_W);
    float played = smoothstep(HEAD + 26.0, HEAD - 34.0, p.x);
    float ends = smoothstep(-SIDE, 20.0, p.x) * smoothstep(BAR_W + SIDE, BAR_W - 20.0, p.x);

    vec2 q = p * vec2(0.021, 0.034) + vec2(SEED * 40.0, 0.0);
    vec2 fold = vec2(fbm(q + vec2(0.0, drift * 0.06)), fbm(q + vec2(5.2, 1.3 - drift * 0.05)));
    vec2 fold2 = vec2(fbm(q + 2.6 * fold + vec2(1.7, 9.2)), fbm(q + 2.6 * fold + vec2(8.3, 2.8) + drift * 0.03));
    float gas = fbm(q + 2.4 * fold2);
    float veil = smoothstep(0.30, 0.85, gas);
    // The clouds keep to the line, but fray out unevenly.
    float middle = (noise(vec2(p.x * 0.012 + SEED * 9.0, 4.0)) - 0.5) * 22.0 + 4.0;
    float spread = 15.0 + 13.0 * noise(vec2(p.x * 0.017, SEED * 33.0));
    float band = exp(-pow((p.y - middle) / spread, 2.0));
    float amount = veil * band * ends;

    vec3 deep = vec3(0.10, 0.16, 0.52), violet = vec3(0.44, 0.17, 0.72), rose = vec3(0.96, 0.36, 0.56), gold = vec3(1.0, 0.72, 0.38);
    vec3 tone = mix(deep, violet, smoothstep(0.35, 0.62, fold.x));
    tone = mix(tone, rose, smoothstep(0.46, 0.74, fold2.y) * 0.75);
    tone = mix(tone, gold, smoothstep(0.60, 0.86, fold2.x) * 0.60);
    float dark = smoothstep(0.52, 0.72, fbm(q * 2.1 + fold * 1.8 + 17.0));  // dust lanes in front
    float glow = mix(0.15, 0.62 + 0.50 * LOUD, played) + run.x * 0.55 * played + run.y * 1.8;
    vec3 light = tone * amount * glow * (1.0 - 0.72 * dark);
    light += tone * pow(amount, 3.0) * glow * 0.8;
    // Thin gas in front dims the background a little, which gives the light something to sit on.
    float a = amount * (0.24 + 0.26 * dark) * mix(0.5, 1.0, played);
    finish(vec3(0.018, 0.018, 0.055), a, light);
}
