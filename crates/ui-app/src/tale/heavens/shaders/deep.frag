// The sky itself, as an old engraver would have cut it: clouds of gas in lines, star chart, black star.
//   u[1] ground, u[2] and u[3] gas, u[4] gold of the chart
//   u[5] drift, scale, seed. u[6] pole of the chart, turn, strength. u[7] black star: place, size, strength
//   u[8] tilt of its disc, turn, heat, how far away light is bent. u[9..13] novae: place, radius, strength
//   u[13] direction of the milky way, width, strength, stars
uniform vec4 u[32];

void main() {
    vec2 p = unseen(v_p), s = p;
    float shadow = 0.0, ring = 0.0, near = 1e5;
    if (u[7].w > 0.0) {
        vec2 d = p - u[7].xy;
        float r = length(d), e = u[7].z * 1.9;
        near = r;
        s = u[7].xy + d * (1.0 - u[7].w * e * e / max(r * r, 1.0));
        shadow = sat((u[7].z * u[7].w - r) / (PX * 1.5) + 0.5);
        ring = exp(-pow((r - u[7].z * 1.10) / (u[7].z * 0.045 + PX), 2.0)) + 0.35 * exp(-max(r - u[7].z, 0.0) / (u[7].z * 0.35));
    }
    float blow = 0.0;
    for (int i = 0; i < 4; i++) {
        vec4 n = u[9 + i];
        if (n.w <= 0.0) continue;
        vec2 d = p - n.xy;
        float r = length(d), f = (r - n.z) / (22.0 + n.z * 0.10);
        float g = exp(-f * f) * n.w;
        blow += g * (0.6 + 0.9 * cloud(vec2(atan(d.y, d.x) * 44.0, r * 0.12)));
        s -= d / max(r, 1.0) * g * 26.0;
    }
    vec2 q = s * u[5].z + u[5].xy;
    float seed = u[5].w * 120.0;
    vec2 w = vec2(silk(q * 0.10 + seed), silk(q * 0.10 + seed + 50.0));
    vec2 g0 = q * 0.085 + w * 34.0 + seed;
    float gas = silk(g0) * 0.80 + silk(turn(g0, 0.7) * 2.3 + 31.0) * 0.20, fine = fbm(q * 0.42 + w * 40.0);
    float a = u[13].x;
    float across = dot(s - vec2(WIDE * 0.5, 500.0), vec2(-sin(a), cos(a))) + (w.x - 0.5) * 260.0;
    float milk = exp(-pow(across / max(u[13].y, 1.0), 2.0)) * u[13].z;
    float body = smoothstep(0.46, 0.84, gas + 0.20 * milk);
    vec3 tint = mix(u[2].rgb, u[3].rgb, smoothstep(0.40, 0.62, w.y));
    vec3 col = u[1].rgb * (0.75 + 0.6 * cloud(s * 0.4));
    float loud = 0.42 + 0.60 * LOUD;
    col += tint * (0.22 * body + 0.16 * milk) * loud;
    // Contours of the gas, wider where it is bright.
    float f = gas * 58.0;
    float hair = cloud(s * 1.1);
    float share = (0.10 + 0.48 * body) * smoothstep(0.30, 0.60, hair + 0.35 * body);
    float slope = fwidth(f);
    // Where the gas is flat there is nothing to draw lines along.
    share *= smoothstep(0.004, 0.022, slope);
    col = mix(col, tint * (0.75 + 0.7 * fine) * loud + 0.05, lines(f, share, slope) * (0.30 + 0.45 * body));
    // Lanes of dust.
    col *= 1.0 - 0.65 * smoothstep(0.50, 0.66, fbm(q * 0.30 + 77.0 + w * 18.0)) * sat(milk + body);
    col += starfield(s, 0.75 + 0.6 * milk) * u[13].w * (1.0 - 0.5 * body);
    vec2 tiny = stars(s, 11.0, 0.75 * milk, 0.8);
    col += tiny.x * starlight(tiny.y) * 0.5;
    if (u[6].w > 0.0) {
        // Chart: circles around the pole and lines that run to it.
        vec2 d = s - u[6].xy;
        float r = length(d), t = atan(d.y, d.x) + u[6].z;
        float cr = r / 170.0, ct = t / 6.28318 * 24.0;
        float l = max(sat(1.1 - abs(fract(cr + 0.5) - 0.5) / fwidth(cr)), sat(1.0 - abs(fract(ct + 0.5) - 0.5) / fwidth(ct)) * step(85.0, r));
        float tick = step(0.86, fract(cr + 0.5) + 0.0) * sat(1.0 - abs(fract(t / 6.28318 * 360.0) - 0.5) / fwidth(t / 6.28318 * 360.0));
        col += u[4].rgb * (l * 0.24 + tick * 0.12) * u[6].w * smoothstep(0.2, 0.5, hair);
    }
    vec3 hot = mix(u[3].rgb, vec3(1.0, 0.95, 0.85), sat(blow));
    col += hot * blow * 1.25;
    if (u[7].w > 0.0) {
        // Disc of glowing rings; one hears the music in them, from the inside out.
        vec2 d = turn(p - u[7].xy, u[8].y * 0.0 + 0.22);
        float size = u[7].z, r = length(d);
        for (int i = 1; i >= 0; i--) {
            // The second one is the far side of the disc, bent up around the star.
            vec2 e = i == 0 ? vec2(d.x, d.y / u[8].x) : d * vec2(1.0, 1.0);
            float m = i == 0 ? length(e) / size : 1.55 + (r / size - 1.14) * 4.6;
            if (m < 1.55 || m > (i == 0 ? 5.2 : 4.4)) continue;
            float ang = atan(e.y, e.x);
            float x = (m - 1.55) / 3.65;
            float ear = bandat(x);
            float rows = m * 7.0;
            float hair2 = cloud(vec2((ang + u[8].y / (m * sqrt(m)) * 6.0) * 40.0, floor(rows) * 17.0));
            float l = lines(rows, 0.20 + 0.52 * ear + 0.40 * (hair2 - 0.5), fwidth(rows));
            float dop = 1.0 + 0.65 * (i == 0 ? -e.x : -d.x) / max(length(e), 1.0);
            float fade = smoothstep(5.2, 3.0, m) * smoothstep(1.50, 1.80, m);
            vec3 c = mix(vec3(1.0, 0.96, 0.86), u[3].rgb * 1.2, smoothstep(0.0, 0.6, x)) * dop;
            bool front = i == 0 && d.y > 0.0;
            float show = front ? 1.0 : 1.0 - shadow;
            if (front) { col = mix(col, u[1].rgb * 0.4, 0.5 * fade * u[7].w); shadow *= 1.0 - 0.95 * l * fade; }
            col += c * (l * 0.66 + 0.03) * fade * u[8].z * u[7].w * show * (i == 0 ? 1.0 : 0.6);
        }
        col = mix(col, vec3(0.004, 0.004, 0.010), shadow);
        col += vec3(1.0, 0.93, 0.80) * ring * (1.0 - shadow) * u[7].w * (0.8 + 0.5 * PULSE);
    }
    print(col, 1.0);
}
