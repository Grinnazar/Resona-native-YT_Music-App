// Draws all small things. The numbers match `Shape` in scene/sprites.rs.

in vec2 v_q;
flat in vec2 v_half;
flat in vec2 v_dir;
flat in vec4 v_shape;
flat in vec4 v_color;

// Turns a normal from the sprite's own axes to the screen's.
vec2 to_screen(vec2 n) { return v_dir * n.x + vec2(-v_dir.y, v_dir.x) * n.y; }

// Light falls from the upper left.
float lit(vec3 n) { return dot(n, vec3(-0.44, 0.71, 0.55)); }

void glow(float k) { frag = vec4(shoulder(v_color.rgb * k), 0.0) * border_fade() + vec4(0.0, 0.0, 0.0, v_color.a * sat(k) * border_fade()); }

void paint(vec3 rgb, float cov) {
    float k = border_fade() * cov;
    frag = vec4(rgb * k, v_color.a * k);
}

void main() {
    int shape = int(v_shape.x + 0.5);
    float p0 = v_shape.y, p1 = v_shape.z;
    vec2 h = v_half, q = v_q, r = q / h;
    vec3 rgb = v_color.rgb;
    float t = sat(r.x * 0.5 + 0.5); // 0 at the near end of the axis, 1 at the far end

    if (shape == 0) {
        float d = dot(r, r);
        glow(exp(-d * 3.4) * sat(1.4 - 1.4 * d));
    } else if (shape == 1) {
        float d = length(r);
        vec3 n = vec3(to_screen(r), sqrt(sat(1.0 - d * d)));
        float shade = mix(1.0, 0.42 + 0.72 * sat(lit(n)), p0);
        vec3 c = rgb * shade + p0 * 0.5 * pow(sat(lit(n)), 18.0);
        paint(c, cover((d - 1.0) * min(h.x, h.y)));
    } else if (shape == 2) {
        float w = h.y * mix(1.0, p0, t);
        float d = length(vec2(q.x - clamp(q.x, -h.x, h.x), q.y));
        float across = clamp(q.y / max(w, 0.1), -1.0, 1.0);
        vec3 n = vec3(to_screen(vec2(0.0, across)), sqrt(1.0 - across * across));
        paint(rgb * (0.45 + 0.75 * sat(lit(n))), cover(d - w) * sat(w / PX * 1.6));
    } else if (shape == 3) {
        float lance = 2.75 * pow(t + 1e-4, 0.6) * pow(1.0 - t + 1e-4, 0.9);
        float heart = 1.755 * pow(t + 1e-4, 0.25) * pow(1.0 - t + 1e-4, 0.75);
        float w = h.y * mix(lance, heart, p0);
        float y = q.y / h.y;
        float inside = cover((abs(q.y) - w) * 0.8);
        float rib = exp(-pow(q.y / (0.10 * h.y + 0.25), 2.0)) * (1.0 - t * 0.7);
        float veins = smoothstep(0.35, 0.5, abs(fract(t * 5.0 - abs(y) * 1.1) - 0.5)) * (1.0 - abs(y)) * sat(h.y / 2.2 - 0.4);
        float side = 1.0 + 0.30 * p1 * sign(y) * smoothstep(0.0, 0.25, abs(y));
        float rim = smoothstep(0.55, 1.0, abs(q.y) / max(w, 0.1));
        vec3 c = rgb * side * (0.72 + 0.42 * t);
        c = mix(c, rgb * 1.55 + 0.08, 0.38 * rib + 0.16 * veins);
        paint(c * (1.0 - 0.18 * rim * (1.0 - p1 * sign(y))), inside);
    } else if (shape == 4) {
        float w = h.y * 1.52 * pow(t + 1e-4, 0.75) * pow(1.0 - t + 1e-4, 0.35);
        w *= 1.0 - p0 * 0.5 * smoothstep(0.86, 1.0, t) * (1.0 - smoothstep(0.0, 0.35, abs(q.y / h.y)));
        float y = abs(q.y) / max(w, 0.1);
        vec3 c = mix(rgb * 0.55, rgb, smoothstep(0.0, 0.6, t));
        c += 0.22 * smoothstep(0.5, 1.0, y) + 0.10 * sin(q.y / h.y * 9.0) * (1.0 - t);
        paint(c, cover((abs(q.y) - w) * 0.8));
    } else if (shape == 5) {
        float w = h.y * mix(0.25, 1.0, t * t);
        float tail = exp(-pow(q.y / w, 2.0) * 2.2) * pow(t, 1.6) * step(q.x, h.x);
        vec2 head = vec2(q.x - h.x, q.y) / (h.y * 1.35);
        float spot = exp(-dot(head, head) * 2.4);
        float k = tail + spot;
        frag = vec4(shoulder(rgb * k + 0.55 * k * k), v_color.a * sat(k)) * border_fade();
    } else if (shape == 6) {
        float d = length(r);
        float width = p0 * min(h.x, h.y);
        float line = cover(abs((d - 1.0) * min(h.x, h.y) + width) - width * 0.5 - PX * 0.25);
        paint(rgb, line);
    } else if (shape == 7) {
        float d = length(r);
        vec3 n = vec3(to_screen(r), sqrt(sat(1.0 - d * d)));
        float edge = pow(sat(d), 3.0);
        // Light enters at the top left and gathers at the opposite side.
        float through = pow(sat(dot(n, vec3(0.42, -0.72, 0.35))), 2.0);
        vec3 c = rgb * (0.35 + 0.5 * edge + p0 * 1.1 * through) + 0.95 * pow(sat(lit(n)), 26.0);
        paint(c, cover((d - 1.0) * min(h.x, h.y)));
    } else if (shape == 8) {
        float d = box(q, h, p0 * min(h.x, h.y));
        vec2 up = vec2(v_dir.y, v_dir.x); // screen height expressed in the sprite's axes
        float y = dot(q / h, vec2(v_dir.y, v_dir.x)) / (abs(up.x) + abs(up.y));
        float bevel = smoothstep(-1.6, 0.0, d);
        float shine = exp(-pow((y - 0.42) * 5.0, 2.0)) * 0.55 + exp(-pow((y + 0.55) * 6.0, 2.0)) * 0.22;
        vec3 c = rgb * (0.78 + 0.34 * y) + p1 * shine;
        c = mix(c, c * 0.55 + 0.5 * p1 * step(0.0, y), bevel * 0.55);
        paint(c, cover(d));
    } else if (shape == 9) {
        // Three to four cuts in random directions leave a sliver of glass.
        float d = -1e3, facet = 0.0;
        for (int i = 0; i < 4; i++) {
            float a = (float(i) + hash11(p0 * 17.0 + float(i))) * TAU * 0.25;
            float e = dot(r, vec2(cos(a), sin(a))) - mix(0.42, 0.86, hash11(p0 * 31.0 + float(i) * 3.0));
            if (e > d) { d = e; facet = float(i); }
        }
        float size = min(h.x, h.y);
        float edge = smoothstep(-2.4 / size, 0.0, d);
        vec3 prism = hue(p1 + 0.22 * facet + 0.35 * r.x + 0.2 * r.y);
        float sheen = 0.10 + 0.24 * smoothstep(-0.5, 0.7, dot(to_screen(r), vec2(-0.6, 0.8)));
        vec3 c = rgb * sheen + prism * edge * 0.95 + edge * edge * 0.45;
        float cov = cover(d * size);
        frag = vec4(shoulder(c) * cov, v_color.a * cov * (0.25 + 0.6 * edge)) * border_fade();
    } else if (shape == 10) {
        vec2 e = abs(q) / h.y;
        float reach = 1.0 + p0;
        float core = exp(-dot(e, e) * 5.0);
        float rays = exp(-e.x * e.x * 60.0) * sat(1.0 - e.y / reach) + exp(-e.y * e.y * 60.0) * sat(1.0 - e.x / reach);
        frag = vec4(shoulder(rgb * (core + 0.75 * rays * rays) + core * core * 0.7), 0.0) * border_fade();
    } else if (shape == 11) {
        float n = fbm(r * 1.5 + p0 * 41.0);
        float d = length(r) + (n - 0.5) * 1.1 + p1 * 0.75;
        float k = smoothstep(1.0, 0.25, d);
        vec3 c = rgb * (0.70 + 0.6 * n + 0.25 * to_screen(r).y);
        frag = vec4(c * k, v_color.a * k) * border_fade();
    } else if (shape == 12) {
        float d = length(r);
        vec2 s = to_screen(r);
        float a = atan(s.y, s.x);
        float rim = smoothstep(0.62, 0.99, d);
        vec3 film = hue(p0 + d * 0.9 + 0.12 * sin(a * 2.0 + TIME * 0.8) + 0.10 * s.y);
        float window = smoothstep(0.16, 0.0, abs(d - 0.74)) * smoothstep(0.55, 0.1, abs(a - 2.3));
        float echo = smoothstep(0.10, 0.0, abs(d - 0.80)) * smoothstep(0.45, 0.1, abs(a + 0.8));
        vec3 c = mix(rgb, film, 0.65) * (0.10 + 0.95 * rim) + window * 0.95 + echo * 0.45;
        float cov = cover((d - 1.0) * h.x);
        frag = vec4(shoulder(c) * cov, v_color.a * cov * (0.06 + 0.45 * rim)) * border_fade();
    } else if (shape == 13) {
        float y = q.x / h.x * 0.5 + 0.5; // base to tip
        float sway = (noise(vec2(y * 2.2 - TIME * 3.4, p0 * 19.0)) - 0.5) * 1.5 + (noise(vec2(y * 5.0 - TIME * 7.0, p0 * 7.0)) - 0.5) * 0.7;
        float x = q.y / h.y - sway * y * y * 1.2;
        float w = 1.75 * pow(sat(y + 0.06), 0.55) * pow(sat(1.04 - y), 0.95);
        float inside = sat(1.0 - abs(x) / max(w, 0.02)) * step(-0.05, y);
        float heat = inside * (1.25 - 0.75 * y);
        vec3 c = mix(rgb * vec3(1.0, 0.42, 0.16), rgb * vec3(1.0, 0.80, 0.36), smoothstep(0.15, 0.6, heat));
        c = mix(c, vec3(1.0, 0.97, 0.86), smoothstep(0.62, 1.05, heat));
        float k = smoothstep(0.0, 0.32, inside);
        frag = vec4(shoulder(c * k * 1.15), v_color.a * k) * border_fade();
    } else if (shape == 14) {
        float d = length(vec2(q.x - clamp(q.x, -h.x, h.x), q.y));
        float core = smoothstep(h.y * p0 + PX, h.y * p0 * 0.3, d);
        float halo = exp(-d / h.y * 4.2) * sat(1.0 - d / h.y);
        vec3 white = vec3(max(rgb.r, max(rgb.g, rgb.b)));
        frag = vec4(shoulder(rgb * halo * 0.62 + mix(rgb, white, 0.70) * core), v_color.a * core) * border_fade();
    } else if (shape == 16) {
        vec2 reach = max(abs(q) - vec2(h.x, h.y * 0.55), 0.0);
        float core = smoothstep(PX, -PX, max(abs(q.x) - h.x, abs(q.y) - h.y * 0.62));
        float halo = exp(-dot(reach, reach) / (h.y * h.y) * 2.2);
        float k = mix(p0, p1, t);
        frag = vec4(shoulder((rgb * (halo * 0.42 + core * 0.55) + core * core * 0.16) * k), v_color.a * core * sat(k)) * border_fade();
    } else {
        // The playhead: an upright pill, brushed and slightly domed.
        float d = box(q, h, min(h.x, h.y));
        float x = q.x / h.x, y = q.y / h.y;
        vec3 c = rgb * (0.80 + 0.13 * y + 0.16 * (1.0 - x * x));
        c += 0.42 * exp(-pow((x + 0.42) * 3.6, 2.0)) * smoothstep(-0.95, 0.4, y) * smoothstep(1.0, 0.7, y);
        c *= 1.0 - 0.30 * smoothstep(0.35, 1.0, x);
        c = mix(c, vec3(1.0, 0.45, 0.12) + 0.5 * p1, sat(p1) * smoothstep(0.5, -1.0, x));
        float edge = smoothstep(-1.3, -0.2, d);
        c = mix(c, c * 0.62, edge * 0.7);
        float shadow = exp(-max(box(q - vec2(0.6, -1.0), h, min(h.x, h.y)), 0.0) * 0.8) * 0.5;
        float cov = cover(d);
        frag = vec4(c * cov, max(cov, shadow)) * p0 * FADE;
    }
}
