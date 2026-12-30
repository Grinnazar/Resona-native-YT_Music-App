// A place built in Blender. Its light was baked for each group of lamps, so every group can follow the music.
in vec3 v_at;
in vec3 v_n;
in vec4 v_uv;
in vec4 v_tint;
in vec4 v_la;
in vec4 v_lb;
flat in ivec4 v_id;
out vec4 o_color;

const float WIDE[12] = float[12](2.6, 3.2, 2.4, 1.7, 1.5, 1.6, 2.2, 1.7, 1.9, 2.8, 2.0, 0.7);

// Rings of rain drops: slope of the water.
vec2 drops(vec2 p, float t) {
    vec2 sum = vec2(0.0);
    for (int k = 0; k < 2; k++) {
        vec2 q = p * (k == 0 ? 2.1 : 3.3) + float(k) * 7.3, cell = floor(q);
        vec2 rnd = hash2(cell + float(k) * 31.0);
        float age = fract(t * (0.8 + 0.5 * rnd.x) + rnd.y);
        vec2 mid = 0.3 + 0.4 * hash2(cell + floor(t * (0.8 + 0.5 * rnd.x) + rnd.y) * 1.7);
        vec2 d = q - cell - mid;
        float r = length(d), w = (r - age * 0.55) * 26.0;
        sum += d / max(r, 0.02) * sin(clamp(w, -6.28, 6.28)) * exp(-w * w * 0.12) * (1.0 - age) * step(rnd.x, RAIN);
    }
    return sum;
}

// A wall of windows, and behind each a small room one can look into. Whole columns of them are an
// equaliser. KNOB(3): its power, how many people are at home, and how far along y there is current.
vec3 rooms(vec3 at, vec3 n, vec3 v, float seed, inout vec3 base, inout float rough) {
    bool side = abs(n.x) > abs(n.y);
    vec3 right = side ? vec3(0.0, sign(n.x), 0.0) : vec3(-sign(n.y), 0.0, 0.0);
    vec2 cell = vec2(1.6 + 2.4 * hash(seed + 3.0), 3.2), q = vec2(dot(at, right), at.z) / cell + vec2(seed * 0.37, 0.0), id = floor(q), f = q - id, aa = fwidth(q) + 1e-4;
    float shape = hash(seed + 7.0);
    vec2 edge = shape < 0.3 ? vec2(0.10, 0.18) : shape < 0.6 ? vec2(0.025, 0.30) : shape < 0.8 ? vec2(0.24, 0.12) : vec2(0.05, 0.08);
    vec2 in_ = smoothstep(edge - aa, edge + aa, f) * smoothstep(edge - aa, edge + aa, 1.0 - f);
    // Far away only the average of a window is left.
    float pane = mix(in_.x * in_.y, (1.0 - 2.0 * edge.x) * (1.0 - 2.0 * edge.y), smoothstep(0.4, 0.9, max(aa.x, aa.y)));
    float rnd = hash(id + seed * 17.0), column = hash(floor(id.x * 0.5) * 3.1 + seed * 1.7), tall = (id.y * 3.2 + 12.0) / 92.0;
    float on = step(tall, band(column * 0.92) * KNOB(3).x) * step(rnd, 0.92) * step(0.30, hash(seed + 11.0)), home = step(fract(rnd * 7.7), KNOB(3).y);
    // Where the look through the window ends: on the back wall, a side wall, the floor or the ceiling.
    vec3 d = vec3(dot(-v, right) / cell.x, -v.z / cell.y, max(dot(v, n), 0.03) / (cell.x * 1.2)), p = vec3(f, 0.0);
    d.xy += vec2(lessThan(abs(d.xy), vec2(1e-3))) * 2e-3;
    vec3 t = vec3((step(0.0, d.xy) - p.xy) / d.xy, 1.0 / d.z);
    float m = min(t.x, min(t.y, t.z));
    vec3 hit = p + d * m, to = hit - vec3(0.5, 0.94, 0.5);
    float lamp = 1.0 / (0.55 + 4.5 * dot(to, to)), wall = 0.75;
    if (t.z <= m) wall = 0.95 * (hit.y < 0.22 + 0.5 * hash(vec2(floor(hit.x * 4.0 + rnd * 9.0), rnd * 91.0)) ? 0.30 : 1.0);
    else if (t.y <= m) wall = d.y > 0.0 ? 1.4 : 0.4;
    // Some have let down the blinds.
    float blind = hash(rnd * 57.0) < 0.30 ? smoothstep(0.30, 0.34, hash(rnd * 31.0) * 1.1 - f.y + 0.2) : 1.0;
    float kind = hash(rnd * 91.0);
    vec3 warm = kind < 0.55 ? vec3(1.0, 0.60, 0.30) : kind < 0.8 ? vec3(0.62, 0.80, 1.0) : kind < 0.9 ? vec3(1.0, 0.25, 0.62) : vec3(0.35, 1.0, 0.75);
    int own = int(mod(seed, 3.0));
    vec3 loud = own == 0 ? vec3(1.0, 0.10, 0.50) * LAMP(0).w : own == 1 ? vec3(0.05, 0.62, 1.0) * LAMP(1).w : vec3(0.42, 0.16, 1.0) * LAMP(5).w, seen = mix(vec3(1.0), vec3(lamp * wall * 1.6), 0.75);
    vec3 c = warm * home * seen * mix(0.35, 1.0, blind) * (0.10 + 0.34 * hash(rnd * 47.0)) + loud * on * (0.22 + 0.85 * seen);
    // Without current only the glass is left.
    c *= step(at.y + 16.0 * hash(seed + 1.0), KNOB(3).z);
    base *= 1.0 - 0.85 * pane;
    rough = mix(rough, 0.10, pane);
    return c * pane;
}

void main() {
    if (FLIP && v_at.z < FLOOR + 0.004) discard;
    int layer = v_id.x, group = v_id.y, kind = v_id.w;
    vec3 to = EYE - v_at;
    float far = length(to);
    vec3 v = to / far, flat_n = normalize(v_n);
    if (dot(flat_n, v) < 0.0 && layer != 1) flat_n = -flat_n;
    vec3 n = flat_n, base = lin(v_tint.rgb);
    float rough = 0.55, high = 0.5, power = 0.0;
    if (group == 255) rough = v_tint.a * 2.0; else power = v_tint.a * v_tint.a * 64.0;
    float own = rough;

    vec4 print = vec4(1.0);
    if ((kind & 1) != 0) {
        print = texture(u_print, v_uv.zw);
        if ((kind & 2) != 0) {
            // Road paint, worn by many wheels.
            float worn = texture(u_noise, v_at.xy * 0.37).r;
            if (luma(print.rgb) < 0.35 + 0.3 * worn) discard;
            print.rgb *= 0.55 + 0.35 * worn;
        }
        base *= print.rgb;
    }
    if (layer < 12) {
        vec3 a = abs(v_n);
        vec2 p;
        vec3 tx, ty;
        if (a.z > a.x && a.z > a.y) { p = v_at.xy; tx = vec3(1.0, 0.0, 0.0); ty = vec3(0.0, 1.0, 0.0); }
        else if (a.x > a.y) { p = v_at.yz; tx = vec3(0.0, 1.0, 0.0); ty = vec3(0.0, 0.0, 1.0); }
        else { p = v_at.xz; tx = vec3(1.0, 0.0, 0.0); ty = vec3(0.0, 0.0, 1.0); }
        vec4 t = texture(u_tiles, vec3(p / WIDE[layer], float(layer)));
        // The same again, much larger, against repetition.
        float wide = texture(u_noise, p * 0.043).g;
        base *= (0.35 + 1.3 * t.r) * (0.75 + 0.5 * wide);
        high = t.r;
        rough = clamp((0.25 + 0.75 * t.g) * own, 0.06, 1.0);
        vec2 slope = (t.ba * 2.0 - 1.0) * 1.1 * smoothstep(40.0, 6.0, far);
        n = normalize(n + tx * slope.x + ty * slope.y);
    } else {
        rough = clamp(0.45 * own, 0.05, 1.0);
    }

    vec3 inside = vec3(0.0);
    if ((kind & 128) != 0 && abs(flat_n.z) < 0.5) inside = rooms(v_at, flat_n, v, float(v_id.z), base, rough);

    vec4 la = v_la, lb = v_lb;
    float sunny = 0.0;
    if (v_uv.x < 0.99999) {
        la = texture(u_light, vec3(v_uv.xy, 0.0));
        lb = texture(u_light, vec3(v_uv.xy, 1.0));
        if (SUN.r > 0.0) {
            // The sun was baked at three heights; between them one shadow fades into the next.
            vec3 s = texture(u_light, vec3(v_uv.xy, 2.0)).rgb;
            sunny = dot(s * s * s, max(vec3(0.0), 1.0 - abs(SUN.w - vec3(0.0, 1.0, 2.0))));
        }
    } else if (SUN.r > 0.0) {
        // Small things only know when it gets to them.
        sunny = 0.75 * smoothstep(v_uv.y, v_uv.y + 0.25, SUN.w * 0.5);
    }
    la = la * la * la;
    lb = lb * lb * lb;
    if (KNOB(3).w > 0.0) {
        // Bright water throws a moving net of light at everything around it.
        // Over 1 the place is a whole town, and the light falls from above.
        bool town = KNOB(3).w > 1.0;
        vec2 q = (v_at.xy * 0.085 + v_at.z * vec2(0.061, 0.093)) * (town ? 0.10 : 1.0);
        float a = soft(u_noise, q + TIME * vec2(0.011, 0.006), 2).r, b = soft(u_noise, q * 1.17 + 0.37 - TIME * vec2(0.008, 0.013), 2).r;
        float net = pow(clamp(1.0 - 6.0 * abs(a - b), 0.0, 1.0), 5.0);
        if (town) lb.w *= 0.30 + 4.5 * net;
        else la.x *= mix(1.0, 0.40 + 3.2 * net, KNOB(3).w * smoothstep(-0.10, 0.5, v_at.z));
    }

    if ((kind & 8) != 0) {
        // Glass of a window: what is lit shines in it.
        float f = 0.05 + 0.95 * pow(1.0 - abs(dot(n, v)), 5.0), lean;
        vec3 gloss = signs(v_at, n, n, v, 0.16, max(la, vec4(0.02)), max(lb, vec4(0.02)), lean) * 0.5;
        moving(v_at, n, v, 0.12, gloss);
        float streak = texture(u_noise, v_at.xz * vec2(1.3, 0.09) + vec2(0.0, TIME * 0.012)).r;
        vec3 c = gloss * 0.6 + mix(FOG.rgb, LAMP(5).rgb * 0.02, 0.5) * (f + 0.05) + smoothstep(0.62, 0.8, streak) * 0.03 * FOG.rgb * 8.0;
        float cover = 0.06 + 0.6 * f;
        if (v_id.z == 15) {
            // A window of the train in the rain. Each drop holds the town upside down.
            vec3 here = la.z * LAMP(2).rgb + la.w * LAMP(3).rgb + lb.x * LAMP(4).rgb;
            vec3 town = here * 0.9 + FOG.rgb * 1.2;
            vec2 slope = vec2(0.0);
            float wet = 0.0;
            for (int k = 0; k < 2; k++) {
                // Drops that sit still, large and small ones.
                vec2 q = v_at.xz * (k == 0 ? 17.0 : 41.0) + float(k) * 5.7, id = floor(q), rnd = hash2(id);
                float size = (0.10 + 0.24 * hash(id + 9.0)) * step(0.42, hash(id + 4.0));
                vec2 d = (fract(q) - 0.5 - (rnd - 0.5) * 0.5) / max(size, 0.01);
                float in_ = smoothstep(1.0, 0.82, length(d * vec2(1.0, 0.86))) * step(0.01, size);
                wet = max(wet, in_);
                slope = mix(slope, d, in_);
            }
            // Others run down, bent by the wind of the ride.
            float lean = mix(1.25, 0.42, KNOB(3).x);
            vec2 run = vec2(cos(lean), sin(lean)), q = vec2(dot(v_at.xz, run), dot(v_at.xz, vec2(-run.y, run.x)) + 0.004 * sin(v_at.z * 40.0));
            for (int k = 0; k < 2; k++) {
                float lanes = k == 0 ? 15.0 : 27.0, lane = floor(q.y * lanes), h = hash(lane * 1.7 + float(k) * 31.0);
                float across = fract(q.y * lanes) - 0.5 - (hash(lane + 5.0) - 0.5) * 0.5, u = fract(q.x * 0.55 + KNOB(3).y * (0.7 + 0.9 * h) + h * 7.0);
                float head = smoothstep(0.14, 0.09, length(vec2(u * lanes * 0.9 - 0.20, across)));
                float tail = smoothstep(0.075, 0.02, abs(across)) * smoothstep(0.0, 0.02, u) * smoothstep(0.55, 0.0, u) * step(0.35, h) * (0.35 + 0.65 * step(0.45, texture(u_noise, vec2(q.x * 1.9, lane * 0.37)).r));
                wet = max(wet, max(head * step(0.35, h), tail * 0.75));
                slope = mix(slope, vec2(across * 6.0, 0.3), max(head, tail));
            }
            float drop = clamp(0.55 - 0.75 * slope.y + 0.25 * slope.x, 0.0, 1.6), spark = smoothstep(0.30, 0.0, length(slope - vec2(-0.35, 0.45)));
            // Breath on the cold glass, from the edges.
            float breath = smoothstep(0.55, 0.85, texture(u_noise, v_at.xz * 0.31 + 0.2).r + 0.35 * smoothstep(1.25, 0.95, v_at.z)) * 0.30;
            c = c * 0.5 + town * (breath * 0.35 + wet * (0.10 + 0.95 * drop * drop) + wet * spark * 1.6);
            cover = max(cover, max(wet * 0.72, breath * 0.5));
        }
        o_color = vec4(air(c, v_at) * 0.9, cover);
        return;
    }

    vec3 light = la.x * LAMP(0).rgb + la.y * LAMP(1).rgb + la.z * LAMP(2).rgb + la.w * LAMP(3).rgb + lb.x * LAMP(4).rgb + lb.y * LAMP(5).rgb + lb.z * LAMP(6).rgb + lb.w * LAMP(7).rgb;
    vec3 gloss = vec3(0.0);
    float lean = 1.0;
    if (!FLIP) gloss = signs(v_at, n, flat_n, v, rough, la, lb, lean);
    light = light * lean + moving(v_at, n, v, rough, gloss);
    if (sunny > 0.0) {
        const vec3 from = vec3(-0.62, -0.75, 0.24);
        light += SUN.rgb * sunny * clamp(1.0 + 1.5 * (dot(n, from) - dot(flat_n, from)), 0.3, 1.8);
    }

    float wet = 0.0;
    vec3 seen = vec3(0.0);
    if ((kind & 4) != 0 && !FLIP && WET > 0.0 && flat_n.z > 0.9) {
        // Puddles stand where the ground is low, everything else is only damp.
        float low = texture(u_noise, v_at.xy * 0.061 + SEED).r * 0.65 + texture(u_noise, v_at.xy * 0.017 + 0.3).g * 0.5 - (high - 0.45) * 0.35;
        float pool = smoothstep(0.50, 0.60, low * (0.75 + 0.45 * WET)) * step(layer == 8 ? 2.0 : 0.0, 1.0);
        wet = mix(0.42, 1.0, pool) * WET;
        vec2 slope = drops(v_at.xy, TIME) * RAIN * 0.35 * smoothstep(26.0, 5.0, far) * mix(0.25, 1.0, pool);
        slope += (texture(u_noise, v_at.xy * 0.4 + TIME * 0.015).rg - 0.5) * 0.10 * pool;
        for (int i = 0; i < 6; i++) {
            vec4 r = g[46 + i];
            if (r.w <= 0.0) continue;
            vec2 d = v_at.xy - r.xy;
            float l = length(d), w = (l - r.z) / (0.10 + 0.05 * r.z);
            slope += d / max(l, 0.05) * sin(clamp(w * 3.0, -6.28, 6.28)) * exp(-w * w) * r.w;
        }
        slope += n.xy * (1.0 - pool) * 0.35;
        vec2 uv = gl_FragCoord.xy / SIZE;
        vec2 bend = vec2(dot(slope, RIGHT.xy), dot(slope, normalize(AHEAD.xy + 1e-4))) * vec2(0.09, 0.22) / (0.35 + far * 0.06);
        float soft = mix(2.6, 0.0, pool);
        vec2 px = 1.0 / vec2(textureSize(u_mirror, 0));
        for (int i = 0; i < 5; i++) {
            float s = (float(i) - 2.0) * mix(9.0, 1.0, pool);
            seen += textureLod(u_mirror, uv + bend + vec2(0.0, s * px.y), soft).rgb * 0.2;
        }
        float f = mix(0.16, 0.30, pool) + mix(0.5, 0.7, pool) * pow(1.0 - max(dot(flat_n, v), 0.0), 3.0);
        seen *= f * WET * mix(0.75, 1.0, high);
        base *= 1.0 - 0.45 * wet;
        gloss *= 0.4;
    }
    float shine = layer == 6 || layer == 5 ? 0.55 : 0.16 / (0.2 + rough);
    vec3 c = base * light + gloss * shine * mix(vec3(0.25), base + 0.1, layer == 6 ? 0.7 : 0.0) + seen + inside;

    if (group < 8) {
        float on = LAMP(group).w * (v_id.z > 0 ? aux(v_id.z & 15) : 1.0);
        if ((kind & 64) != 0) on *= smoothstep(0.02, -0.02, (v_at.z + 12.0) / 92.0 - band(float(v_id.z >> 4) * 0.12 + 0.04) * KNOB(3).x) * step(v_at.y, KNOB(3).z);
        vec3 body = lin(v_tint.rgb);
        if ((kind & 16) != 0) {
            // A tube: white hot in the middle, its colour at the rim.
            float mid = max(dot(normalize(v_n), v), 0.0);
            c = c * 0.25 + (body * (0.6 + 0.7 * mid) + vec3(0.55) * pow(mid, 3.0)) * min(power * on, 9.0) * 0.55;
        } else if ((kind & 1) != 0) {
            c = c * 0.3 + print.rgb * body * power * on * 0.62;
        } else {
            c = c * 0.3 + body * min(power * on, 10.0) * 0.5;
        }
    }
    o_color = vec4(air(min(c, vec3(12.0)), v_at), 1.0);
}
