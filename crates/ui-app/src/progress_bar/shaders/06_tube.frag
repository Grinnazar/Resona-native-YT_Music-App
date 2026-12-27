// Glass tube with a hot coil and the smoke above it.
// Row 0: temperature, winding angle, sag, light of the coil spread over the neighbourhood.
// Field: amount of smoke, warmth, wind.

vec2 wire(float x, out float angle) {
    vec4 r = row(0, x / BAR_W);
    angle = r.y;
    return vec2(x, r.z + 4.1 * sin(angle));
}

void main() {
    vec2 p = v_p;
    float radius = KNOB_A.x;
    vec3 solid = vec3(0.0), light = vec3(0.0);
    float a = 0.0;
    vec4 here = row(0, p.x / BAR_W);
    vec3 amber = vec3(1.0, 0.52, 0.16);

    // Smoke: shaded by its own thickness, lit from below by the coil and from above by the stage.
    vec4 s = field(p);
    if (p.y > radius - 1.0 && s.r > 0.002) {
        vec2 e = vec2(2.2, 0.0);
        vec2 grad = vec2(field(p + e.xy).r - field(p - e.xy).r, field(p + e.yx).r - field(p - e.yx).r);
        // Fine wisps drawn out along the wind.
        vec2 dir = normalize(s.zw + vec2(0.01, 0.4));
        vec2 q = vec2(dot(p, vec2(dir.y, -dir.x)), dot(p, dir) * 0.32 - TIME * 3.0);
        float wisp = fbm(q * 0.26 + s.r * 1.3 + vec2(0.0, 3.0));
        float amount = s.r * (0.62 + 0.80 * wisp);
        float dense = 1.0 - exp(-amount * 1.9);
        float under = here.w * exp(-(p.y - radius) * 0.052) * 1.25;
        float relief = 0.5 - clamp(dot(grad, vec2(0.45, -0.9)) * 2.4, -0.5, 0.5);
        vec3 stage_light = mix(vec3(0.20, 0.18, 0.30), vec3(0.74, 0.69, 0.88), relief) * (0.42 + 0.55 * smoothstep(8.0, 40.0, p.y));
        vec3 c = stage_light + vec3(1.0, 0.62, 0.30) * under * (0.22 + 0.72 * (1.0 - relief));
        solid = c;
        a = dense * 0.78;
        light += amber * under * dense * 0.10;
    }

    // Glass tube.
    float d = box(p - vec2(BAR_W * 0.5, 0.0), vec2(BAR_W * 0.5 + 5.0, radius), radius);
    float inside = cover(d);
    if (inside > 0.0) {
        float v = p.y / radius;
        vec3 dark = vec3(0.050, 0.036, 0.040) + amber * here.w * here.w * 0.11 * (1.0 - v * v);
        solid = mix(solid, dark, inside * 0.72 / max(inside * 0.72 + a * (1.0 - inside * 0.72), 1e-3));
        a = inside * 0.72 + a * (1.0 - inside * 0.72);

        // Coil: the nearest piece of wire is searched to both sides, since its windings are steep.
        float best = 1e3, ang = 0.0, hit_x = p.x;
        float t0;
        vec2 last = wire(p.x - 1.6, t0);
        for (int i = 1; i <= 10; i++) {
            float x = p.x - 1.6 + float(i) * 0.32, t1;
            vec2 next = wire(x, t1);
            float k = segment(p, last, next);
            if (k < best) { best = k; ang = t1; hit_x = x; }
            last = next;
        }
        float near = 0.5 + 0.5 * cos(ang); // 1 in front, 0 behind
        float on = step(0.0, hit_x) * step(hit_x, BAR_W);
        float temp = row(0, hit_x / BAR_W).x;
        float thick = mix(0.50, 0.95, near);
        float metal = cover(best - thick) * on;
        float hot = smoothstep(0.05, 0.35, temp);
        vec3 cold = vec3(0.30, 0.21, 0.17) * (0.35 + 0.75 * near) + 0.10 * near * smoothstep(0.6, 0.0, best);
        vec3 glow = blackbody(0.16 + 0.98 * temp) * (0.55 + 0.75 * near);
        solid = mix(solid, mix(cold, glow, hot), metal);
        a = max(a, metal);
        light += on * hot * (amber * temp * (exp(-best * 0.95) * 0.52 + exp(-best * 0.26) * 0.20) + vec3(1.0, 0.86, 0.62) * metal * near * temp * temp * 0.42);

        // Reflections on the glass: a long window on top, the coil's warm echo below.
        float window = exp(-pow((v - 0.66) * 7.5, 2.0)) * (0.55 + 0.45 * noise(vec2(p.x * 0.02, 1.0)));
        float second = exp(-pow((v - 0.40) * 13.0, 2.0)) * 0.25;
        light += inside * (window + second) * vec3(0.50, 0.50, 0.58) * 0.52;
        light += inside * exp(-pow((v + 0.80) * 9.0, 2.0)) * (vec3(0.10, 0.09, 0.10) + amber * here.w * 0.42);
    }
    float rim = cover(abs(d + 0.4) - 0.45);
    light += rim * (vec3(0.22, 0.21, 0.25) + amber * here.w * 0.22) * (0.5 + 0.5 * smoothstep(-radius, radius, p.y));
    // Warm haze around the tube.
    light += amber * here.w * exp(-max(d, 0.0) * 0.17) * (1.0 - inside) * 0.24;
    finish(solid, a, light);
}
