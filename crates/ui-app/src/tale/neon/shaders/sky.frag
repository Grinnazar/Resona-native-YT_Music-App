// What is behind everything. KNOB(0): colour at the horizon and how high it reaches,
// KNOB(1): colour above and stars, KNOB(2): colour of the clouds and how many there are.
uniform sampler2D u_noise;
in vec2 v_uv;
out vec4 o_color;

float cloud(vec2 p) {
    return texture(u_noise, p).r * 0.55 + texture(u_noise, p * 2.3 + 0.4).g * 0.3 + texture(u_noise, p * 5.1 + 0.1).b * 0.15;
}

float stars(vec2 p, float many) {
    vec2 id = floor(p), f = fract(p) - 0.5;
    float h = hash(id);
    vec2 at = (hash2(id + 7.0) - 0.5) * 0.7;
    return step(1.0 - many, h) * smoothstep(0.09, 0.0, length(f - at)) * (0.4 + 0.6 * sin(TIME * (1.0 + 3.0 * h) + h * 60.0) * 0.5 + 0.3);
}

void main() {
    vec2 q = v_uv * 2.0 - 1.0;
    vec3 d = normalize(AHEAD.xyz + RIGHT.xyz * q.x * RIGHT.w + UP.xyz * q.y * UP.w), c;
    float up = d.z, a = atan(d.x, d.y);
    vec4 low = KNOB(0), high = KNOB(1), fog = KNOB(2), own = KNOB(3);
    if (SKY == 1) {
        // A far light in the haze, around the point that is straight ahead on the ground.
        float e = length(vec2(a * 1.6, (up - 0.03) * 2.2));
        c = low.rgb * low.w * (exp(-e * 9.0) * 2.2 + exp(-e * 2.6) * 0.30 + 0.02);
    } else if (SKY == 3) {
        // A river of stars.
        vec2 p = vec2(a, up) * 9.0;
        float river = texture(u_noise, vec2(a * 0.35, up * 0.5 + 0.1)).r;
        c = mix(high.rgb, low.rgb, smoothstep(0.5, -0.1, abs(up))) * (0.35 + 0.9 * river);
        c += (stars(p * 2.0, 0.24) + stars(p * 4.7 + 3.0, 0.30) * 0.6) * (0.5 + river) * high.w * vec3(0.85, 0.9, 1.0);
    } else {
        c = high.rgb + low.rgb * exp(-max(up, 0.0) / max(low.w, 0.01));
        if (up > 0.0) {
            vec2 p = d.xy / (up + 0.12) * 0.055 + vec2(TIME * 0.0012, 0.0);
            float k = smoothstep(0.62 - 0.3 * fog.w, 0.95 - 0.2 * fog.w, cloud(p + SEED));
            float thin = smoothstep(0.02, 0.28, up);
            c += stars(vec2(a * 22.0, up * 26.0), 0.12) * high.w * (1.0 - k) * thin * vec3(0.8, 0.88, 1.0);
            c = mix(c, fog.rgb * (0.35 + 1.1 * k) + low.rgb * 0.25 * exp(-up * 4.0), k * 0.85 * thin);
        }
        if (SKY == 2) {
            // The sun of old video games. The haze slices it, the more of it the louder that part of the sound is.
            vec2 s = vec2(a - own.x, up - own.y) / (0.20 + 0.006 * PULSE);
            float r = length(s), n = (0.70 - s.y) * 5.0, i = floor(n);
            float gap = step(0.0, n) * (0.07 + 0.065 * i) * (0.40 + 1.3 * band(0.05 + 0.12 * i)), soft = fwidth(n) + 1e-4;
            float disc = smoothstep(1.015, 0.985, r) * smoothstep(gap - soft, gap + soft, 1.0 - abs(fract(n) * 2.0 - 1.0));
            c += vec3(1.0, 0.30, 0.42) * exp(-r * 1.5) * (0.22 + 0.20 * PULSE) * own.z;
            c = mix(c, mix(vec3(1.05, 0.10, 0.38), vec3(1.15, 0.62, 0.20), smoothstep(-0.8, 0.8, s.y)) * (1.0 + 0.25 * PULSE), disc * own.z);
        }
    }
    if (FLIP && SKY != 1) c *= 0.9;
    o_color = vec4(c, 1.0);
}
