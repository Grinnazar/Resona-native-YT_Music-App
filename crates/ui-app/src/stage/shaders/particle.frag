in vec2 v_uv;
in vec2 v_p;
flat in vec4 v_info;
flat in vec4 v_color;
out vec4 frag;

const float KIND_EMBER = 0.0;
const float KIND_SMOKE = 1.0;
const float KIND_FIRE = 2.0;
const float KIND_BLOB = 3.0;
const float KIND_BUBBLE = 4.0;
const float KIND_RING = 5.0;
const float KIND_SHADOW = 6.0;
const float KIND_GLOW = 7.0;
const float KIND_CABLE = 8.0;
const float KIND_BOLT = 10.0;
const float KIND_WAVE = 11.0;
const float KIND_FLASH = 12.0;

bool is(float k) { return abs(v_info.x - k) < 0.5; }

void main() {
    vec2 uv = v_uv;
    float r = length(uv);
    float age = v_info.y, seed = v_info.z, heat = v_info.w;
    vec4 c = vec4(0.0);

    if (is(KIND_SMOKE)) {
        if (r > 1.0) discard;
        float n = texture(u_noise, uv * 0.17 + seed * vec2(3.7, 7.1) + vec2(0.0, u_time.x * 0.010)).r * 0.60
                + texture(u_noise, uv * 0.36 + seed * vec2(9.2, 2.3) - vec2(0.0, u_time.x * 0.016)).g * 0.50;
        float body = smoothstep(0.30, 1.02, (1.0 - r) * 0.92 + (n - 0.30) * 0.85) * smoothstep(1.0, 0.62, r);
        // Ash (heat above one) only turns opaque once it has cleared the bright jet.
        float fade = smoothstep(0.0, heat > 1.0 ? 0.20 : 0.12, age) * (1.0 - smoothstep(0.45, 1.0, age));
        float a = v_color.a * body * fade;
        // Lit by whatever burns below; young ash still glows from inside.
        float e = eruption_light(v_p);
        float glow = heat * (1.0 - smoothstep(0.0, 0.42, age));
        vec3 col = v_color.rgb * (0.78 + 0.45 * n);
        col += vec3(1.0, 0.31, 0.07) * (glow * 0.26 + min(e, 1.0) * 0.12) * (0.4 + 1.1 * (1.0 - n));
        c = vec4(col * a, a);
    } else if (is(KIND_FIRE)) {
        if (r > 1.0) discard;
        float n = texture(u_noise, uv * 0.19 + seed * vec2(5.1, 3.3) + vec2(0.0, age * 0.35)).r * 0.62
                + texture(u_noise, uv * 0.42 + seed * vec2(1.7, 8.9) + vec2(age * 0.2, 0.0)).a * 0.42;
        float flame = (1.0 - r) * 1.12 + (n - 0.52) * 1.15 - age * 0.62;
        float a = smoothstep(0.06, 0.20, flame) * (1.0 - smoothstep(0.72, 1.0, age));
        vec3 col = lava_ramp((0.36 + flame * 0.95) * mix(1.12, 0.62, age) * heat);
        c = vec4(col * a, a * mix(0.55, 0.80, age));
    } else if (is(KIND_BLOB)) {
        float n = texture(u_noise, uv * 0.10 + seed * vec2(4.0, 9.0)).r;
        float d = r * 1.9 + (n - 0.5) * 0.45;
        float a = 1.0 - smoothstep(0.86, 1.02, d);
        float h = 1.00 - 0.30 * smoothstep(0.2, 1.0, d) - 0.20 * smoothstep(0.5, 0.7, n) - 0.12 * age;
        c = vec4(lava_ramp(h) * a, a);
        c.rgb += vec3(1.0, 0.36, 0.08) * 0.42 * pow(max(1.0 - r, 0.0), 2.0) * (1.0 - a);
    } else if (is(KIND_BUBBLE)) {
        // A dome that swells, thins out and pops.
        float grow = smoothstep(0.0, 0.75, age);
        vec2 q = vec2(uv.x * 1.6, (uv.y - 0.28) * 1.3) / max(0.25 + 0.75 * grow, 0.01);
        q.y *= q.y > 0.0 ? 2.8 : 1.12;
        float d = length(q);
        float a = 1.0 - smoothstep(0.94, 1.02, d);
        float rim = smoothstep(0.62, 0.97, d);
        float shine = smoothstep(0.34, 0.06, length(q - vec2(-0.34, -0.46)));
        float h = 0.50 + 0.16 * grow - 0.16 * q.y + 0.36 * rim + 0.10 * u_music.z;
        c = vec4((lava_ramp(h) + vec3(0.75, 0.62, 0.38) * shine * 0.75) * a, a * 0.96);
        float puddle = length(vec2(uv.x * 1.15, (uv.y - 0.36) * 3.4));
        c += vec4(vec3(1.0, 0.58, 0.16) * 0.55, 0.30) * smoothstep(1.0, 0.55, puddle) * (1.0 - a) * grow;
        c *= smoothstep(0.0, 0.10, age);
    } else if (is(KIND_RING)) {
        float w = max(0.13 * (1.0 - age) + 0.03, fwidth(r) * 1.6);
        float ring = smoothstep(w, 0.0, abs(r - 0.82));
        float a = ring * v_color.a * (1.0 - age) * (1.0 - age);
        c = vec4(v_color.rgb * a, a * 0.25);
    } else if (is(KIND_SHADOW)) {
        float a = v_color.a * smoothstep(1.0, 0.1, r);
        c = vec4(v_color.rgb * a, a);
    } else if (is(KIND_GLOW)) {
        float g = pow(max(1.0 - r, 0.0), 2.2) * v_color.a;
        c = vec4(v_color.rgb * g, 0.0);
    } else if (is(KIND_EMBER)) {
        float core = smoothstep(0.42, 0.16, r);
        float halo = pow(max(1.0 - r, 0.0), 2.4) * 0.55;
        float tw = 0.72 + 0.28 * sin(u_time.x * (9.0 + 14.0 * seed) + seed * 40.0);
        float f = tw * smoothstep(0.0, 0.08, age) * (1.0 - smoothstep(0.55, 1.0, age));
        vec3 tone = vec3(1.0, 0.48, 0.12), bright = vec3(1.0, 0.86, 0.50), rim = vec3(1.0, 0.32, 0.07);
        if (heat > 1.5) { tone = v_color.rgb; bright = vec3(0.95, 0.97, 1.0); rim = v_color.rgb * 0.8; }
        c = vec4((mix(tone, bright, core) * core + rim * halo) * f, core * f * 0.5);
    } else if (is(KIND_CABLE)) {
        // Dark rubber with a soft highlight.
        float a = 1.0 - smoothstep(0.62, 1.0, abs(uv.y));
        vec3 col = v_color.rgb + vec3(0.30, 0.17, 0.14) * smoothstep(0.55, 0.0, abs(uv.y + 0.28)) * (0.55 + 0.8 * eruption_light(v_p));
        // The voice runs down the cable to the amplifier.
        col += vec3(0.52, 0.36, 1.0) * 0.85 * heat * (0.35 + 0.65 * smoothstep(0.7, 0.0, abs(uv.y)));
        c = vec4(col * a, a);
    } else if (is(KIND_BOLT)) {
        float v = abs(uv.y);
        float core = smoothstep(0.36, 0.16, v);
        float halo = pow(1.0 - v, 2.6);
        float f = v_color.a * (1.0 - age * age) * (0.8 + 0.2 * sin(u_time.x * 90.0));
        c = vec4((mix(v_color.rgb, vec3(1.0), 0.80 - 0.45 * heat) * core + v_color.rgb * halo * 0.60) * f, core * f * 0.6);
    } else if (is(KIND_WAVE)) {
        // Sound made visible: three thin fronts whose edge trembles like a waveform.
        float ang = atan(uv.y, uv.x);
        float fan = smoothstep(0.82, 0.38, abs(ang));
        float voice = sin(ang * 46.0 + seed * 40.0) * (0.35 + 0.65 * texture(u_noise, vec2(ang * 0.35 + seed, age * 0.4 + seed)).r);
        float d = r - 0.90 - 0.026 * heat * voice * fan;
        float w = max(fwidth(r) * 1.3, 0.010 + 0.010 * age + 0.010 * (1.0 - heat));
        float lines = smoothstep(w, 0.0, abs(d)) + 0.55 * smoothstep(w, 0.0, abs(d + 0.085)) + 0.28 * smoothstep(w, 0.0, abs(d + 0.160));
        float body = (0.10 + 0.14 * (1.0 - heat)) * smoothstep(0.42, 0.90, r) * step(d, 0.0);
        float f = v_color.a * fan * smoothstep(0.0, 0.06, age) * (1.0 - age) * (1.0 - age);
        c = vec4((mix(v_color.rgb, vec3(1.0), 0.45) * lines + v_color.rgb * body) * f, 0.0);
    } else if (is(KIND_FLASH)) {
        float g = pow(max(1.0 - r, 0.0), 2.2) * v_color.a * (1.0 - age) * (1.0 - age);
        c = vec4(v_color.rgb * g, 0.0);
    } else {
        // Comet: a glob of lava dragging one continuous flame. v_color.r is length over width.
        vec2 q = vec2((uv.x - 1.0) * v_color.r + 1.0, uv.y);
        float t = clamp(-q.x / max(2.0 * v_color.r - 1.0, 0.1), 0.0, 1.0);
        float lick = texture(u_noise, vec2(q.x * 0.050 + age * heat * 1.9, q.y * 0.16) + seed * vec2(5.3, 2.9)).r;
        float curl = texture(u_noise, vec2(q.x * 0.110 + age * heat * 2.7, q.y * 0.30) + seed * vec2(1.9, 7.7)).a;
        float wide = 0.74 * pow(1.0 - t, 0.80) + 0.02;
        float flame = 1.0 - abs(q.y + (lick - 0.5) * 0.5 * t) / wide + (lick - 0.55) * 1.5 * (0.3 + t) + (curl - 0.5) * 0.7 - 0.45 * t;
        float a = smoothstep(0.02, 0.34, flame) * step(q.x, 0.35) * smoothstep(1.0, 0.80, t);
        vec3 col = lava_ramp(0.52 + 0.46 * clamp(flame, 0.0, 1.1) * (1.0 - 0.45 * t) - 0.14 * t);
        c = vec4(col * a, a * 0.75);
        float d = length(q * vec2(0.86, 1.0)) * 1.75 + (curl - 0.5) * 0.35;
        float head = 1.0 - smoothstep(0.88, 1.02, d);
        c = mix(c, vec4(lava_ramp(1.02 - 0.26 * smoothstep(0.1, 1.0, d)), 1.0), head);
        c.rgb += vec3(1.0, 0.34, 0.07) * 0.30 * pow(max(1.0 - abs(q.y), 0.0), 2.0) * smoothstep(1.0, 0.2, uv.x * uv.x) * (1.0 - t) * (1.0 - c.a);
    }
    frag = c * u_light.w;
}
