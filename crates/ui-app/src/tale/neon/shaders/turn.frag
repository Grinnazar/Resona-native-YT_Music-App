// One scene becomes the next. u_mirror: the old picture, u_other: the new one.
uniform sampler2D u_mirror, u_other, u_noise;
in vec2 v_uv;
out vec4 o_color;

vec3 old(vec2 p) { return texture(u_mirror, p).rgb; }
vec3 new_(vec2 p) { return texture(u_other, p).rgb; }

float edge(sampler2D t, vec2 p) {
    vec2 e = 1.5 / SIZE;
    #define L(x, y) pow(luma(min(textureLod(t, p + vec2(x, y) * e, 0.0).rgb, vec3(3.0))), 0.4)
    float gx = L(1.0, 0.0) - L(-1.0, 0.0) + 0.5 * (L(1.0, 1.0) - L(-1.0, 1.0) + L(1.0, -1.0) - L(-1.0, -1.0));
    float gy = L(0.0, 1.0) - L(0.0, -1.0) + 0.5 * (L(1.0, 1.0) - L(1.0, -1.0) + L(-1.0, 1.0) - L(-1.0, -1.0));
    return smoothstep(0.12, 0.55, length(vec2(gx, gy)));
}

void main() {
    float k = g[101].x, kind = g[101].y;
    vec2 uv = v_uv, mid = g[101].zw, wide = vec2(ASPECT, 1.0);
    vec3 c;
    if (kind < 0.5) {
        // The old lights go out, bright ones last; the new ones flicker on.
        vec3 a = old(uv), b = new_(uv);
        float cell = hash(floor(uv * vec2(18.0 * ASPECT, 18.0)));
        float off = smoothstep(0.0, 0.55, k + 0.10 * cell - 0.05), on = smoothstep(0.42 + 0.35 * cell, 0.55 + 0.38 * cell, k);
        float flick = on * (1.0 - on) * 4.0;
        a *= mix(1.0, smoothstep(0.0, 1.5, luma(a)) * 1.2, off) * (1.0 - smoothstep(0.45, 0.75, k + cell * 0.15));
        b *= mix(on, step(0.5, fract(k * 37.0 + cell * 9.0)), flick * 0.6);
        c = a + b;
    } else if (kind < 1.5) {
        // Columns melt, rows tear, and in every tear the other scene shows through.
        float beat = floor(k * 9.0), jolt = hash(beat + 3.0);
        float row = floor(uv.y * mix(9.0, 46.0, hash(beat))), tear = step(hash(row + beat * 13.0), 0.55 * sin(k * 3.1416)) * (hash(row * 3.7 + beat) - 0.5) * 0.35;
        vec2 p = uv + vec2(tear, 0.0);
        vec2 box = floor(p * vec2(11.0 * ASPECT, 14.0) * (0.6 + jolt));
        float swap = step(hash(box + beat), smoothstep(0.05, 0.95, k));
        float drip = sin(k * 3.1416);
        // Each column is pulled down by its brightest point.
        vec3 a = old(p), b = new_(p);
        float x = floor(p.x * SIZE.x / 3.0) * 3.0 / SIZE.x, long_ = 0.30 * drip * (0.3 + 0.7 * hash(floor(p.x * 60.0)));
        float start = hash(gl_FragCoord.xy + fract(TIME) * 61.0);
        for (int i = 0; i < 12; i++) {
            float s = (float(i) + start) / 12.0;
            vec2 q = vec2(x, p.y + s * long_);
            vec3 e = swap > 0.5 ? new_(q) : old(q);
            if (swap > 0.5) b = max(b, e * (1.0 - s * 0.6) * step(0.45, luma(e))); else a = max(a, e * (1.0 - s * 0.6) * step(0.45, luma(e)));
        }
        c = swap > 0.5 ? b : a;
        float part = 0.010 * drip;
        c.r = max(c.r, (swap > 0.5 ? new_(p + vec2(part, 0.0)) : old(p + vec2(part, 0.0))).r);
        c.b = max(c.b, (swap > 0.5 ? new_(p - vec2(part, 0.0)) : old(p - vec2(part, 0.0))).b);
        c += step(0.985, hash(row + beat * 7.0)) * vec3(0.2, 0.9, 1.0) * drip;
    } else if (kind < 2.5) {
        // Rings of a record: each spins at its own speed until the new picture fits.
        vec2 d = (uv - mid) * wide;
        float r = length(d), ring = floor(r * 15.0), rnd = hash(ring + 5.0);
        float t = clamp(k * 1.5 - r * 0.35, 0.0, 1.0), e = t * t * (3.0 - 2.0 * t);
        float way = mod(ring, 2.0) < 0.5 ? 1.0 : -1.0, a0 = way * (0.8 + 1.6 * rnd);
        vec2 pa = mid + spin(a0 * e * 2.4) * d / wide, pb = mid + spin(-a0 * (1.0 - e) * 2.4) * d / wide;
        float over = smoothstep(0.42, 0.58, e);
        c = mix(old(clamp(pa, 0.0, 1.0)), new_(clamp(pb, 0.0, 1.0)), over);
        float busy = 4.0 * e * (1.0 - e), f = abs(fract(r * 15.0) - 0.5) * 2.0;
        float groove = 0.75 + 0.25 * sin(r * SIZE.y * 0.35);
        float shine = pow(abs(cos(atan(d.y, d.x) + 0.6)), 24.0);
        c = c * mix(1.0, groove * smoothstep(1.0, 0.9, f) * 0.8, busy) + (vec3(1.0, 0.25, 0.7) * shine * 0.25 + vec3(0.2, 0.8, 1.0) * smoothstep(0.93, 1.0, f) * 0.35) * busy * groove;
    } else if (kind < 3.5) {
        // Only lines stay, like neon tubes; they glow, tremble and fill with the new scene.
        float a = edge(u_mirror, uv + (texture(u_noise, uv * 0.8 + k).rg - 0.5) * 0.03 * k), b = edge(u_other, uv + (texture(u_noise, uv * 0.8 - k).rg - 0.5) * 0.05 * (1.0 - k));
        float fall = smoothstep(0.05, 0.45, k), rise = smoothstep(0.55, 0.95, k), x = smoothstep(0.35, 0.65, k + (uv.x - 0.5) * 0.25);
        vec3 pink = vec3(1.0, 0.18, 0.62), cyan = vec3(0.12, 0.8, 1.0);
        vec3 line = mix(a * mix(pink, cyan, uv.y), b * mix(cyan, pink, uv.y), x);
        c = old(uv) * (1.0 - fall) + new_(uv) * rise + line * (1.6 + 1.2 * PULSE) * smoothstep(0.0, 0.3, k) * smoothstep(1.0, 0.75, k);
    } else if (kind < 4.5) {
        // A laser writes the new scene, line after line.
        float at = k * 1.24 - 0.12, y = 1.0 - uv.y + 0.03 * (texture(u_noise, vec2(uv.x * 0.7, k)).r - 0.5), d = y - at;
        vec3 a = old(uv + vec2(0.012 * exp(-abs(d) * 40.0) * sin(uv.y * 900.0), 0.0)), b = new_(uv);
        float fresh = smoothstep(0.24, 0.0, -d) * step(d, 0.0);
        vec3 ink = vec3(0.1, 0.9, 1.0);
        vec3 raw = ink * (edge(u_other, uv) * 1.6 + luma(b) * 0.5) * (0.55 + 0.45 * sin(uv.y * SIZE.y * 1.2));
        c = d > 0.0 ? a * (1.0 - 0.6 * smoothstep(0.1, 0.0, d)) : mix(b, raw, fresh);
        c += (vec3(0.7, 1.0, 1.0) * exp(-abs(d) * 420.0) * 5.0 + ink * exp(-abs(d) * 26.0) * 0.7) * (0.8 + 0.3 * PULSE);
    } else if (kind < 5.5) {
        // Into a puddle: the surface comes closer, breaks, and below it is the other world.
        vec2 d = (uv - mid) * wide;
        float r = length(d), t = k * k * (3.0 - 2.0 * k), front = t * 1.5 * length(max(mid, 1.0 - mid) * wide) + 0.001;
        float w = (r - front) / (0.05 + 0.10 * t), ripple = sin(clamp(w * 4.0, -12.0, 12.0)) * exp(-w * w * 0.35);
        vec2 way = d / max(r, 1e-3) / wide;
        vec2 pa = mid + (uv - mid) / (1.0 + t * 0.9) + way * ripple * 0.06;
        vec2 pb = mid + (uv - mid) * (0.55 + 0.45 * smoothstep(0.0, 1.0, t)) + way * ripple * 0.07 + (texture(u_noise, uv * 0.5 + k * 0.3).rg - 0.5) * 0.12 * (1.0 - t);
        float in_ = smoothstep(0.02, -0.02, r - front);
        // Until the end the new scene is upside down in the water.
        pb.y = mix(1.0 - pb.y, pb.y, smoothstep(0.30, 0.62, t));
        c = mix(old(clamp(pa, 0.0, 1.0)), new_(clamp(pb, 0.0, 1.0)) * mix(vec3(0.6, 0.8, 1.0), vec3(1.0), t), in_);
        c += (vec3(0.35, 0.7, 1.0) * max(ripple, 0.0) * 0.8 + vec3(1.0) * exp(-abs(w) * 3.0) * 0.25) * (1.0 - smoothstep(0.75, 1.0, k));
    } else {
        // The camera itself flies through a door in the old scene.
        c = mix(old(uv), new_(uv), smoothstep(0.90, 1.0, k));
    }
    o_color = vec4(c, 1.0);
}
